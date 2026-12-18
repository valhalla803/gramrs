use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::parser::{Category, Definition, ParamType, TlType};

fn to_pascal_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut cap = true;
    for ch in s.chars() {
        if ch == '_' {
            cap = true;
        } else if cap {
            out.extend(ch.to_uppercase());
            cap = false;
        } else {
            out.push(ch);
        }
    }
    out
}

fn rust_field_name(name: &str) -> String {
    match name {
        "self" => "is_self".to_string(),
        "super" => "super_".to_string(),
        "crate" => "crate_".to_string(),
        "Self" => "self_type".to_string(),
        "as" | "async" | "await" | "break" | "const" | "continue" | "dyn" | "else" | "enum"
        | "extern" | "false" | "fn" | "for" | "gen" | "if" | "impl" | "in" | "let" | "loop"
        | "match" | "mod" | "move" | "mut" | "pub" | "ref" | "return" | "static" | "struct"
        | "trait" | "true" | "type" | "unsafe" | "use" | "where" | "while" | "abstract"
        | "become" | "box" | "do" | "final" | "macro" | "override" | "priv" | "try"
        | "typeof" | "unsized" | "virtual" | "yield" => format!("r#{name}"),
        _ => name.to_string(),
    }
}

fn rust_type_path(ty: &TlType) -> String {
    if ty.generic_ref {
        return "Vec<u8>".to_string();
    }
    match ty.name.as_str() {
        "int" => "i32".to_string(),
        "long" => "i64".to_string(),
        "double" => "f64".to_string(),
        "string" => "String".to_string(),
        "bytes" => "Vec<u8>".to_string(),
        "int128" => "[u8; 16]".to_string(),
        "int256" => "[u8; 32]".to_string(),
        "Bool" | "true" => "bool".to_string(),
        "X" => "crate::Blob".to_string(),
        "Vector" | "vector" => {
            let inner = ty
                .generic_arg
                .as_ref()
                .map(|g| rust_type_path(g))
                .unwrap_or_else(|| "crate::Blob".to_string());
            format!("Vec<{inner}>")
        }
        other => {
            let ename = to_pascal_case(other);
            match &ty.namespace {
                Some(ns) => format!("crate::enums::{ns}::{ename}"),
                None => format!("crate::enums::{ename}"),
            }
        }
    }
}

fn struct_full_path(def: &Definition) -> String {
    let sname = to_pascal_case(&def.name);
    match &def.namespace {
        Some(ns) => format!("crate::types::{ns}::{sname}"),
        None => format!("crate::types::{sname}"),
    }
}

fn is_empty_struct(def: &Definition) -> bool {
    def.params.is_empty()
}

/// Writes `content` to `path` only if the file does not exist or its bytes differ.
fn write_if_changed(path: &Path, content: &[u8]) -> io::Result<()> {
    if let Ok(existing) = fs::read(path) {
        if existing == content {
            return Ok(());
        }
    }
    fs::write(path, content)
}

