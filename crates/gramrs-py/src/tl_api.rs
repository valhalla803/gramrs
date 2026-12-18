//! Full Layer 222 high-level Rust-native dynamic API engine (`app.api.<namespace>.<method>(**kwargs)`).
//!
//! Exposes all 754 Telegram RPC functions and 1,541 TL constructors directly from Rust
//! with zero `invoke_raw` boilerplate, automatic peer resolution (`"me"`, `"@user"`, `chat_id`),
//! automatic `flags`/`flags2` bitmask calculation, and attribute-accessible `TlObject` results.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use gramrs_mtproto::{PeerRef, TelegramClient};
use pyo3::exceptions::{PyAttributeError, PyKeyError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyList, PyString};

use crate::errors::to_py_err;
use crate::types::extract_peer_ref;

const BOOL_FALSE: u32 = 0xbc79_9737;
const BOOL_TRUE: u32 = 0x9972_75b5;
const VECTOR_ID: u32 = 0x1cb5_c415;

// Common peer constructor IDs (Layer 222)
const INPUT_PEER_SELF: u32 = 0x7da0_7ec9;
const INPUT_PEER_CHAT: u32 = 0x35a9_5cb9;
const INPUT_PEER_USER: u32 = 0xdde8_a54c;
const INPUT_PEER_CHANNEL: u32 = 0x27bc_bbfc;
const INPUT_USER_SELF: u32 = 0xf7c1_b13f;
const INPUT_USER: u32 = 0xf211_58c6;
const INPUT_CHANNEL: u32 = 0xf35a_ec28;

#[derive(Clone, Copy, Debug)]
pub struct TlParamSpec {
    pub name: &'static str,
    pub ty: &'static str,
    pub flag_field: Option<&'static str>,
    pub flag_bit: u8,
    pub is_flag_mask: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct TlEntrySpec {
    pub id: u32,
    pub name: &'static str,
    pub ns: &'static str,
    pub short: &'static str,
    pub snake: &'static str,
    pub ret: &'static str,
    pub params: &'static [TlParamSpec],
}

include!(concat!(env!("OUT_DIR"), "/tl_runtime_schema.rs"));

struct SchemaIndex {
    ctor_by_id: HashMap<u32, &'static TlEntrySpec>,
    ctor_by_name: HashMap<String, &'static TlEntrySpec>,
    fn_by_ns_key: HashMap<(&'static str, String), &'static TlEntrySpec>,
}

fn schema_index() -> &'static SchemaIndex {
    static IDX: OnceLock<SchemaIndex> = OnceLock::new();
    IDX.get_or_init(|| {
        let mut ctor_by_id = HashMap::with_capacity(TL_CONSTRUCTORS.len());
        let mut ctor_by_name = HashMap::with_capacity(TL_CONSTRUCTORS.len() * 3);
        for c in TL_CONSTRUCTORS {
            ctor_by_id.insert(c.id, c);
            ctor_by_name.insert(c.name.to_ascii_lowercase(), c);
            if c.ns == "core" {
                ctor_by_name.insert(c.snake.to_string(), c);
            } else {
                ctor_by_name.insert(format!("{}.{}", c.ns, c.snake), c);
                ctor_by_name.insert(format!("{}_{}", c.ns, c.snake), c);
            }
        }

        let mut fn_by_ns_key = HashMap::with_capacity(TL_FUNCTIONS.len() * 2);
        for f in TL_FUNCTIONS {
            fn_by_ns_key.insert((f.ns, f.snake.to_string()), f);
            fn_by_ns_key.insert((f.ns, f.short.to_ascii_lowercase()), f);
        }

        SchemaIndex {
            ctor_by_id,
            ctor_by_name,
            fn_by_ns_key,
        }
    })
}

fn next_random_id() -> i64 {
    static COUNTER: AtomicI64 = AtomicI64::new(1);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0x5eed_1234);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    nanos ^ seq.wrapping_mul(0x517c_c1b7_2722_0a95)
}

