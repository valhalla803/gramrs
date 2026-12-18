use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;

struct Param {
    name: String,
    ty: String,
    flag_field: Option<String>,
    flag_bit: u8,
    is_flag_mask: bool,
}

struct Entry {
    id: u32,
    name: String,
    ns: String,
    short: String,
    snake: String,
    ret: String,
    params: Vec<Param>,
}

fn to_snake(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 6);
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                let prev = chars[i - 1];
                let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
                if prev.is_ascii_lowercase() || prev.is_ascii_digit() || (prev.is_ascii_uppercase() && next_lower) {
                    out.push('_');
                }
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn escape_rust_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn parse_tl(contents: &str) -> (i32, Vec<Entry>, Vec<Entry>) {
    let mut layer: i32 = 222;
    let mut in_functions = false;
    let mut constructors = Vec::new();
    let mut functions = Vec::new();

    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("//") {
            let r = rest.trim();
            if let Some(num) = r.strip_prefix("LAYER").or_else(|| r.strip_prefix("layer")) {
                if let Ok(parsed) = num.trim().parse::<i32>() {
                    layer = parsed;
                }
            }
            continue;
        }
        if line == "---functions---" {
            in_functions = true;
            continue;
        }
        if line == "---types---" {
            in_functions = false;
            continue;
        }

        let Some(no_semi) = line.strip_suffix(';') else {
            continue;
        };
        let Some((lhs, rhs)) = no_semi.split_once('=') else {
            continue;
        };
        let ret = rhs.trim().to_string();
        let mut parts = lhs.split_whitespace();
        let Some(head) = parts.next() else {
            continue;
        };
        let Some((full_name, hex_str)) = head.split_once('#') else {
            continue;
        };
        let Ok(id) = u32::from_str_radix(hex_str, 16) else {
            continue;
        };

        // Skip built-in vector/true/boolFalse/boolTrue primitives handled natively
        if matches!(full_name, "vector" | "true" | "boolFalse" | "boolTrue") {
            continue;
        }

        let (ns, short) = match full_name.split_once('.') {
            Some((n, s)) => (n.to_string(), s.to_string()),
            None => ("core".to_string(), full_name.to_string()),
        };
        let snake = to_snake(&short);

        let mut params = Vec::new();
        let mut in_brace = false;
        for tok in parts {
            if tok.starts_with('{') {
                if !tok.ends_with('}') {
                    in_brace = true;
                }
                continue;
            }
            if in_brace {
                if tok.ends_with('}') {
                    in_brace = false;
                }
                continue;
            }
            let Some((pname, raw_ty)) = tok.split_once(':') else {
                continue;
            };
            if raw_ty == "#" {
                params.push(Param {
                    name: pname.to_string(),
                    ty: "#".to_string(),
                    flag_field: None,
                    flag_bit: 0,
                    is_flag_mask: true,
                });
                continue;
            }
            if let Some((flag_expr, inner_ty)) = raw_ty.split_once('?') {
                if let Some((f_field, f_bit_str)) = flag_expr.split_once('.') {
                    if let Ok(bit) = f_bit_str.parse::<u8>() {
                        params.push(Param {
                            name: pname.to_string(),
                            ty: inner_ty.to_string(),
                            flag_field: Some(f_field.to_string()),
                            flag_bit: bit,
                            is_flag_mask: false,
                        });
                        continue;
                    }
                }
            }
            params.push(Param {
                name: pname.to_string(),
                ty: raw_ty.to_string(),
                flag_field: None,
                flag_bit: 0,
                is_flag_mask: false,
            });
        }

        let entry = Entry {
            id,
            name: full_name.to_string(),
            ns,
            short,
            snake,
            ret,
            params,
        };
        if in_functions {
            functions.push(entry);
        } else {
            constructors.push(entry);
        }
    }

    (layer, constructors, functions)
}

fn emit_entries(out: &mut String, const_name: &str, entries: &[Entry]) {
    out.push_str(&format!("pub static {const_name}: &[TlEntrySpec] = &[\n"));
    for e in entries {
        out.push_str("    TlEntrySpec {\n");
        out.push_str(&format!("        id: 0x{:08x},\n", e.id));
        out.push_str(&format!("        name: \"{}\",\n", escape_rust_str(&e.name)));
        out.push_str(&format!("        ns: \"{}\",\n", escape_rust_str(&e.ns)));
        out.push_str(&format!("        short: \"{}\",\n", escape_rust_str(&e.short)));
        out.push_str(&format!("        snake: \"{}\",\n", escape_rust_str(&e.snake)));
        out.push_str(&format!("        ret: \"{}\",\n", escape_rust_str(&e.ret)));
        out.push_str("        params: &[\n");
        for p in &e.params {
            let ff = match &p.flag_field {
                Some(f) => format!("Some(\"{}\")", escape_rust_str(f)),
                None => "None".to_string(),
            };
            out.push_str(&format!(
                "            TlParamSpec {{ name: \"{}\", ty: \"{}\", flag_field: {}, flag_bit: {}, is_flag_mask: {} }},\n",
                escape_rust_str(&p.name),
                escape_rust_str(&p.ty),
                ff,
                p.flag_bit,
                p.is_flag_mask,
            ));
        }
        out.push_str("        ],\n");
        out.push_str("    },\n");
    }
    out.push_str("];\n\n");
}

fn main() {
    let tl_path = Path::new("../gramrs-tl/tl/api.tl");
    println!("cargo:rerun-if-changed={}", tl_path.display());
    println!("cargo:rerun-if-changed=build.rs");

    let contents = fs::read_to_string(tl_path)
        .expect("failed to read ../gramrs-tl/tl/api.tl for gramrs-py TL runtime schema");
    let (layer, constructors, functions) = parse_tl(&contents);

    let mut fn_namespaces = BTreeSet::new();
    for f in &functions {
        fn_namespaces.insert(f.ns.clone());
    }
    let mut ct_namespaces = BTreeSet::new();
    for c in &constructors {
        ct_namespaces.insert(c.ns.clone());
    }

    let mut out = String::with_capacity(512 * 1024);
    out.push_str(&format!("pub const TL_LAYER: i32 = {layer};\n\n"));

    out.push_str("pub static TL_FN_NAMESPACES: &[&str] = &[\n");
    for ns in &fn_namespaces {
        out.push_str(&format!("    \"{}\",\n", escape_rust_str(ns)));
    }
    out.push_str("];\n\n");

    out.push_str("pub static TL_CT_NAMESPACES: &[&str] = &[\n");
    for ns in &ct_namespaces {
        out.push_str(&format!("    \"{}\",\n", escape_rust_str(ns)));
    }
    out.push_str("];\n\n");

    emit_entries(&mut out, "TL_FUNCTIONS", &functions);
    emit_entries(&mut out, "TL_CONSTRUCTORS", &constructors);

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    fs::write(Path::new(&out_dir).join("tl_runtime_schema.rs"), out)
        .expect("failed to write tl_runtime_schema.rs");
}