fn write_struct_definition<W: Write>(w: &mut W, def: &Definition) -> io::Result<()> {
    let sname = to_pascal_case(&def.name);
    let has_fields = def
        .params
        .iter()
        .any(|p| matches!(p.ty, ParamType::Normal { .. }));

    writeln!(w, "#[derive(Clone, Debug, PartialEq)]")?;
    if !has_fields {
        writeln!(w, "pub struct {sname} {{}}")?;
    } else {
        writeln!(w, "pub struct {sname} {{")?;
        for param in &def.params {
            if let ParamType::Normal { ty, flag } = &param.ty {
                let fname = rust_field_name(&param.name);
                let rty = if flag.is_some() && ty.name == "true" {
                    "bool".to_string()
                } else if flag.is_some() {
                    format!("Option<{}>", rust_type_path(ty))
                } else {
                    rust_type_path(ty)
                };
                writeln!(w, "    pub {fname}: {rty},")?;
            }
        }
        writeln!(w, "}}")?;
    }

    writeln!(w, "impl crate::Identifiable for {sname} {{")?;
    writeln!(w, "    const CONSTRUCTOR_ID: u32 = 0x{:08x};", def.id)?;
    writeln!(w, "}}")?;

    writeln!(w, "impl crate::Serializable for {sname} {{")?;
    writeln!(w, "    fn serialize(&self, buf: &mut Vec<u8>) {{")?;
    writeln!(w, "        use crate::{{Identifiable, Serializable}};")?;
    writeln!(w, "        Self::CONSTRUCTOR_ID.serialize(buf);")?;

    for param in &def.params {
        match &param.ty {
            ParamType::Flags => {
                let flag_var = format!("_flag_{}", param.name);
                writeln!(w, "        let mut {flag_var}: u32 = 0;")?;
                for other in &def.params {
                    if let ParamType::Normal {
                        ty,
                        flag: Some(fl),
                    } = &other.ty
                    {
                        if fl.name == param.name {
                            let ofield = rust_field_name(&other.name);
                            if ty.name == "true" {
                                writeln!(
                                    w,
                                    "        if self.{ofield} {{ {flag_var} |= 1 << {}; }}",
                                    fl.index
                                )?;
                            } else {
                                writeln!(
                                    w,
                                    "        if self.{ofield}.is_some() {{ {flag_var} |= 1 << {}; }}",
                                    fl.index
                                )?;
                            }
                        }
                    }
                }
                writeln!(w, "        ({flag_var} as i32).serialize(buf);")?;
            }
            ParamType::Normal { ty, flag } => {
                if flag.is_some() && ty.name == "true" {
                    continue;
                }
                let fname = rust_field_name(&param.name);
                if flag.is_some() {
                    if ty.generic_ref {
                        writeln!(
                            w,
                            "        if let Some(ref v) = self.{fname} {{ buf.extend_from_slice(v); }}"
                        )?;
                    } else {
                        writeln!(
                            w,
                            "        if let Some(ref v) = self.{fname} {{ v.serialize(buf); }}"
                        )?;
                    }
                } else if ty.generic_ref {
                    writeln!(w, "        buf.extend_from_slice(&self.{fname});")?;
                } else {
                    writeln!(w, "        self.{fname}.serialize(buf);")?;
                }
            }
        }
    }
    writeln!(w, "    }}")?;
    writeln!(w, "}}")?;

    if def.category == Category::Types {
        writeln!(w, "impl crate::Deserializable for {sname} {{")?;
        writeln!(
            w,
            "    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {{"
        )?;
        if !def.params.is_empty() {
            writeln!(w, "        use crate::Deserializable;")?;
        } else {
            writeln!(w, "        let _ = buf;")?;
        }
        for param in &def.params {
            match &param.ty {
                ParamType::Flags => {
                    let flag_var = format!("_flag_{}", param.name);
                    writeln!(w, "        let {flag_var} = i32::deserialize(buf)? as u32;")?;
                }
                ParamType::Normal { ty, flag } => {
                    let fname = rust_field_name(&param.name);
                    if let Some(fl) = flag {
                        let flag_var = format!("_flag_{}", fl.name);
                        if ty.name == "true" {
                            writeln!(
                                w,
                                "        let {fname} = ({flag_var} & (1 << {})) != 0;",
                                fl.index
                            )?;
                        } else {
                            let rty = rust_type_path(ty);
                            writeln!(
                                w,
                                "        let {fname} = if ({flag_var} & (1 << {})) != 0 {{ Some(<{rty}>::deserialize(buf)?) }} else {{ None }};",
                                fl.index
                            )?;
                        }
                    } else {
                        let rty = rust_type_path(ty);
                        writeln!(w, "        let {fname} = <{rty}>::deserialize(buf)?;")?;
                    }
                }
            }
        }
        if !has_fields {
            writeln!(w, "        Ok(Self {{}})")?;
        } else {
            writeln!(w, "        Ok(Self {{")?;
            for param in &def.params {
                if matches!(param.ty, ParamType::Normal { .. }) {
                    let fname = rust_field_name(&param.name);
                    writeln!(w, "            {fname},")?;
                }
            }
            writeln!(w, "        }})")?;
        }
        writeln!(w, "    }}")?;
        writeln!(w, "}}")?;
    } else {
        let ret_ty = rust_type_path(&def.return_type);
        writeln!(w, "impl crate::RemoteCall for {sname} {{")?;
        writeln!(w, "    type Return = {ret_ty};")?;
        writeln!(w, "}}")?;
    }

    writeln!(w)?;
    Ok(())
}