/// GIL-free Rust value representation for dynamic TL serialization & deserialization.
#[derive(Clone, Debug)]
pub enum TlVal {
    Null,
    Bool(bool),
    Int(i64),
    Double(f64),
    Str(String),
    Bytes(Vec<u8>),
    List(Vec<TlVal>),
    Obj {
        ctor: String,
        id: u32,
        fields: Vec<(String, TlVal)>,
    },
    Dict(Vec<(String, TlVal)>),
    PeerShorthand(PeerRef),
}

fn py_to_tl_val(obj: &Bound<'_, PyAny>) -> PyResult<TlVal> {
    if obj.is_none() {
        return Ok(TlVal::Null);
    }
    if let Ok(tl_obj) = obj.extract::<PyRef<'_, TlObject>>() {
        return Ok(TlVal::Obj {
            ctor: tl_obj.ctor.clone(),
            id: tl_obj.id,
            fields: tl_obj.fields.clone(),
        });
    }
    if obj.is_instance_of::<PyBool>() {
        return Ok(TlVal::Bool(obj.extract::<bool>()?));
    }
    if let Ok(b) = obj.cast::<PyBytes>() {
        return Ok(TlVal::Bytes(b.as_bytes().to_vec()));
    }
    if let Ok(s) = obj.cast::<PyString>() {
        return Ok(TlVal::Str(s.to_str()?.to_string()));
    }
    if let Ok(i) = obj.extract::<i64>() {
        return Ok(TlVal::Int(i));
    }
    if let Ok(f) = obj.extract::<f64>() {
        return Ok(TlVal::Double(f));
    }
    if let Ok(list) = obj.cast::<PyList>() {
        let mut out = Vec::with_capacity(list.len());
        for item in list.iter() {
            out.push(py_to_tl_val(&item)?);
        }
        return Ok(TlVal::List(out));
    }
    if let Ok(dict) = obj.cast::<PyDict>() {
        let mut pairs = Vec::with_capacity(dict.len());
        let mut ctor_name: Option<String> = None;
        for (k, v) in dict.iter() {
            let key: String = k.extract()?;
            if key == "_" || key == "_type" {
                ctor_name = Some(v.extract::<String>()?);
            } else {
                pairs.push((key, py_to_tl_val(&v)?));
            }
        }
        if let Some(ctor) = ctor_name {
            let id = schema_index()
                .ctor_by_name
                .get(&ctor.to_ascii_lowercase())
                .map(|c| c.id)
                .unwrap_or(0);
            return Ok(TlVal::Obj {
                ctor,
                id,
                fields: pairs,
            });
        }
        return Ok(TlVal::Dict(pairs));
    }
    // Support passing User / Chat objects directly as peers
    if let Ok(peer) = extract_peer_ref(obj) {
        return Ok(TlVal::PeerShorthand(peer));
    }
    Err(PyTypeError::new_err(format!(
        "unsupported TL argument type: {}",
        obj.get_type().name()?
    )))
}

fn tl_val_to_py(py: Python<'_>, val: &TlVal) -> PyResult<Py<PyAny>> {
    match val {
        TlVal::Null => Ok(py.None()),
        TlVal::Bool(b) => Ok(PyBool::new(py, *b).to_owned().into_any().unbind()),
        TlVal::Int(i) => Ok(i.into_pyobject(py)?.into_any().unbind()),
        TlVal::Double(f) => Ok(f.into_pyobject(py)?.into_any().unbind()),
        TlVal::Str(s) => Ok(PyString::new(py, s).into_any().unbind()),
        TlVal::Bytes(b) => Ok(PyBytes::new(py, b).into_any().unbind()),
        TlVal::List(items) => {
            let py_list = PyList::empty(py);
            for item in items {
                py_list.append(tl_val_to_py(py, item)?)?;
            }
            Ok(py_list.into_any().unbind())
        }
        TlVal::Obj { ctor, id, fields } => {
            let obj = TlObject {
                ctor: ctor.clone(),
                id: *id,
                fields: fields.clone(),
            };
            Ok(Py::new(py, obj)?.into_any())
        }
        TlVal::Dict(pairs) => {
            let d = PyDict::new(py);
            for (k, v) in pairs {
                d.set_item(k, tl_val_to_py(py, v)?)?;
            }
            Ok(d.into_any().unbind())
        }
        TlVal::PeerShorthand(_) => Ok(py.None()),
    }
}

