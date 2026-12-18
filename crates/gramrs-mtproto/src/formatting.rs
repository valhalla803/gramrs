use gramrs_tl::{enums, types};

/// Supported text formatting modes parsed natively in Rust into Telegram UTF-16 `MessageEntity` items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseMode {
    Html,
    Markdown,
    Default,
}

impl ParseMode {
    /// Parses a case-insensitive mode name (`"html"`, `"md"`, `"markdown"`, `"none"`).
    pub fn from_opt_str(mode: Option<&str>) -> Result<Option<Self>, String> {
        let Some(raw) = mode else {
            return Ok(None);
        };
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "none" | "plain" | "disabled" => Ok(None),
            "html" => Ok(Some(Self::Html)),
            "md" | "markdown" => Ok(Some(Self::Markdown)),
            "default" | "both" => Ok(Some(Self::Default)),
            other => Err(format!(
                "unsupported parse_mode '{other}'; expected 'html', 'markdown', 'default', or 'disabled'"
            )),
        }
    }
}

/// Parses `text` according to `parse_mode` and returns `(plain_text, optional_entities)`.
pub fn parse_text(
    text: &str,
    parse_mode: Option<&str>,
) -> Result<(String, Option<Vec<enums::MessageEntity>>), String> {
    let Some(mode) = ParseMode::from_opt_str(parse_mode)? else {
        return Ok((text.to_string(), None));
    };

    let (plain, entities) = match mode {
        ParseMode::Html => parse_html(text),
        ParseMode::Markdown => parse_markdown(text),
        ParseMode::Default => parse_default(text),
    };

    if entities.is_empty() {
        Ok((plain, None))
    } else {
        Ok((plain, Some(entities)))
    }
}

#[derive(Clone, Debug)]
enum OpenTag {
    Bold,
    Italic,
    Underline,
    Strike,
    Spoiler,
    Code,
    Pre { language: String },
    TextUrl { url: String },
    Blockquote { collapsed: bool },
    CustomEmoji { document_id: i64 },
}

struct TagFrame {
    tag_name: String,
    kind: OpenTag,
    utf16_start: i32,
}

/// Parses Telegram-flavored HTML into `(plain_text, entities)` with exact UTF-16 offsets and lengths.
pub fn parse_html(input: &str) -> (String, Vec<enums::MessageEntity>) {
    let mut out = String::with_capacity(input.len());
    let mut utf16_len: i32 = 0;
    let mut stack: Vec<TagFrame> = Vec::new();
    let mut entities: Vec<enums::MessageEntity> = Vec::new();

    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'<' => {
                if let Some(rel_end) = input[i + 1..].find('>') {
                    let raw_tag = &input[i + 1..i + 1 + rel_end];
                    let trimmed = raw_tag.trim();
                    if let Some(closing_name) = trimmed.strip_prefix('/') {
                        let cname = closing_name.trim().to_ascii_lowercase();
                        if let Some(pos) = stack.iter().rposition(|f| f.tag_name == cname) {
                            let frame = stack.remove(pos);
                            let len = utf16_len - frame.utf16_start;
                            if len > 0 {
                                // If closing <code> inside <pre>, transfer language to the parent <pre>.
                                if cname == "code"
                                    && let Some(parent) = stack.last_mut()
                                    && let OpenTag::Pre { language } = &mut parent.kind
                                {
                                    if let OpenTag::Pre { language: lang } = frame.kind
                                        && language.is_empty()
                                    {
                                        *language = lang;
                                    }
                                } else {
                                    entities.push(build_entity(frame.kind, frame.utf16_start, len));
                                }
                            }
                            i += rel_end + 2;
                            continue;
                        }
                    } else if let Some((tname, kind)) = parse_html_open_tag(trimmed, &stack) {
                        stack.push(TagFrame {
                            tag_name: tname,
                            kind,
                            utf16_start: utf16_len,
                        });
                        i += rel_end + 2;
                        continue;
                    }
                }
                // Literal '<' if not a recognized tag
                out.push('<');
                utf16_len += 1;
                i += 1;
            }
            b'&' => {
                if let Some((decoded, consumed)) = decode_html_entity(&input[i..]) {
                    for ch in decoded.chars() {
                        out.push(ch);
                        utf16_len += ch.len_utf16() as i32;
                    }
                    i += consumed;
                } else {
                    out.push('&');
                    utf16_len += 1;
                    i += 1;
                }
            }
            _ => {
                let ch = input[i..].chars().next().unwrap();
                out.push(ch);
                utf16_len += ch.len_utf16() as i32;
                i += ch.len_utf8();
            }
        }
    }

    // Close any unclosed tags gracefully
    while let Some(frame) = stack.pop() {
        let len = utf16_len - frame.utf16_start;
        if len > 0 {
            entities.push(build_entity(frame.kind, frame.utf16_start, len));
        }
    }

    entities.sort_by_key(|e| entity_offset(e));
    (out, entities)
}