fn write_enum_definition<W: Write>(
    w: &mut W,
    enum_raw: &str,
    variants: &[&Definition],
) -> io::Result<()> {
    let ename = to_pascal_case(enum_raw);
    writeln!(w, "#[derive(Clone, Debug, PartialEq)]")?;
    writeln!(w, "pub enum {ename} {{")?;
    for def in variants {
        let vname = to_pascal_case(&def.name);
        if is_empty_struct(def) {
            writeln!(w, "    {vname},")?;
        } else {
            let spath = struct_full_path(def);
            writeln!(w, "    {vname}(Box<{spath}>),")?;
        }
    }
    writeln!(w, "}}")?;

    writeln!(w, "impl crate::Serializable for {ename} {{")?;
    writeln!(w, "    fn serialize(&self, buf: &mut Vec<u8>) {{")?;
    writeln!(w, "        match self {{")?;
    for def in variants {
        let vname = to_pascal_case(&def.name);
        if is_empty_struct(def) {
            writeln!(
                w,
                "            Self::{vname} => 0x{:08x}u32.serialize(buf),",
                def.id
            )?;
        } else {
            writeln!(w, "            Self::{vname}(v) => v.serialize(buf),")?;
        }
    }
    writeln!(w, "        }}")?;
    writeln!(w, "    }}")?;
    writeln!(w, "}}")?;

    writeln!(w, "impl crate::Deserializable for {ename} {{")?;
    writeln!(
        w,
        "    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {{"
    )?;
    writeln!(w, "        use crate::Deserializable;")?;
    writeln!(w, "        let id = u32::deserialize(buf)?;")?;
    writeln!(w, "        match id {{")?;
    for def in variants {
        let vname = to_pascal_case(&def.name);
        if is_empty_struct(def) {
            writeln!(w, "            0x{:08x} => Ok(Self::{vname}),", def.id)?;
        } else {
            let spath = struct_full_path(def);
            writeln!(
                w,
                "            0x{:08x} => Ok(Self::{vname}(Box::new(<{spath}>::deserialize(buf)?))),",
                def.id
            )?;
        }
    }
    writeln!(
        w,
        "            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),"
    )?;
    writeln!(w, "        }}")?;
    writeln!(w, "    }}")?;
    writeln!(w, "}}")?;

    for def in variants {
        let vname = to_pascal_case(&def.name);
        let spath = struct_full_path(def);
        writeln!(w, "impl From<{spath}> for {ename} {{")?;
        if is_empty_struct(def) {
            writeln!(w, "    fn from(_: {spath}) -> Self {{ Self::{vname} }}")?;
        } else {
            writeln!(
                w,
                "    fn from(v: {spath}) -> Self {{ Self::{vname}(Box::new(v)) }}"
            )?;
        }
        writeln!(w, "}}")?;
    }

    writeln!(w)?;
    Ok(())
}