fn tl_val_to_plain_dict(py: Python<'_>, val: &TlVal) -> PyResult<Py<PyAny>> {
    match val {
        TlVal::Obj { ctor, id, fields } => {
            let d = PyDict::new(py);
            d.set_item("_", ctor)?;
            d.set_item("_id", format!("0x{id:08x}"))?;
            for (k, v) in fields {
                d.set_item(k, tl_val_to_plain_dict(py, v)?)?;
            }
            Ok(d.into_any().unbind())
        }
        TlVal::List(items) => {
            let py_list = PyList::empty(py);
            for item in items {
                py_list.append(tl_val_to_plain_dict(py, item)?)?;
            }
            Ok(py_list.into_any().unbind())
        }
        other => tl_val_to_py(py, other),
    }
}

// ─── Binary TL Writer ────────────────────────────────────────────────────────

struct TlWriter {
    buf: Vec<u8>,
}

impl TlWriter {
    fn new() -> Self {
        Self {
            buf: Vec::with_capacity(128),
        }
    }

    fn write_u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn write_i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn write_i64(&mut self, v: i64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn write_f64(&mut self, v: f64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn write_bytes(&mut self, data: &[u8]) {
        let len = data.len();
        let header_len = if len < 254 {
            self.buf.push(len as u8);
            1
        } else {
            self.buf.push(254);
            self.buf.push((len & 0xff) as u8);
            self.buf.push(((len >> 8) & 0xff) as u8);
            self.buf.push(((len >> 16) & 0xff) as u8);
            4
        };
        self.buf.extend_from_slice(data);
        let pad = (4 - ((header_len + len) % 4)) % 4;
        for _ in 0..pad {
            self.buf.push(0);
        }
    }
}

async fn write_peer_resolved(
    client: &TelegramClient,
    w: &mut TlWriter,
    ty: &str,
    val: &TlVal,
) -> Result<bool, String> {
    let peer_ref = match val {
        TlVal::PeerShorthand(p) => p.clone(),
        TlVal::Str(s) => {
            if s.eq_ignore_ascii_case("me") || s.eq_ignore_ascii_case("self") {
                PeerRef::SelfPeer
            } else {
                PeerRef::Username(s.clone())
            }
        }
        TlVal::Int(id) => PeerRef::Id(*id),
        _ => return Ok(false),
    };

    let (kind, id, access_hash) = client
        .resolve_peer_info(&peer_ref)
        .await
        .map_err(|e| e.to_string())?;

    match ty {
        "InputPeer" => match kind.as_str() {
            "self" => w.write_u32(INPUT_PEER_SELF),
            "user" => {
                w.write_u32(INPUT_PEER_USER);
                w.write_i64(id);
                w.write_i64(access_hash);
            }
            "chat" => {
                w.write_u32(INPUT_PEER_CHAT);
                w.write_i64(-id);
            }
            "channel" => {
                w.write_u32(INPUT_PEER_CHANNEL);
                w.write_i64(-1_000_000_000_000 - id);
                w.write_i64(access_hash);
            }
            _ => return Err(format!("cannot convert resolved peer kind '{kind}' to InputPeer")),
        },
        "InputUser" => match kind.as_str() {
            "self" => w.write_u32(INPUT_USER_SELF),
            "user" => {
                w.write_u32(INPUT_USER);
                w.write_i64(id);
                w.write_i64(access_hash);
            }
            _ => return Err(format!("expected user peer for InputUser, got '{kind}'")),
        },
        "InputChannel" => match kind.as_str() {
            "channel" => {
                w.write_u32(INPUT_CHANNEL);
                w.write_i64(-1_000_000_000_000 - id);
                w.write_i64(access_hash);
            }
            _ => return Err(format!("expected channel peer for InputChannel, got '{kind}'")),
        },
        _ => return Ok(false),
    }

    Ok(true)
}

fn find_field<'a>(fields: &'a [(String, TlVal)], name: &str) -> Option<&'a TlVal> {
    fields.iter().find(|(k, _)| k == name).map(|(_, v)| v)
}