fn parse_html_open_tag(raw: &str, stack: &[TagFrame]) -> Option<(String, OpenTag)> {
    let mut parts = raw.splitn(2, char::is_whitespace);
    let name = parts.next()?.trim().to_ascii_lowercase();
    let attrs = parts.next().unwrap_or("").trim();

    let kind = match name.as_str() {
        "b" | "strong" => OpenTag::Bold,
        "i" | "em" => OpenTag::Italic,
        "u" | "ins" => OpenTag::Underline,
        "s" | "strike" | "del" => OpenTag::Strike,
        "tg-spoiler" => OpenTag::Spoiler,
        "span" => {
            let class_val = extract_html_attr(attrs, "class")?;
            if class_val.split_whitespace().any(|c| c == "tg-spoiler") {
                OpenTag::Spoiler
            } else {
                return None;
            }
        }
        "code" => {
            if stack
                .last()
                .is_some_and(|f| matches!(f.kind, OpenTag::Pre { .. }))
            {
                let lang = extract_html_attr(attrs, "class")
                    .and_then(|c| c.strip_prefix("language-").map(str::to_string))
                    .unwrap_or_default();
                OpenTag::Pre { language: lang }
            } else {
                OpenTag::Code
            }
        }
        "pre" => {
            let lang = extract_html_attr(attrs, "language").unwrap_or_default();
            OpenTag::Pre { language: lang }
        }
        "a" => {
            let url = extract_html_attr(attrs, "href")?;
            OpenTag::TextUrl {
                url: decode_html_attr_entities(&url),
            }
        }
        "blockquote" => {
            let collapsed = attrs
                .split_whitespace()
                .any(|tok| tok.eq_ignore_ascii_case("expandable") || tok.starts_with("expandable="));
            OpenTag::Blockquote { collapsed }
        }
        "tg-emoji" => {
            let id_str = extract_html_attr(attrs, "emoji-id")?;
            let document_id = id_str.parse::<i64>().ok()?;
            OpenTag::CustomEmoji { document_id }
        }
        _ => return None,
    };

    Some((name, kind))
}

fn extract_html_attr(attrs: &str, key: &str) -> Option<String> {
    let lower = attrs.to_ascii_lowercase();
    let needle = format!("{key}=");
    let pos = lower.find(&needle)?;
    let rest = &attrs[pos + needle.len()..];
    if let Some(after_q) = rest.strip_prefix('"') {
        let end = after_q.find('"')?;
        Some(after_q[..end].to_string())
    } else if let Some(after_q) = rest.strip_prefix('\'') {
        let end = after_q.find('\'')?;
        Some(after_q[..end].to_string())
    } else {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        Some(rest[..end].to_string())
    }
}