/// Generates a multi-file Rust module tree organized by category and namespace:
/// `out_dir/{mod.rs, common.rs, types/<ns>.rs, enums/<ns>.rs, functions/<ns>.rs}`.
pub fn generate_to_dir(out_dir: &Path, defs: &[Definition], layer: i32) -> io::Result<()> {
    let types_dir = out_dir.join("types");
    let enums_dir = out_dir.join("enums");
    let funcs_dir = out_dir.join("functions");

    fs::create_dir_all(&types_dir)?;
    fs::create_dir_all(&enums_dir)?;
    fs::create_dir_all(&funcs_dir)?;

    // 1. generated/mod.rs
    let root_mod = "\
#![allow(clippy::all, dead_code, unused_variables, unused_imports, non_camel_case_types, non_snake_case)]

pub mod common;
pub mod enums;
pub mod functions;
pub mod types;

pub use common::{LAYER, name_for_id};
";
    write_if_changed(&out_dir.join("mod.rs"), root_mod.as_bytes())?;

    // 2. generated/common.rs
    let mut common_buf = Vec::new();
    writeln!(common_buf, "/// Telegram API schema layer version.")?;
    writeln!(common_buf, "pub const LAYER: i32 = {layer};")?;
    writeln!(common_buf, "\n/// Returns the TL name for a known constructor ID.")?;
    writeln!(common_buf, "pub fn name_for_id(id: u32) -> &'static str {{")?;
    writeln!(common_buf, "    match id {{")?;
    let mut seen_ids = HashSet::new();
    for def in defs {
        if seen_ids.insert(def.id) {
            writeln!(
                common_buf,
                "        0x{:08x} => \"{}\",",
                def.id,
                def.full_name()
            )?;
        }
    }
    writeln!(common_buf, "        _ => \"unknown\",")?;
    writeln!(common_buf, "    }}")?;
    writeln!(common_buf, "}}")?;
    write_if_changed(&out_dir.join("common.rs"), &common_buf)?;

    // Group definitions by namespace.
    let mut types_by_ns: BTreeMap<Option<String>, Vec<&Definition>> = BTreeMap::new();
    let mut funcs_by_ns: BTreeMap<Option<String>, Vec<&Definition>> = BTreeMap::new();
    let mut enums_by_ns: BTreeMap<Option<String>, BTreeMap<String, Vec<&Definition>>> =
        BTreeMap::new();

    for def in defs {
        match def.category {
            Category::Types => {
                types_by_ns
                    .entry(def.namespace.clone())
                    .or_default()
                    .push(def);
                enums_by_ns
                    .entry(def.return_type.namespace.clone())
                    .or_default()
                    .entry(def.return_type.name.clone())
                    .or_default()
                    .push(def);
            }
            Category::Functions => {
                funcs_by_ns
                    .entry(def.namespace.clone())
                    .or_default()
                    .push(def);
            }
        }
    }

    // 3. generated/types/<ns>.rs + generated/types/mod.rs
    let mut types_mod = Vec::new();
    for (ns, list) in &types_by_ns {
        if let Some(ns_name) = ns {
            writeln!(types_mod, "pub mod {ns_name};")?;
            let mut ns_buf = Vec::new();
            for def in list {
                write_struct_definition(&mut ns_buf, def)?;
            }
            write_if_changed(&types_dir.join(format!("{ns_name}.rs")), &ns_buf)?;
        }
    }
    writeln!(types_mod)?;
    if let Some(root_types) = types_by_ns.get(&None) {
        for def in root_types {
            write_struct_definition(&mut types_mod, def)?;
        }
    }
    write_if_changed(&types_dir.join("mod.rs"), &types_mod)?;

    // 4. generated/enums/<ns>.rs + generated/enums/mod.rs
    let mut enums_mod = Vec::new();
    for (ns, map) in &enums_by_ns {
        if let Some(ns_name) = ns {
            writeln!(enums_mod, "pub mod {ns_name};")?;
            let mut ns_buf = Vec::new();
            for (enum_raw, variants) in map {
                write_enum_definition(&mut ns_buf, enum_raw, variants)?;
            }
            write_if_changed(&enums_dir.join(format!("{ns_name}.rs")), &ns_buf)?;
        }
    }
    writeln!(enums_mod)?;
    if let Some(root_enums) = enums_by_ns.get(&None) {
        for (enum_raw, variants) in root_enums {
            write_enum_definition(&mut enums_mod, enum_raw, variants)?;
        }
    }
    write_if_changed(&enums_dir.join("mod.rs"), &enums_mod)?;

    // 5. generated/functions/<ns>.rs + generated/functions/mod.rs
    let mut funcs_mod = Vec::new();
    for (ns, list) in &funcs_by_ns {
        if let Some(ns_name) = ns {
            writeln!(funcs_mod, "pub mod {ns_name};")?;
            let mut ns_buf = Vec::new();
            for def in list {
                write_struct_definition(&mut ns_buf, def)?;
            }
            write_if_changed(&funcs_dir.join(format!("{ns_name}.rs")), &ns_buf)?;
        }
    }
    writeln!(funcs_mod)?;
    if let Some(root_funcs) = funcs_by_ns.get(&None) {
        for def in root_funcs {
            write_struct_definition(&mut funcs_mod, def)?;
        }
    }
    write_if_changed(&funcs_dir.join("mod.rs"), &funcs_mod)?;

    Ok(())
}
