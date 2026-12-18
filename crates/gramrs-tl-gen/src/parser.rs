/// Category of a TL definition (`---types---` vs `---functions---`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Types,
    Functions,
}

/// A parsed TL type reference (e.g. `int`, `Vector<Peer>`, `auth.Authorization`, `!X`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TlType {
    pub namespace: Option<String>,
    pub name: String,
    pub generic_arg: Option<Box<TlType>>,
    pub generic_ref: bool,
}

impl TlType {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let mut s = raw.trim();
        let generic_ref = if let Some(rest) = s.strip_prefix('!') {
            s = rest;
            true
        } else {
            false
        };

        if let Some(lt) = s.find('<') {
            if !s.ends_with('>') {
                return Err(format!("unclosed generic type: {raw}"));
            }
            let outer = &s[..lt];
            let inner = &s[lt + 1..s.len() - 1];
            let (ns, name) = split_ns(outer);
            return Ok(Self {
                namespace: ns,
                name,
                generic_arg: Some(Box::new(Self::parse(inner)?)),
                generic_ref,
            });
        }

        let (ns, name) = split_ns(s);
        Ok(Self {
            namespace: ns,
            name,
            generic_arg: None,
            generic_ref,
        })
    }

    pub fn full_name(&self) -> String {
        match &self.namespace {
            Some(ns) => format!("{ns}.{}", self.name),
            None => self.name.clone(),
        }
    }
}

/// Conditional flag attachment on a parameter (e.g. `flags.3?string`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flag {
    pub name: String,
    pub index: u32,
}

/// Parameter kind inside a TL definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamType {
    /// Bitmask flags field (`flags:#` or `flags2:#`).
    Flags,
    /// Normal typed field, optionally gated by a flag bit.
    Normal { ty: TlType, flag: Option<Flag> },
}

/// A single parameter inside a TL definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub ty: ParamType,
}

/// A parsed TL constructor or RPC function definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub category: Category,
    pub namespace: Option<String>,
    pub name: String,
    pub id: u32,
    pub params: Vec<Parameter>,
    pub return_type: TlType,
}

impl Definition {
    pub fn full_name(&self) -> String {
        match &self.namespace {
            Some(ns) => format!("{ns}.{}", self.name),
            None => self.name.clone(),
        }
    }
}

fn split_ns(s: &str) -> (Option<String>, String) {
    match s.rsplit_once('.') {
        Some((ns, name)) => (Some(ns.to_string()), name.to_string()),
        None => (None, s.to_string()),
    }
}

/// Standard IEEE CRC32 used to infer omitted TL constructor IDs.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xffff_ffff;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

/// Extracts `// LAYER <N>` from a TL schema file.
pub fn extract_layer(contents: &str) -> Option<i32> {
    for line in contents.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("// LAYER ") {
            if let Ok(layer) = rest.trim().parse::<i32>() {
                return Some(layer);
            }
        }
    }
    None
}

/// Parses all non-builtin TL definitions from a `.tl` schema string.
pub fn parse_tl_file(contents: &str) -> Result<Vec<Definition>, String> {
    let mut category = Category::Types;
    let mut defs = Vec::new();

    for (line_no, raw_line) in contents.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if line == "---types---" {
            category = Category::Types;
            continue;
        }
        if line == "---functions---" {
            category = Category::Functions;
            continue;
        }

        let body = line
            .strip_suffix(';')
            .ok_or_else(|| format!("line {}: missing trailing ';'", line_no + 1))?;

        let (lhs, rhs) = body
            .split_once('=')
            .ok_or_else(|| format!("line {}: missing '='", line_no + 1))?;

        let tokens: Vec<&str> = lhs.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }

        let name_token = tokens[0];
        let (full_name, explicit_id) = match name_token.split_once('#') {
            Some((n, hex_id)) => {
                let id = u32::from_str_radix(hex_id, 16).map_err(|e| {
                    format!("line {}: invalid hex constructor id '{hex_id}': {e}", line_no + 1)
                })?;
                (n, Some(id))
            }
            None => (name_token, None),
        };

        // Skip built-in primitives handled directly in gramrs-tl.
        if matches!(
            full_name,
            "boolFalse" | "boolTrue" | "true" | "vector" | "int" | "long" | "double" | "string" | "bytes"
        ) {
            continue;
        }

        let id = explicit_id.unwrap_or_else(|| {
            let normalized = body.replace(['(', ')'], "");
            crc32(normalized.as_bytes())
        });

        let (namespace, name) = split_ns(full_name);
        let mut params = Vec::new();

        for &tok in &tokens[1..] {
            // Skip generic type declarations like `{X:Type}` or `{t:Type}`.
            if tok.starts_with('{') && tok.ends_with('}') {
                continue;
            }
            let (pname, ptype_raw) = tok
                .split_once(':')
                .ok_or_else(|| format!("line {}: malformed parameter '{tok}'", line_no + 1))?;

            if ptype_raw == "#" {
                params.push(Parameter {
                    name: pname.to_string(),
                    ty: ParamType::Flags,
                });
            } else if let Some((flag_part, inner_ty)) = ptype_raw.split_once('?') {
                let (flag_name, bit_str) = flag_part.split_once('.').ok_or_else(|| {
                    format!("line {}: invalid flag specifier '{flag_part}'", line_no + 1)
                })?;
                let index = bit_str.parse::<u32>().map_err(|e| {
                    format!("line {}: invalid flag bit '{bit_str}': {e}", line_no + 1)
                })?;
                params.push(Parameter {
                    name: pname.to_string(),
                    ty: ParamType::Normal {
                        ty: TlType::parse(inner_ty)?,
                        flag: Some(Flag {
                            name: flag_name.to_string(),
                            index,
                        }),
                    },
                });
            } else {
                params.push(Parameter {
                    name: pname.to_string(),
                    ty: ParamType::Normal {
                        ty: TlType::parse(ptype_raw)?,
                        flag: None,
                    },
                });
            }
        }

        let return_type = TlType::parse(rhs.trim())?;

        defs.push(Definition {
            category,
            namespace,
            name,
            id,
            params,
            return_type,
        });
    }

    Ok(defs)
}