fn encode_entry<'a>(
    client: &'a TelegramClient,
    w: &'a mut TlWriter,
    entry: &'static TlEntrySpec,
    fields: &'a [(String, TlVal)],
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'a>> {
    Box::pin(async move {
        w.write_u32(entry.id);

        // Precompute flag bitmasks (`flags`, `flags2`, ...)
        let mut masks: HashMap<&'static str, u32> = HashMap::new();
        for p in entry.params {
            if let Some(ff) = p.flag_field {
                if let Some(val) = find_field(fields, p.name) {
                    let is_set = match (p.ty, val) {
                        ("true", TlVal::Bool(b)) => *b,
                        (_, TlVal::Null) => false,
                        _ => true,
                    };
                    if is_set {
                        *masks.entry(ff).or_insert(0) |= 1u32 << p.flag_bit;
                    }
                }
            }
        }

        for p in entry.params {
            if p.is_flag_mask {
                let mask = masks.get(p.name).copied().unwrap_or(0);
                w.write_u32(mask);
                continue;
            }

            if let Some(ff) = p.flag_field {
                let mask = masks.get(ff).copied().unwrap_or(0);
                if (mask & (1u32 << p.flag_bit)) == 0 {
                    continue;
                }
                if p.ty == "true" {
                    continue;
                }
            }

            if let Some(val) = find_field(fields, p.name) {
                encode_typed_val(client, w, p.ty, val).await?;
            } else if p.name == "random_id" && p.ty == "long" {
                w.write_i64(next_random_id());
            } else if p.ty == "Bool" {
                w.write_u32(BOOL_FALSE);
            } else if p.ty == "int" {
                w.write_i32(0);
            } else if p.ty == "long" {
                w.write_i64(0);
            } else if p.ty == "string" {
                w.write_bytes(b"");
            } else if p.ty == "bytes" {
                w.write_bytes(b"");
            } else if p.ty.starts_with("Vector<") {
                w.write_u32(VECTOR_ID);
                w.write_u32(0);
            } else {
                return Err(format!(
                    "missing required parameter '{}' (type '{}') for {}",
                    p.name, p.ty, entry.name
                ));
            }
        }

        Ok(())
    })
}

fn encode_typed_val<'a>(
    client: &'a TelegramClient,
    w: &'a mut TlWriter,
    ty: &'a str,
    val: &'a TlVal,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'a>> {
    Box::pin(async move {
        if matches!(ty, "InputPeer" | "InputUser" | "InputChannel") {
            if write_peer_resolved(client, w, ty, val).await? {
                return Ok(());
            }
        }

        if let Some(inner) = ty.strip_prefix("Vector<").and_then(|s| s.strip_suffix('>')) {
            let items = match val {
                TlVal::List(v) => v.as_slice(),
                _ => return Err(format!("expected list for {ty}")),
            };
            w.write_u32(VECTOR_ID);
            w.write_u32(items.len() as u32);
            for item in items {
                encode_typed_val(client, w, inner, item).await?;
            }
            return Ok(());
        }

        match ty {
            "int" => match val {
                TlVal::Int(i) => w.write_i32(*i as i32),
                _ => return Err(format!("expected int for {ty}")),
            },
            "long" => match val {
                TlVal::Int(i) => w.write_i64(*i),
                _ => return Err(format!("expected long for {ty}")),
            },
            "double" => match val {
                TlVal::Double(f) => w.write_f64(*f),
                TlVal::Int(i) => w.write_f64(*i as f64),
                _ => return Err(format!("expected float for {ty}")),
            },
            "Bool" => match val {
                TlVal::Bool(b) => w.write_u32(if *b { BOOL_TRUE } else { BOOL_FALSE }),
                _ => return Err(format!("expected bool for {ty}")),
            },
            "true" => {}
            "string" => match val {
                TlVal::Str(s) => w.write_bytes(s.as_bytes()),
                _ => return Err(format!("expected str for {ty}")),
            },
            "bytes" => match val {
                TlVal::Bytes(b) => w.write_bytes(b),
                TlVal::Str(s) => w.write_bytes(s.as_bytes()),
                _ => return Err(format!("expected bytes for {ty}")),
            },
            "int128" => match val {
                TlVal::Bytes(b) if b.len() == 16 => w.buf.extend_from_slice(b),
                _ => return Err("expected 16-byte bytes for int128".to_string()),
            },
            "int256" => match val {
                TlVal::Bytes(b) if b.len() == 32 => w.buf.extend_from_slice(b),
                _ => return Err("expected 32-byte bytes for int256".to_string()),
            },
            "!X" => match val {
                TlVal::Bytes(b) => w.buf.extend_from_slice(b),
                TlVal::Obj { ctor, fields, .. } => {
                    let spec = schema_index()
                        .ctor_by_name
                        .get(&ctor.to_ascii_lowercase())
                        .copied()
                        .ok_or_else(|| format!("unknown TL constructor '{ctor}'"))?;
                    encode_entry(client, w, spec, fields).await?;
                }
                _ => return Err("expected TlObject or raw bytes for !X".to_string()),
            },
            _ => match val {
                TlVal::Obj { ctor, fields, .. } => {
                    let spec = schema_index()
                        .ctor_by_name
                        .get(&ctor.to_ascii_lowercase())
                        .copied()
                        .ok_or_else(|| format!("unknown TL constructor '{ctor}' for type '{ty}'"))?;
                    encode_entry(client, w, spec, fields).await?;
                }
                _ => {
                    return Err(format!(
                        "expected TlObject or dict with '_' key for TL type '{ty}'"
                    ));
                }
            },
        }
        Ok(())
    })
}