fn decode_html_attr_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s.as_bytes()[i] == b'&'
            && let Some((decoded, consumed)) = decode_html_entity(&s[i..])
        {
            out.push_str(&decoded);
            i += consumed;
            continue;
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn decode_html_entity(s: &str) -> Option<(String, usize)> {
    let semi = s.find(';')?;
    if semi > 12 {
        return None;
    }
    let body = &s[1..semi];
    let decoded = match body {
        "lt" => "<".to_string(),
        "gt" => ">".to_string(),
        "amp" => "&".to_string(),
        "quot" => "\"".to_string(),
        "apos" => "'".to_string(),
        "nbsp" => "\u{00A0}".to_string(),
        _ if body.starts_with("#x") || body.starts_with("#X") => {
            let code = u32::from_str_radix(&body[2..], 16).ok()?;
            char::from_u32(code)?.to_string()
        }
        _ if body.starts_with('#') => {
            let code = body[1..].parse::<u32>().ok()?;
            char::from_u32(code)?.to_string()
        }
        _ => return None,
    };
    Some((decoded, semi + 1))
}

/// Parses Pyrogram-style Markdown into `(plain_text, entities)` with exact UTF-16 offsets and lengths.
/// Supports: `**bold**`, `__italic__`, `~~strike~~`, `||spoiler||`, `` `code` ``,
/// ` ```lang\n...\n``` `, `[text](url)`, and backslash escapes.
pub fn parse_markdown(input: &str) -> (String, Vec<enums::MessageEntity>) {
    let mut out = String::with_capacity(input.len());
    let mut utf16_len: i32 = 0;
    let mut entities: Vec<enums::MessageEntity> = Vec::new();
    let mut i = 0;

    while i < input.len() {
        let rest = &input[i..];

        // Backslash escape
        if rest.starts_with('\\') && rest.len() > 1 {
            let next_ch = rest[1..].chars().next().unwrap();
            if matches!(next_ch, '*' | '_' | '`' | '~' | '|' | '[' | ']' | '(' | ')' | '\\') {
                out.push(next_ch);
                utf16_len += next_ch.len_utf16() as i32;
                i += 1 + next_ch.len_utf8();
                continue;
            }
        }

        // Fenced code block ```lang\n...\n```
        if let Some(after_open) = rest.strip_prefix("```")
            && let Some(close_pos) = after_open.find("```")
        {
            let block = &after_open[..close_pos];
            let (language, code_body) = match block.find('\n') {
                Some(nl) => {
                    let first_line = block[..nl].trim();
                    if !first_line.contains(' ') {
                        (first_line.to_string(), &block[nl + 1..])
                    } else {
                        (String::new(), block)
                    }
                }
                None => (String::new(), block),
            };
            let start = utf16_len;
            for ch in code_body.chars() {
                out.push(ch);
                utf16_len += ch.len_utf16() as i32;
            }
            let len = utf16_len - start;
            if len > 0 {
                entities.push(build_entity(OpenTag::Pre { language }, start, len));
            }
            i += 3 + close_pos + 3;
            continue;
        }

        // Inline code `...`
        if let Some(after_open) = rest.strip_prefix('`')
            && let Some(close_pos) = after_open.find('`')
        {
            let code_body = &after_open[..close_pos];
            if !code_body.is_empty() {
                let start = utf16_len;
                for ch in code_body.chars() {
                    out.push(ch);
                    utf16_len += ch.len_utf16() as i32;
                }
                entities.push(build_entity(OpenTag::Code, start, utf16_len - start));
                i += 1 + close_pos + 1;
                continue;
            }
        }

        // Link [label](url)
        if let Some(after_lb) = rest.strip_prefix('[')
            && let Some(rb_pos) = after_lb.find("](")
        {
            let after_mid = &after_lb[rb_pos + 2..];
            if let Some(rp_pos) = after_mid.find(')') {
                let label = &after_lb[..rb_pos];
                let url = &after_mid[..rp_pos];
                if !label.is_empty() && !url.is_empty() {
                    let start = utf16_len;
                    let (inner_text, inner_entities) = parse_markdown(label);
                    for ch in inner_text.chars() {
                        out.push(ch);
                        utf16_len += ch.len_utf16() as i32;
                    }
                    let len = utf16_len - start;
                    if len > 0 {
                        entities.push(build_entity(
                            OpenTag::TextUrl {
                                url: url.to_string(),
                            },
                            start,
                            len,
                        ));
                        for mut e in inner_entities {
                            shift_entity_offset(&mut e, start);
                            entities.push(e);
                        }
                    }
                    i += 1 + rb_pos + 2 + rp_pos + 1;
                    continue;
                }
            }
        }

        // Two-char paired delimiters: **bold**, __italic__, ~~strike~~, ||spoiler||
        let delim_match = if rest.starts_with("**") {
            Some(("**", OpenTag::Bold))
        } else if rest.starts_with("__") {
            Some(("__", OpenTag::Italic))
        } else if rest.starts_with("~~") {
            Some(("~~", OpenTag::Strike))
        } else if rest.starts_with("||") {
            Some(("||", OpenTag::Spoiler))
        } else {
            None
        };

        if let Some((delim, tag)) = delim_match
            && let Some(after_open) = rest.strip_prefix(delim)
            && let Some(close_pos) = after_open.find(delim)
        {
            let inner = &after_open[..close_pos];
            if !inner.is_empty() {
                let start = utf16_len;
                let (inner_text, inner_entities) = parse_markdown(inner);
                for ch in inner_text.chars() {
                    out.push(ch);
                    utf16_len += ch.len_utf16() as i32;
                }
                let len = utf16_len - start;
                if len > 0 {
                    entities.push(build_entity(tag, start, len));
                    for mut e in inner_entities {
                        shift_entity_offset(&mut e, start);
                        entities.push(e);
                    }
                }
                i += delim.len() + close_pos + delim.len();
                continue;
            }
        }

        let ch = rest.chars().next().unwrap();
        out.push(ch);
        utf16_len += ch.len_utf16() as i32;
        i += ch.len_utf8();
    }

    entities.sort_by_key(|e| entity_offset(e));
    (out, entities)
}

fn build_entity(kind: OpenTag, offset: i32, length: i32) -> enums::MessageEntity {
    match kind {
        OpenTag::Bold => enums::MessageEntity::MessageEntityBold(Box::new(
            types::MessageEntityBold { offset, length },
        )),
        OpenTag::Italic => enums::MessageEntity::MessageEntityItalic(Box::new(
            types::MessageEntityItalic { offset, length },
        )),
        OpenTag::Underline => enums::MessageEntity::MessageEntityUnderline(Box::new(
            types::MessageEntityUnderline { offset, length },
        )),
        OpenTag::Strike => enums::MessageEntity::MessageEntityStrike(Box::new(
            types::MessageEntityStrike { offset, length },
        )),
        OpenTag::Spoiler => enums::MessageEntity::MessageEntitySpoiler(Box::new(
            types::MessageEntitySpoiler { offset, length },
        )),
        OpenTag::Code => enums::MessageEntity::MessageEntityCode(Box::new(
            types::MessageEntityCode { offset, length },
        )),
        OpenTag::Pre { language } => enums::MessageEntity::MessageEntityPre(Box::new(
            types::MessageEntityPre {
                offset,
                length,
                language,
            },
        )),
        OpenTag::TextUrl { url } => enums::MessageEntity::MessageEntityTextUrl(Box::new(
            types::MessageEntityTextUrl {
                offset,
                length,
                url,
            },
        )),
        OpenTag::Blockquote { collapsed } => enums::MessageEntity::MessageEntityBlockquote(
            Box::new(types::MessageEntityBlockquote {
                collapsed,
                offset,
                length,
            }),
        ),
        OpenTag::CustomEmoji { document_id } => enums::MessageEntity::MessageEntityCustomEmoji(
            Box::new(types::MessageEntityCustomEmoji {
                offset,
                length,
                document_id,
            }),
        ),
    }
}

fn entity_offset(e: &enums::MessageEntity) -> i32 {
    match e {
        enums::MessageEntity::MessageEntityBold(x) => x.offset,
        enums::MessageEntity::MessageEntityItalic(x) => x.offset,
        enums::MessageEntity::MessageEntityUnderline(x) => x.offset,
        enums::MessageEntity::MessageEntityStrike(x) => x.offset,
        enums::MessageEntity::MessageEntitySpoiler(x) => x.offset,
        enums::MessageEntity::MessageEntityCode(x) => x.offset,
        enums::MessageEntity::MessageEntityPre(x) => x.offset,
        enums::MessageEntity::MessageEntityTextUrl(x) => x.offset,
        enums::MessageEntity::MessageEntityBlockquote(x) => x.offset,
        enums::MessageEntity::MessageEntityCustomEmoji(x) => x.offset,
        _ => 0,
    }
}

fn shift_entity_offset(e: &mut enums::MessageEntity, delta: i32) {
    match e {
        enums::MessageEntity::MessageEntityBold(x) => x.offset += delta,
        enums::MessageEntity::MessageEntityItalic(x) => x.offset += delta,
        enums::MessageEntity::MessageEntityUnderline(x) => x.offset += delta,
        enums::MessageEntity::MessageEntityStrike(x) => x.offset += delta,
        enums::MessageEntity::MessageEntitySpoiler(x) => x.offset += delta,
        enums::MessageEntity::MessageEntityCode(x) => x.offset += delta,
        enums::MessageEntity::MessageEntityPre(x) => x.offset += delta,
        enums::MessageEntity::MessageEntityTextUrl(x) => x.offset += delta,
        enums::MessageEntity::MessageEntityBlockquote(x) => x.offset += delta,
        enums::MessageEntity::MessageEntityCustomEmoji(x) => x.offset += delta,
        _ => {}
    }
}

/// Parses combined HTML + Markdown (Pyrogram/Kurigram `ParseMode.DEFAULT` behavior).
/// If HTML tags are detected, parses HTML first; otherwise parses Markdown.
pub fn parse_default(input: &str) -> (String, Vec<enums::MessageEntity>) {
    if input.contains('<') && input.contains('>') {
        let (plain, ents) = parse_html(input);
        if !ents.is_empty() {
            return (plain, ents);
        }
    }
    parse_markdown(input)
}

fn entity_span(e: &enums::MessageEntity) -> Option<(usize, usize)> {
    let (off, len) = match e {
        enums::MessageEntity::MessageEntityBold(x) => (x.offset, x.length),
        enums::MessageEntity::MessageEntityItalic(x) => (x.offset, x.length),
        enums::MessageEntity::MessageEntityUnderline(x) => (x.offset, x.length),
        enums::MessageEntity::MessageEntityStrike(x) => (x.offset, x.length),
        enums::MessageEntity::MessageEntitySpoiler(x) => (x.offset, x.length),
        enums::MessageEntity::MessageEntityCode(x) => (x.offset, x.length),
        enums::MessageEntity::MessageEntityPre(x) => (x.offset, x.length),
        enums::MessageEntity::MessageEntityTextUrl(x) => (x.offset, x.length),
        enums::MessageEntity::MessageEntityBlockquote(x) => (x.offset, x.length),
        enums::MessageEntity::MessageEntityCustomEmoji(x) => (x.offset, x.length),
        _ => return None,
    };
    if off < 0 || len <= 0 {
        return None;
    }
    Some((off as usize, (off + len) as usize))
}

fn escape_html_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn escape_html_attr(s: &str) -> String {
    escape_html_text(s).replace('"', "&quot;")
}

/// Converts `(text, entities)` back into Telegram HTML.
pub fn unparse_html(text: &str, entities: &[enums::MessageEntity]) -> String {
    if entities.is_empty() {
        return escape_html_text(text);
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let total = units.len();

    let mut events: Vec<(usize, bool, usize, String)> = Vec::new();
    for (idx, ent) in entities.iter().enumerate() {
        let Some((start, end)) = entity_span(ent) else {
            continue;
        };
        let s = start.min(total);
        let e = end.min(total);
        if s >= e {
            continue;
        }
        let (open, close) = match ent {
            enums::MessageEntity::MessageEntityBold(_) => ("<b>".to_string(), "</b>".to_string()),
            enums::MessageEntity::MessageEntityItalic(_) => ("<i>".to_string(), "</i>".to_string()),
            enums::MessageEntity::MessageEntityUnderline(_) => ("<u>".to_string(), "</u>".to_string()),
            enums::MessageEntity::MessageEntityStrike(_) => ("<s>".to_string(), "</s>".to_string()),
            enums::MessageEntity::MessageEntitySpoiler(_) => {
                ("<tg-spoiler>".to_string(), "</tg-spoiler>".to_string())
            }
            enums::MessageEntity::MessageEntityCode(_) => ("<code>".to_string(), "</code>".to_string()),
            enums::MessageEntity::MessageEntityPre(p) => {
                if p.language.is_empty() {
                    ("<pre>".to_string(), "</pre>".to_string())
                } else {
                    (
                        format!(
                            "<pre><code class=\"language-{}\">",
                            escape_html_attr(&p.language)
                        ),
                        "</code></pre>".to_string(),
                    )
                }
            }
            enums::MessageEntity::MessageEntityTextUrl(u) => (
                format!("<a href=\"{}\">", escape_html_attr(&u.url)),
                "</a>".to_string(),
            ),
            enums::MessageEntity::MessageEntityBlockquote(b) => {
                if b.collapsed {
                    ("<blockquote expandable>".to_string(), "</blockquote>".to_string())
                } else {
                    ("<blockquote>".to_string(), "</blockquote>".to_string())
                }
            }
            enums::MessageEntity::MessageEntityCustomEmoji(c) => (
                format!("<tg-emoji emoji-id=\"{}\">", c.document_id),
                "</tg-emoji>".to_string(),
            ),
            _ => continue,
        };
        events.push((s, true, idx, open));
        events.push((e, false, usize::MAX - idx, close));
    }

    // Close tags before opening new ones at the same UTF-16 offset.
    events.sort_by_key(|(pos, is_open, order, _)| (*pos, *is_open, *order));

    let mut out = String::with_capacity(text.len() + events.len() * 8);
    let mut cursor = 0usize;
    for (pos, _, _, tag) in events {
        if pos > cursor {
            let chunk = String::from_utf16_lossy(&units[cursor..pos]);
            out.push_str(&escape_html_text(&chunk));
            cursor = pos;
        }
        out.push_str(&tag);
    }
    if cursor < total {
        let chunk = String::from_utf16_lossy(&units[cursor..total]);
        out.push_str(&escape_html_text(&chunk));
    }
    out
}

/// Converts `(text, entities)` back into Telegram Markdown.
pub fn unparse_markdown(text: &str, entities: &[enums::MessageEntity]) -> String {
    if entities.is_empty() {
        return text.to_string();
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let total = units.len();

    let mut events: Vec<(usize, bool, usize, String)> = Vec::new();
    for (idx, ent) in entities.iter().enumerate() {
        let Some((start, end)) = entity_span(ent) else {
            continue;
        };
        let s = start.min(total);
        let e = end.min(total);
        if s >= e {
            continue;
        }
        let (open, close) = match ent {
            enums::MessageEntity::MessageEntityBold(_) => ("**".to_string(), "**".to_string()),
            enums::MessageEntity::MessageEntityItalic(_) => ("__".to_string(), "__".to_string()),
            enums::MessageEntity::MessageEntityStrike(_) => ("~~".to_string(), "~~".to_string()),
            enums::MessageEntity::MessageEntitySpoiler(_) => ("||".to_string(), "||".to_string()),
            enums::MessageEntity::MessageEntityCode(_) => ("`".to_string(), "`".to_string()),
            enums::MessageEntity::MessageEntityPre(p) => (
                format!("```{}\n", p.language),
                "\n```".to_string(),
            ),
            enums::MessageEntity::MessageEntityTextUrl(u) => (
                "[".to_string(),
                format!("]({})", u.url),
            ),
            _ => continue,
        };
        events.push((s, true, idx, open));
        events.push((e, false, usize::MAX - idx, close));
    }

    events.sort_by_key(|(pos, is_open, order, _)| (*pos, *is_open, *order));

    let mut out = String::with_capacity(text.len() + events.len() * 4);
    let mut cursor = 0usize;
    for (pos, _, _, marker) in events {
        if pos > cursor {
            out.push_str(&String::from_utf16_lossy(&units[cursor..pos]));
            cursor = pos;
        }
        out.push_str(&marker);
    }
    if cursor < total {
        out.push_str(&String::from_utf16_lossy(&units[cursor..total]));
    }
    out
}