// ─── Binary TL Reader ────────────────────────────────────────────────────────

struct TlReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> TlReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn read_exact(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.pos + n > self.data.len() {
            return Err("unexpected EOF while decoding TL response".to_string());
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    fn read_u32(&mut self) -> Result<u32, String> {
        let b = self.read_exact(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_i32(&mut self) -> Result<i32, String> {
        let b = self.read_exact(4)?;
        Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_i64(&mut self) -> Result<i64, String> {
        let b = self.read_exact(8)?;
        Ok(i64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_f64(&mut self) -> Result<f64, String> {
        let b = self.read_exact(8)?;
        Ok(f64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_bytes(&mut self) -> Result<Vec<u8>, String> {
        let first = self.read_exact(1)?[0];
        let (len, header_len) = if first < 254 {
            (first as usize, 1usize)
        } else {
            let b = self.read_exact(3)?;
            let l = (b[0] as usize) | ((b[1] as usize) << 8) | ((b[2] as usize) << 16);
            (l, 4usize)
        };
        let payload = self.read_exact(len)?.to_vec();
        let pad = (4 - ((header_len + len) % 4)) % 4;
        if pad > 0 {
            let _ = self.read_exact(pad)?;
        }
        Ok(payload)
    }
}

fn decode_typed_val(r: &mut TlReader<'_>, ty: &str) -> Result<TlVal, String> {
    if let Some(inner) = ty.strip_prefix("Vector<").and_then(|s| s.strip_suffix('>')) {
        let vec_id = r.read_u32()?;
        if vec_id != VECTOR_ID {
            return Err(format!("expected Vector#1cb5c415, got 0x{vec_id:08x}"));
        }
        let count = r.read_u32()? as usize;
        let mut items = Vec::with_capacity(count.min(4096));
        for _ in 0..count {
            items.push(decode_typed_val(r, inner)?);
        }
        return Ok(TlVal::List(items));
    }

    match ty {
        "int" => Ok(TlVal::Int(r.read_i32()? as i64)),
        "long" => Ok(TlVal::Int(r.read_i64()?)),
        "double" => Ok(TlVal::Double(r.read_f64()?)),
        "string" => {
            let b = r.read_bytes()?;
            Ok(TlVal::Str(String::from_utf8_lossy(&b).into_owned()))
        }
        "bytes" => Ok(TlVal::Bytes(r.read_bytes()?)),
        "int128" => Ok(TlVal::Bytes(r.read_exact(16)?.to_vec())),
        "int256" => Ok(TlVal::Bytes(r.read_exact(32)?.to_vec())),
        "Bool" => match r.read_u32()? {
            BOOL_TRUE => Ok(TlVal::Bool(true)),
            BOOL_FALSE => Ok(TlVal::Bool(false)),
            other => Err(format!("unexpected Bool constructor 0x{other:08x}")),
        },
        "true" => Ok(TlVal::Bool(true)),
        _ => decode_boxed(r),
    }
}

fn decode_boxed(r: &mut TlReader<'_>) -> Result<TlVal, String> {
    let id = r.read_u32()?;
    match id {
        BOOL_TRUE => return Ok(TlVal::Bool(true)),
        BOOL_FALSE => return Ok(TlVal::Bool(false)),
        VECTOR_ID => {
            let count = r.read_u32()? as usize;
            let mut items = Vec::with_capacity(count.min(4096));
            for _ in 0..count {
                items.push(decode_boxed(r)?);
            }
            return Ok(TlVal::List(items));
        }
        _ => {}
    }

    let Some(spec) = schema_index().ctor_by_id.get(&id).copied() else {
        let mut raw = id.to_le_bytes().to_vec();
        if r.pos < r.data.len() {
            raw.extend_from_slice(&r.data[r.pos..]);
            r.pos = r.data.len();
        }
        return Ok(TlVal::Obj {
            ctor: format!("unknown_0x{id:08x}"),
            id,
            fields: vec![("raw".to_string(), TlVal::Bytes(raw))],
        });
    };

    let mut masks: HashMap<&'static str, u32> = HashMap::new();
    let mut fields = Vec::with_capacity(spec.params.len());

    for p in spec.params {
        if p.is_flag_mask {
            let m = r.read_u32()?;
            masks.insert(p.name, m);
            continue;
        }

        if let Some(ff) = p.flag_field {
            let m = masks.get(ff).copied().unwrap_or(0);
            let is_set = (m & (1u32 << p.flag_bit)) != 0;
            if p.ty == "true" {
                fields.push((p.name.to_string(), TlVal::Bool(is_set)));
                continue;
            }
            if !is_set {
                fields.push((p.name.to_string(), TlVal::Null));
                continue;
            }
        }

        let v = decode_typed_val(r, p.ty)?;
        fields.push((p.name.to_string(), v));
    }

    Ok(TlVal::Obj {
        ctor: spec.name.to_string(),
        id,
        fields,
    })
}

// ─── PyO3 Exposed Classes ────────────────────────────────────────────────────

/// High-level Rust-backed Telegram TL object with attribute and dict access.
#[pyclass(name = "TlObject", from_py_object)]
#[derive(Clone, Debug)]
pub struct TlObject {
    pub ctor: String,
    pub id: u32,
    pub fields: Vec<(String, TlVal)>,
}

#[pymethods]
impl TlObject {
    #[getter]
    pub fn _type(&self) -> &str {
        &self.ctor
    }

    #[getter]
    pub fn _id(&self) -> String {
        format!("0x{:08x}", self.id)
    }

    pub fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        d.set_item("_", &self.ctor)?;
        d.set_item("_id", format!("0x{:08x}", self.id))?;
        for (k, v) in &self.fields {
            d.set_item(k, tl_val_to_plain_dict(py, v)?)?;
        }
        Ok(d)
    }

    fn __getattr__(&self, py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
        if let Some((_, val)) = self.fields.iter().find(|(k, _)| k == name) {
            return tl_val_to_py(py, val);
        }
        Err(PyAttributeError::new_err(format!(
            "TlObject('{}') has no attribute '{}'",
            self.ctor, name
        )))
    }

    fn __getitem__(&self, py: Python<'_>, key: &str) -> PyResult<Py<PyAny>> {
        if key == "_" || key == "_type" {
            return Ok(PyString::new(py, &self.ctor).into_any().unbind());
        }
        if key == "_id" {
            return Ok(PyString::new(py, &format!("0x{:08x}", self.id)).into_any().unbind());
        }
        if let Some((_, val)) = self.fields.iter().find(|(k, _)| k == key) {
            return tl_val_to_py(py, val);
        }
        Err(PyKeyError::new_err(key.to_string()))
    }

    fn __dir__(&self) -> Vec<String> {
        let mut out = vec!["_type".to_string(), "_id".to_string(), "to_dict".to_string()];
        out.extend(self.fields.iter().map(|(k, _)| k.clone()));
        out
    }

    fn __repr__(&self) -> String {
        let keys: Vec<&str> = self.fields.iter().map(|(k, _)| k.as_str()).collect();
        format!(
            "TlObject(type='{}', id=0x{:08x}, fields=[{}])",
            self.ctor,
            self.id,
            keys.join(", ")
        )
    }
}

/// Callable constructor factory returned by `app.api.types.<constructor>(**kwargs)`.
#[pyclass(name = "TlConstructor")]
pub struct TlConstructor {
    spec: &'static TlEntrySpec,
}

#[pymethods]
impl TlConstructor {
    #[pyo3(signature = (**kwargs))]
    fn __call__(&self, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<TlObject> {
        let mut fields = Vec::new();
        if let Some(kw) = kwargs {
            for (k, v) in kw.iter() {
                let key: String = k.extract()?;
                fields.push((key, py_to_tl_val(&v)?));
            }
        }
        Ok(TlObject {
            ctor: self.spec.name.to_string(),
            id: self.spec.id,
            fields,
        })
    }

    fn __repr__(&self) -> String {
        format!("TlConstructor('{}', id=0x{:08x})", self.spec.name, self.spec.id)
    }
}

/// Namespace of Layer 222 TL constructors (`app.api.types.<name>` or `app.api.types.<ns>.<name>`).
#[pyclass(name = "TlTypes")]
pub struct TlTypes {
    ns: Option<&'static str>,
}

#[pymethods]
impl TlTypes {
    fn __getattr__(&self, py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
        let lower = name.to_ascii_lowercase();
        if self.ns.is_none() {
            if let Some(&found_ns) = TL_CT_NAMESPACES.iter().find(|&&n| n == lower) {
                return Ok(Py::new(py, TlTypes { ns: Some(found_ns) })?.into_any());
            }
        }
        let target_ns = self.ns.unwrap_or("core");
        if let Some(spec) = TL_CONSTRUCTORS
            .iter()
            .find(|c| c.ns == target_ns && (c.snake == lower || c.short.eq_ignore_ascii_case(&lower)))
        {
            return Ok(Py::new(py, TlConstructor { spec })?.into_any());
        }
        if self.ns.is_none() {
            if let Some(spec) = schema_index().ctor_by_name.get(&lower).copied() {
                return Ok(Py::new(py, TlConstructor { spec })?.into_any());
            }
        }
        Err(PyAttributeError::new_err(format!(
            "unknown TL constructor or namespace '{name}'"
        )))
    }

    fn __dir__(&self) -> Vec<String> {
        let target_ns = self.ns.unwrap_or("core");
        let mut out: Vec<String> = TL_CONSTRUCTORS
            .iter()
            .filter(|c| c.ns == target_ns)
            .map(|c| c.snake.to_string())
            .collect();
        if self.ns.is_none() {
            out.extend(TL_CT_NAMESPACES.iter().filter(|&&n| n != "core").map(|s| (*s).to_string()));
        }
        out
    }

    fn __repr__(&self) -> String {
        match self.ns {
            Some(n) => format!("TlTypes(namespace='{n}', layer={TL_LAYER})"),
            None => format!("TlTypes(constructors={}, layer={TL_LAYER})", TL_CONSTRUCTORS.len()),
        }
    }
}

/// Callable async Rust RPC method returned by `app.api.<namespace>.<method>`.
#[pyclass(name = "ApiMethod")]
pub struct ApiMethod {
    client: Arc<TelegramClient>,
    spec: &'static TlEntrySpec,
}

#[pymethods]
impl ApiMethod {
    #[getter]
    pub fn name(&self) -> &str {
        self.spec.name
    }

    #[getter]
    pub fn id(&self) -> String {
        format!("0x{:08x}", self.spec.id)
    }

    #[getter]
    pub fn returns(&self) -> &str {
        self.spec.ret
    }

    #[pyo3(signature = (**kwargs))]
    fn __call__<'py>(
        &self,
        py: Python<'py>,
        kwargs: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut fields = Vec::new();
        if let Some(kw) = kwargs {
            for (k, v) in kw.iter() {
                let key: String = k.extract()?;
                fields.push((key, py_to_tl_val(&v)?));
            }
        }
        let client = Arc::clone(&self.client);
        let spec = self.spec;

        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let mut writer = TlWriter::new();
            encode_entry(&client, &mut writer, spec, &fields)
                .await
                .map_err(PyValueError::new_err)?;

            let raw_resp = client.invoke_raw(&writer.buf).await.map_err(to_py_err)?;

            let mut reader = TlReader::new(&raw_resp);
            let decoded = decode_typed_val(&mut reader, spec.ret)
                .map_err(PyValueError::new_err)?;

            Python::attach(|py| tl_val_to_py(py, &decoded))
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "ApiMethod('{}', id=0x{:08x}, returns='{}')",
            self.spec.name, self.spec.id, self.spec.ret
        )
    }
}

/// Namespace proxy (`app.api.account`, `app.api.messages`, `app.api.payments`, ...).
#[pyclass(name = "ApiNamespace")]
pub struct ApiNamespace {
    client: Arc<TelegramClient>,
    ns: &'static str,
}

#[pymethods]
impl ApiNamespace {
    fn __getattr__(&self, name: &str) -> PyResult<ApiMethod> {
        let key = name.to_ascii_lowercase();
        if let Some(spec) = schema_index().fn_by_ns_key.get(&(self.ns, key)).copied() {
            return Ok(ApiMethod {
                client: Arc::clone(&self.client),
                spec,
            });
        }
        Err(PyAttributeError::new_err(format!(
            "Telegram API namespace '{}' has no method '{}'",
            self.ns, name
        )))
    }

    fn __dir__(&self) -> Vec<String> {
        TL_FUNCTIONS
            .iter()
            .filter(|f| f.ns == self.ns)
            .map(|f| f.snake.to_string())
            .collect()
    }

    fn __repr__(&self) -> String {
        let count = TL_FUNCTIONS.iter().filter(|f| f.ns == self.ns).count();
        format!("ApiNamespace('{}', methods={}, layer={TL_LAYER})", self.ns, count)
    }
}

/// Root Telegram Layer 222 API namespace (`app.api`), 100% implemented in Rust.
#[pyclass(name = "ApiRoot")]
pub struct ApiRoot {
    pub(crate) client: Arc<TelegramClient>,
}

#[pymethods]
impl ApiRoot {
    #[getter]
    pub fn layer(&self) -> i32 {
        TL_LAYER
    }

    #[getter]
    pub fn types(&self) -> TlTypes {
        TlTypes { ns: None }
    }

    fn __getattr__(&self, py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
        let lower = name.to_ascii_lowercase();
        if let Some(&ns) = TL_FN_NAMESPACES.iter().find(|&&n| n == lower) {
            return Ok(Py::new(
                py,
                ApiNamespace {
                    client: Arc::clone(&self.client),
                    ns,
                },
            )?
            .into_any());
        }
        if let Some(spec) = schema_index().fn_by_ns_key.get(&("core", lower)).copied() {
            return Ok(Py::new(
                py,
                ApiMethod {
                    client: Arc::clone(&self.client),
                    spec,
                },
            )?
            .into_any());
        }
        Err(PyAttributeError::new_err(format!(
            "app.api has no namespace or method '{name}'"
        )))
    }

    fn __dir__(&self) -> Vec<String> {
        let mut out: Vec<String> = TL_FN_NAMESPACES.iter().map(|s| (*s).to_string()).collect();
        out.push("types".to_string());
        out.push("layer".to_string());
        out
    }

    fn __repr__(&self) -> String {
        format!(
            "ApiRoot(layer={TL_LAYER}, namespaces={}, functions={}, constructors={})",
            TL_FN_NAMESPACES.len(),
            TL_FUNCTIONS.len(),
            TL_CONSTRUCTORS.len()
        )
    }
}
