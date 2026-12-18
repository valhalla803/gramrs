//! Pure-Rust `redb` embedded ACID key-value database wrapper exposed as `gramrs.db`.
//!
//! All storage, B+Tree indexing, binary value serialization, MVCC transactions,
//! multimap tables, savepoints, and compaction run 100% in Rust with zero Python
//! runtime overhead and zero `unsafe` code.

use std::ops::Bound as RangeBound;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};

use pyo3::exceptions::{PyKeyError, PyRuntimeError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use redb::{
    Database as RedbDatabase, Durability, MultimapTableDefinition, MultimapTableHandle,
    ReadTransaction as RedbReadTransaction, ReadableMultimapTable, ReadableTable,
    ReadableTableMetadata, TableDefinition, TableError, TableHandle,
    WriteTransaction as RedbWriteTransaction,
};

pyo3::create_exception!(gramrs.db, DatabaseError, PyRuntimeError);

fn db_err(err: impl std::fmt::Display) -> PyErr {
    DatabaseError::new_err(err.to_string())
}

// ─── Key Encoding (Order-Preserving B+Tree Keys) ─────────────────────────────
//
// In typed mode (`raw = false`):
//   0x01 + i64 big-endian (sign-bit flipped) -> exact numerical ascending order
//   0x02 + raw bytes                         -> exact bytewise order
//   0x03 + UTF-8 bytes                       -> exact lexicographical order & O(log N) prefix scans
//
// In raw mode (`raw = true`):
//   Untouched raw `&[u8]` directly stored in redb.

const KEY_TAG_INT: u8 = 0x01;
const KEY_TAG_BYTES: u8 = 0x02;
const KEY_TAG_STR: u8 = 0x03;

fn encode_key(obj: &Bound<'_, PyAny>, raw: bool) -> PyResult<Vec<u8>> {
    if raw {
        if let Ok(b) = obj.cast::<PyBytes>() {
            return Ok(b.as_bytes().to_vec());
        }
        return Err(PyTypeError::new_err(
            "raw=True tables require `bytes` keys",
        ));
    }

    if obj.is_instance_of::<PyBool>() {
        return Err(PyTypeError::new_err(
            "Database keys must be `str`, `int`, or `bytes` (not `bool`)",
        ));
    }
    if let Ok(s) = obj.cast::<PyString>() {
        let utf8 = s.to_str()?;
        let mut out = Vec::with_capacity(1 + utf8.len());
        out.push(KEY_TAG_STR);
        out.extend_from_slice(utf8.as_bytes());
        return Ok(out);
    }
    if let Ok(i) = obj.cast::<PyInt>() {
        let n: i64 = i.extract().map_err(|_| {
            PyValueError::new_err("Integer keys must fit in signed 64-bit range (i64)")
        })?;
        let ordered = (n as u64) ^ (1u64 << 63);
        let mut out = Vec::with_capacity(9);
        out.push(KEY_TAG_INT);
        out.extend_from_slice(&ordered.to_be_bytes());
        return Ok(out);
    }
    if let Ok(b) = obj.cast::<PyBytes>() {
        let bytes = b.as_bytes();
        let mut out = Vec::with_capacity(1 + bytes.len());
        out.push(KEY_TAG_BYTES);
        out.extend_from_slice(bytes);
        return Ok(out);
    }

    Err(PyTypeError::new_err(
        "Database keys must be `str`, `int`, or `bytes`",
    ))
}

fn decode_key(py: Python<'_>, data: &[u8], raw: bool) -> PyResult<Py<PyAny>> {
    if raw {
        return Ok(PyBytes::new(py, data).into_any().unbind());
    }
    let (&tag, rest) = data
        .split_first()
        .ok_or_else(|| DatabaseError::new_err("Corrupt empty key in typed table"))?;
    match tag {
        KEY_TAG_INT => {
            let arr: [u8; 8] = rest
                .try_into()
                .map_err(|_| DatabaseError::new_err("Corrupt int key length"))?;
            let ordered = u64::from_be_bytes(arr);
            let n = (ordered ^ (1u64 << 63)) as i64;
            Ok(n.into_pyobject(py)?.into_any().unbind())
        }
        KEY_TAG_BYTES => Ok(PyBytes::new(py, rest).into_any().unbind()),
        KEY_TAG_STR => {
            let s = std::str::from_utf8(rest)
                .map_err(|e| DatabaseError::new_err(format!("Corrupt UTF-8 key: {e}")))?;
            Ok(PyString::new(py, s).into_any().unbind())
        }
        _ => Ok(PyBytes::new(py, data).into_any().unbind()),
    }
}

/// Computes the exclusive upper bound for a byte prefix scan.
fn next_prefix(prefix: &[u8]) -> Option<Vec<u8>> {
    let mut upper = prefix.to_vec();
    while let Some(last) = upper.pop() {
        if last < 0xFF {
            upper.push(last + 1);
            return Some(upper);
        }
    }
    None
}

// ─── Native Rust Binary Value Codec (Zero Python JSON/Pickle) ────────────────
//
// Compact tagged format supporting all native Python data types:
//   0x00 = None
//   0x01 = False
//   0x02 = True
//   0x03 = i64 (8B LE)
//   0x04 = f64 (8B LE)
//   0x05 = str (u32 LE len + UTF-8)
//   0x06 = bytes (u32 LE len + raw bytes)
//   0x07 = list (u32 LE count + items...)
//   0x08 = dict (u32 LE count + (key, val)...)
//   0x09 = big int (u32 LE len + signed two's-complement LE bytes)

const VAL_NONE: u8 = 0x00;
const VAL_FALSE: u8 = 0x01;
const VAL_TRUE: u8 = 0x02;
const VAL_I64: u8 = 0x03;
const VAL_F64: u8 = 0x04;
const VAL_STR: u8 = 0x05;
const VAL_BYTES: u8 = 0x06;
const VAL_LIST: u8 = 0x07;
const VAL_DICT: u8 = 0x08;
const VAL_I128: u8 = 0x09;

fn encode_value_into(obj: &Bound<'_, PyAny>, out: &mut Vec<u8>) -> PyResult<()> {
    if obj.is_none() {
        out.push(VAL_NONE);
        return Ok(());
    }
    if obj.is_instance_of::<PyBool>() {
        let b: bool = obj.extract()?;
        out.push(if b { VAL_TRUE } else { VAL_FALSE });
        return Ok(());
    }
    if let Ok(i) = obj.cast::<PyInt>() {
        if let Ok(v) = i.extract::<i64>() {
            out.push(VAL_I64);
            out.extend_from_slice(&v.to_le_bytes());
            return Ok(());
        }
        if let Ok(v) = i.extract::<i128>() {
            out.push(VAL_I128);
            out.extend_from_slice(&v.to_le_bytes());
            return Ok(());
        }
        return Err(PyValueError::new_err(
            "Integer value exceeds 128-bit signed range",
        ));
    }
    if let Ok(f) = obj.cast::<PyFloat>() {
        let v: f64 = f.extract()?;
        out.push(VAL_F64);
        out.extend_from_slice(&v.to_le_bytes());
        return Ok(());
    }
    if let Ok(s) = obj.cast::<PyString>() {
        let utf8 = s.to_str()?;
        let len: u32 = utf8
            .len()
            .try_into()
            .map_err(|_| PyValueError::new_err("String value exceeds 4 GiB"))?;
        out.push(VAL_STR);
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(utf8.as_bytes());
        return Ok(());
    }
    if let Ok(b) = obj.cast::<PyBytes>() {
        let bytes = b.as_bytes();
        let len: u32 = bytes
            .len()
            .try_into()
            .map_err(|_| PyValueError::new_err("Bytes value exceeds 4 GiB"))?;
        out.push(VAL_BYTES);
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(bytes);
        return Ok(());
    }
    if let Ok(list) = obj.cast::<PyList>() {
        let len: u32 = list
            .len()
            .try_into()
            .map_err(|_| PyValueError::new_err("List exceeds u32 length"))?;
        out.push(VAL_LIST);
        out.extend_from_slice(&len.to_le_bytes());
        for item in list.iter() {
            encode_value_into(&item, out)?;
        }
        return Ok(());
    }
    if let Ok(tup) = obj.cast::<PyTuple>() {
        let len: u32 = tup
            .len()
            .try_into()
            .map_err(|_| PyValueError::new_err("Tuple exceeds u32 length"))?;
        out.push(VAL_LIST);
        out.extend_from_slice(&len.to_le_bytes());
        for item in tup.iter() {
            encode_value_into(&item, out)?;
        }
        return Ok(());
    }
    if let Ok(dict) = obj.cast::<PyDict>() {
        let len: u32 = dict
            .len()
            .try_into()
            .map_err(|_| PyValueError::new_err("Dict exceeds u32 length"))?;
        out.push(VAL_DICT);
        out.extend_from_slice(&len.to_le_bytes());
        for (k, v) in dict.iter() {
            encode_value_into(&k, out)?;
            encode_value_into(&v, out)?;
        }
        return Ok(());
    }

    Err(PyTypeError::new_err(format!(
        "Unsupported value type `{}`; supported types: None, bool, int, float, str, bytes, list, tuple, dict",
        obj.get_type().name()?
    )))
}

fn encode_value(obj: &Bound<'_, PyAny>, raw: bool) -> PyResult<Vec<u8>> {
    if raw {
        if let Ok(b) = obj.cast::<PyBytes>() {
            return Ok(b.as_bytes().to_vec());
        }
        return Err(PyTypeError::new_err(
            "raw=True tables require `bytes` values",
        ));
    }
    let mut out = Vec::with_capacity(32);
    encode_value_into(obj, &mut out)?;
    Ok(out)
}

fn read_bytes<'a>(data: &'a [u8], pos: &mut usize, n: usize) -> PyResult<&'a [u8]> {
    let end = pos
        .checked_add(n)
        .ok_or_else(|| DatabaseError::new_err("Corrupt value length overflow"))?;
    if end > data.len() {
        return Err(DatabaseError::new_err("Unexpected EOF while decoding value"));
    }
    let slice = &data[*pos..end];
    *pos = end;
    Ok(slice)
}

fn decode_value_at(py: Python<'_>, data: &[u8], pos: &mut usize) -> PyResult<Py<PyAny>> {
    let tag = read_bytes(data, pos, 1)?[0];
    match tag {
        VAL_NONE => Ok(py.None()),
        VAL_FALSE => Ok(false.into_pyobject(py)?.to_owned().into_any().unbind()),
        VAL_TRUE => Ok(true.into_pyobject(py)?.to_owned().into_any().unbind()),
        VAL_I64 => {
            let b: [u8; 8] = read_bytes(data, pos, 8)?
                .try_into()
                .map_err(|_| DatabaseError::new_err("Corrupt i64 value"))?;
            Ok(i64::from_le_bytes(b).into_pyobject(py)?.into_any().unbind())
        }
        VAL_I128 => {
            let b: [u8; 16] = read_bytes(data, pos, 16)?
                .try_into()
                .map_err(|_| DatabaseError::new_err("Corrupt i128 value"))?;
            Ok(i128::from_le_bytes(b)
                .into_pyobject(py)?
                .into_any()
                .unbind())
        }
        VAL_F64 => {
            let b: [u8; 8] = read_bytes(data, pos, 8)?
                .try_into()
                .map_err(|_| DatabaseError::new_err("Corrupt f64 value"))?;
            Ok(f64::from_le_bytes(b).into_pyobject(py)?.into_any().unbind())
        }
        VAL_STR => {
            let len_b: [u8; 4] = read_bytes(data, pos, 4)?
                .try_into()
                .map_err(|_| DatabaseError::new_err("Corrupt str length"))?;
            let len = u32::from_le_bytes(len_b) as usize;
            let raw = read_bytes(data, pos, len)?;
            let s = std::str::from_utf8(raw)
                .map_err(|e| DatabaseError::new_err(format!("Corrupt UTF-8 value: {e}")))?;
            Ok(PyString::new(py, s).into_any().unbind())
        }
        VAL_BYTES => {
            let len_b: [u8; 4] = read_bytes(data, pos, 4)?
                .try_into()
                .map_err(|_| DatabaseError::new_err("Corrupt bytes length"))?;
            let len = u32::from_le_bytes(len_b) as usize;
            let raw = read_bytes(data, pos, len)?;
            Ok(PyBytes::new(py, raw).into_any().unbind())
        }
        VAL_LIST => {
            let len_b: [u8; 4] = read_bytes(data, pos, 4)?
                .try_into()
                .map_err(|_| DatabaseError::new_err("Corrupt list length"))?;
            let count = u32::from_le_bytes(len_b) as usize;
            let mut items = Vec::with_capacity(count.min(4096));
            for _ in 0..count {
                items.push(decode_value_at(py, data, pos)?);
            }
            Ok(PyList::new(py, items)?.into_any().unbind())
        }
        VAL_DICT => {
            let len_b: [u8; 4] = read_bytes(data, pos, 4)?
                .try_into()
                .map_err(|_| DatabaseError::new_err("Corrupt dict length"))?;
            let count = u32::from_le_bytes(len_b) as usize;
            let dict = PyDict::new(py);
            for _ in 0..count {
                let k = decode_value_at(py, data, pos)?;
                let v = decode_value_at(py, data, pos)?;
                dict.set_item(k, v)?;
            }
            Ok(dict.into_any().unbind())
        }
        other => Err(DatabaseError::new_err(format!(
            "Unknown value tag 0x{other:02x}"
        ))),
    }
}

fn decode_value(py: Python<'_>, data: &[u8], raw: bool) -> PyResult<Py<PyAny>> {
    if raw {
        return Ok(PyBytes::new(py, data).into_any().unbind());
    }
    let mut pos = 0usize;
    decode_value_at(py, data, &mut pos)
}

fn parse_durability(name: &str) -> PyResult<Durability> {
    match name.to_ascii_lowercase().as_str() {
        "immediate" => Ok(Durability::Immediate),
        "eventual" => Ok(Durability::Eventual),
        "none" => Ok(Durability::None),
        _ => Err(PyValueError::new_err(format!(
            "Invalid durability `{name}`; expected 'immediate', 'eventual', or 'none'"
        ))),
    }
}

// ─── Shared Database Handle ──────────────────────────────────────────────────

struct DbInner {
    path: PathBuf,
    read_only: bool,
    handle: RwLock<Option<RedbDatabase>>,
}

impl DbInner {
    fn begin_read(&self) -> PyResult<RedbReadTransaction> {
        let guard = self.handle.read().map_err(db_err)?;
        match guard.as_ref() {
            Some(db) => db.begin_read().map_err(db_err),
            None => Err(DatabaseError::new_err("Database is closed")),
        }
    }

    fn begin_write(&self, durability: Option<Durability>) -> PyResult<RedbWriteTransaction> {
        if self.read_only {
            return Err(DatabaseError::new_err(
                "Cannot start write transaction on a read-only database",
            ));
        }
        let guard = self.handle.read().map_err(db_err)?;
        match guard.as_ref() {
            Some(db) => {
                let mut tx = db.begin_write().map_err(db_err)?;
                if let Some(d) = durability {
                    tx.set_durability(d);
                }
                Ok(tx)
            }
            None => Err(DatabaseError::new_err("Database is closed")),
        }
    }

    fn is_open(&self) -> bool {
        self.handle.read().map(|g| g.is_some()).unwrap_or(false)
    }

    fn is_read_only(&self) -> bool {
        self.read_only
    }
}

// ─── Internal Table Helpers ──────────────────────────────────────────────────

fn collect_range_from_readable<'a, T>(
    py: Python<'_>,
    table: &T,
    bounds: (RangeBound<&'a [u8]>, RangeBound<&'a [u8]>),
    reverse: bool,
    limit: Option<usize>,
    raw: bool,
    mode: ScanMode,
) -> PyResult<Py<PyList>>
where
    T: ReadableTable<&'static [u8], &'static [u8]>,
{
    let iter = table.range::<&[u8]>(bounds).map_err(db_err)?;
    let list = PyList::empty(py);
    let max_items = limit.unwrap_or(usize::MAX);

    let push_entry = |k_bytes: &[u8], v_bytes: &[u8]| -> PyResult<()> {
        match mode {
            ScanMode::Keys => {
                let k = decode_key(py, k_bytes, raw)?;
                list.append(k)?;
            }
            ScanMode::Values => {
                let v = decode_value(py, v_bytes, raw)?;
                list.append(v)?;
            }
            ScanMode::Items => {
                let k = decode_key(py, k_bytes, raw)?;
                let v = decode_value(py, v_bytes, raw)?;
                let pair = PyTuple::new(py, [k, v])?;
                list.append(pair)?;
            }
        }
        Ok(())
    };

    if reverse {
        for (count, entry) in iter.rev().enumerate() {
            if count >= max_items {
                break;
            }
            let (k, v) = entry.map_err(db_err)?;
            push_entry(k.value(), v.value())?;
        }
    } else {
        for (count, entry) in iter.enumerate() {
            if count >= max_items {
                break;
            }
            let (k, v) = entry.map_err(db_err)?;
            push_entry(k.value(), v.value())?;
        }
    }

    Ok(list.unbind())
}

#[derive(Clone, Copy)]
enum ScanMode {
    Keys,
    Values,
    Items,
}

fn build_prefix_bounds(
    prefix: Option<&Bound<'_, PyAny>>,
    raw: bool,
) -> PyResult<(Option<Vec<u8>>, Option<Vec<u8>>)> {
    let Some(p) = prefix else {
        return Ok((None, None));
    };
    let start = encode_key(p, raw)?;
    let end = next_prefix(&start);
    Ok((Some(start), end))
}

fn as_slice_bounds<'a>(
    start: &'a Option<Vec<u8>>,
    end: &'a Option<Vec<u8>>,
    inclusive_end: bool,
) -> (RangeBound<&'a [u8]>, RangeBound<&'a [u8]>) {
    let lo = match start {
        Some(s) => RangeBound::Included(s.as_slice()),
        None => RangeBound::Unbounded,
    };
    let hi = match end {
        Some(e) if inclusive_end => RangeBound::Included(e.as_slice()),
        Some(e) => RangeBound::Excluded(e.as_slice()),
        None => RangeBound::Unbounded,
    };
    (lo, hi)
}

fn collect_kv_pairs(
    items: &Bound<'_, PyAny>,
    raw: bool,
) -> PyResult<Vec<(Vec<u8>, Vec<u8>)>> {
    let mut pairs = Vec::new();
    if let Ok(dict) = items.cast::<PyDict>() {
        pairs.reserve(dict.len());
        for (k, v) in dict.iter() {
            pairs.push((encode_key(&k, raw)?, encode_value(&v, raw)?));
        }
        return Ok(pairs);
    }
    for entry in items.try_iter()? {
        let entry = entry?;
        let (k, v): (Bound<'_, PyAny>, Bound<'_, PyAny>) = entry.extract().map_err(|_| {
            PyTypeError::new_err("items must be a dict or an iterable of (key, value) pairs")
        })?;
        pairs.push((encode_key(&k, raw)?, encode_value(&v, raw)?));
    }
    Ok(pairs)
}

// ─── Database ────────────────────────────────────────────────────────────────

/// Pure-Rust `redb` ACID embedded database.
#[pyclass(name = "Database")]
pub struct Database {
    inner: Arc<DbInner>,
}

#[pymethods]
impl Database {
    /// Creates a new database file or opens an existing one.
    #[staticmethod]
    #[pyo3(signature = (path, *, cache_size=None))]
    pub fn create(py: Python<'_>, path: &str, cache_size: Option<usize>) -> PyResult<Self> {
        let p = PathBuf::from(path);
        let p_clone = p.clone();
        let db = py
            .detach(move || {
                let mut builder = RedbDatabase::builder();
                if let Some(sz) = cache_size {
                    builder.set_cache_size(sz);
                }
                builder.create(p_clone)
            })
            .map_err(db_err)?;
        Ok(Self {
            inner: Arc::new(DbInner {
                path: p,
                read_only: false,
                handle: RwLock::new(Some(db)),
            }),
        })
    }

    /// Opens an existing database file (or creates it if `create=True`).
    #[staticmethod]
    #[pyo3(signature = (path, *, create=true, cache_size=None, read_only=false))]
    pub fn open(
        py: Python<'_>,
        path: &str,
        create: bool,
        cache_size: Option<usize>,
        read_only: bool,
    ) -> PyResult<Self> {
        if read_only {
            return Self::open_read_only(py, path, cache_size);
        }
        if create {
            return Self::create(py, path, cache_size);
        }
        let p = PathBuf::from(path);
        let p_clone = p.clone();
        let db = py
            .detach(move || {
                let mut builder = RedbDatabase::builder();
                if let Some(sz) = cache_size {
                    builder.set_cache_size(sz);
                }
                builder.open(p_clone)
            })
            .map_err(db_err)?;
        Ok(Self {
            inner: Arc::new(DbInner {
                path: p,
                read_only: false,
                handle: RwLock::new(Some(db)),
            }),
        })
    }

    /// Opens an existing database file in read-only mode.
    #[staticmethod]
    #[pyo3(signature = (path, *, cache_size=None))]
    pub fn open_read_only(
        py: Python<'_>,
        path: &str,
        cache_size: Option<usize>,
    ) -> PyResult<Self> {
        let p = PathBuf::from(path);
        let p_clone = p.clone();
        let db = py
            .detach(move || {
                let mut builder = RedbDatabase::builder();
                if let Some(sz) = cache_size {
                    builder.set_cache_size(sz);
                }
                builder.open(p_clone)
            })
            .map_err(db_err)?;
        Ok(Self {
            inner: Arc::new(DbInner {
                path: p,
                read_only: true,
                handle: RwLock::new(Some(db)),
            }),
        })
    }

    #[getter]
    pub fn path(&self) -> String {
        self.inner.path.to_string_lossy().into_owned()
    }

    #[getter]
    pub fn is_open(&self) -> bool {
        self.inner.is_open()
    }

    #[getter]
    pub fn is_read_only(&self) -> bool {
        self.inner.is_read_only()
    }

    /// Closes the database handle and releases the file lock.
    pub fn close(&self) -> PyResult<()> {
        let mut guard = self.inner.handle.write().map_err(db_err)?;
        guard.take();
        Ok(())
    }

    /// Compacts the database file to reclaim unused space. Returns True if compacted.
    pub fn compact(&self, py: Python<'_>) -> PyResult<bool> {
        let inner = Arc::clone(&self.inner);
        py.detach(move || {
            if inner.read_only {
                return Err(DatabaseError::new_err(
                    "Cannot compact a read-only database",
                ));
            }
            let mut guard = inner.handle.write().map_err(db_err)?;
            match guard.as_mut() {
                Some(db) => db.compact().map_err(db_err),
                None => Err(DatabaseError::new_err("Database is closed")),
            }
        })
    }

    /// Verifies and repairs database integrity. Returns True if clean, False if repaired.
    pub fn check_integrity(&self, py: Python<'_>) -> PyResult<bool> {
        let inner = Arc::clone(&self.inner);
        py.detach(move || {
            if inner.read_only {
                return Err(DatabaseError::new_err(
                    "Cannot run check_integrity on a read-only database",
                ));
            }
            let mut guard = inner.handle.write().map_err(db_err)?;
            match guard.as_mut() {
                Some(db) => db.check_integrity().map_err(db_err),
                None => Err(DatabaseError::new_err("Database is closed")),
            }
        })
    }

    /// Returns a dict with file size, open/read-only state, and table lists.
    pub fn stats<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let size_bytes = std::fs::metadata(&self.inner.path)
            .map(|m| m.len())
            .unwrap_or(0);
        let tables = self.tables()?;
        let multimap_tables = self.multimap_tables()?;
        let d = PyDict::new(py);
        d.set_item("path", self.path())?;
        d.set_item("size_bytes", size_bytes)?;
        d.set_item("is_open", self.is_open())?;
        d.set_item("is_read_only", self.is_read_only())?;
        d.set_item("tables", tables)?;
        d.set_item("multimap_tables", multimap_tables)?;
        Ok(d)
    }

    /// Returns a high-level handle to a key-value table.
    #[pyo3(signature = (name, *, raw=false))]
    pub fn table(&self, name: &str, raw: bool) -> Table {
        Table {
            inner: Arc::clone(&self.inner),
            name: name.to_string(),
            raw,
        }
    }

    /// Returns a high-level handle to a multimap (1-to-many) table.
    #[pyo3(signature = (name, *, raw=false))]
    pub fn multimap(&self, name: &str, raw: bool) -> MultimapTable {
        MultimapTable {
            inner: Arc::clone(&self.inner),
            name: name.to_string(),
            raw,
        }
    }

    /// Lists all key-value table names in the database.
    pub fn tables(&self) -> PyResult<Vec<String>> {
        let tx = self.inner.begin_read()?;
        let mut names: Vec<String> = tx
            .list_tables()
            .map_err(db_err)?
            .map(|h| h.name().to_string())
            .collect();
        names.sort();
        Ok(names)
    }

    /// Lists all multimap table names in the database.
    pub fn multimap_tables(&self) -> PyResult<Vec<String>> {
        let tx = self.inner.begin_read()?;
        let mut names: Vec<String> = tx
            .list_multimap_tables()
            .map_err(db_err)?
            .map(|h| h.name().to_string())
            .collect();
        names.sort();
        Ok(names)
    }

    /// Deletes a key-value table. Returns True if it existed.
    pub fn delete_table(&self, name: &str) -> PyResult<bool> {
        let tx = self.inner.begin_write(None)?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(name);
        let existed = tx.delete_table(def).map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(existed)
    }

    /// Deletes a multimap table. Returns True if it existed.
    pub fn delete_multimap_table(&self, name: &str) -> PyResult<bool> {
        let tx = self.inner.begin_write(None)?;
        let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(name);
        let existed = tx.delete_multimap_table(def).map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(existed)
    }

    /// Begins an MVCC snapshot-isolated read transaction (supports `with db.read() as tx:`).
    pub fn read(&self) -> PyResult<ReadTransaction> {
        let tx = self.inner.begin_read()?;
        Ok(ReadTransaction {
            tx: Mutex::new(Some(tx)),
        })
    }

    /// Begins an ACID write transaction (supports `with db.write() as tx:`).
    #[pyo3(signature = (*, durability="immediate"))]
    pub fn write(&self, durability: &str) -> PyResult<WriteTransaction> {
        let dur = parse_durability(durability)?;
        let tx = self.inner.begin_write(Some(dur))?;
        Ok(WriteTransaction {
            tx: Mutex::new(Some(tx)),
        })
    }

    /// Creates a persistent savepoint and returns its integer ID.
    pub fn savepoint(&self) -> PyResult<u64> {
        let tx = self.inner.begin_write(None)?;
        let id = tx.persistent_savepoint().map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(id)
    }

    /// Restores the entire database to a previously created persistent savepoint.
    pub fn restore_savepoint(&self, savepoint_id: u64) -> PyResult<()> {
        let mut tx = self.inner.begin_write(None)?;
        let sp = tx.get_persistent_savepoint(savepoint_id).map_err(db_err)?;
        tx.restore_savepoint(&sp).map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    /// Deletes a persistent savepoint by ID. Returns True if it existed.
    pub fn delete_savepoint(&self, savepoint_id: u64) -> PyResult<bool> {
        let tx = self.inner.begin_write(None)?;
        let existed = tx
            .delete_persistent_savepoint(savepoint_id)
            .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(existed)
    }

    /// Lists all persistent savepoint IDs.
    pub fn list_savepoints(&self) -> PyResult<Vec<u64>> {
        let tx = self.inner.begin_write(None)?;
        let ids: Vec<u64> = tx
            .list_persistent_savepoints()
            .map_err(db_err)?
            .collect();
        tx.abort().map_err(db_err)?;
        Ok(ids)
    }

    pub fn __getitem__(&self, name: &str) -> Table {
        self.table(name, false)
    }

    pub fn __enter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    #[pyo3(signature = (_exc_type=None, _exc_val=None, _exc_tb=None))]
    pub fn __exit__(
        &self,
        _exc_type: Option<&Bound<'_, PyAny>>,
        _exc_val: Option<&Bound<'_, PyAny>>,
        _exc_tb: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<bool> {
        self.close()?;
        Ok(false)
    }

    pub fn __repr__(&self) -> String {
        let state = if !self.is_open() {
            "closed"
        } else if self.is_read_only() {
            "read-only"
        } else {
            "open"
        };
        format!("Database(path={:?}, state={:?})", self.path(), state)
    }
}

// ─── Table (High-Level Key-Value Handle) ─────────────────────────────────────

/// Ergonomic Rust-backed key-value table handle with B+Tree range queries.
#[pyclass(name = "Table")]
pub struct Table {
    inner: Arc<DbInner>,
    name: String,
    raw: bool,
}

#[pymethods]
impl Table {
    #[getter]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[getter]
    pub fn raw(&self) -> bool {
        self.raw
    }

    #[pyo3(signature = (key, default=None))]
    pub fn get(
        &self,
        py: Python<'_>,
        key: &Bound<'_, PyAny>,
        default: Option<Py<PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let k = encode_key(key, self.raw)?;
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => match table.get(k.as_slice()).map_err(db_err)? {
                Some(guard) => decode_value(py, guard.value(), self.raw),
                None => Ok(default.unwrap_or_else(|| py.None())),
            },
            Err(TableError::TableDoesNotExist(_)) => Ok(default.unwrap_or_else(|| py.None())),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn get_many<'py>(
        &self,
        py: Python<'py>,
        keys: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyDict>> {
        let mut encoded = Vec::new();
        for k_obj in keys.try_iter()? {
            let k_obj = k_obj?;
            let k_bytes = encode_key(&k_obj, self.raw)?;
            encoded.push((k_obj.unbind(), k_bytes));
        }
        let out = PyDict::new(py);
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => {
                for (k_py, k_bytes) in encoded {
                    if let Some(guard) = table.get(k_bytes.as_slice()).map_err(db_err)? {
                        let v_py = decode_value(py, guard.value(), self.raw)?;
                        out.set_item(k_py, v_py)?;
                    }
                }
                Ok(out)
            }
            Err(TableError::TableDoesNotExist(_)) => Ok(out),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn set(&self, key: &Bound<'_, PyAny>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        let k = encode_key(key, self.raw)?;
        let v = encode_value(value, self.raw)?;
        let tx = self.inner.begin_write(None)?;
        {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
            let mut table = tx.open_table(def).map_err(db_err)?;
            table.insert(k.as_slice(), v.as_slice()).map_err(db_err)?;
        }
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    /// Inserts many key-value pairs in a single ACID write transaction.
    pub fn set_many(&self, py: Python<'_>, items: &Bound<'_, PyAny>) -> PyResult<usize> {
        let pairs = collect_kv_pairs(items, self.raw)?;
        let count = pairs.len();
        let inner = Arc::clone(&self.inner);
        let name = self.name.clone();
        py.detach(move || {
            let tx = inner.begin_write(None)?;
            {
                let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&name);
                let mut table = tx.open_table(def).map_err(db_err)?;
                for (k, v) in &pairs {
                    table.insert(k.as_slice(), v.as_slice()).map_err(db_err)?;
                }
            }
            tx.commit().map_err(db_err)?;
            Ok::<usize, PyErr>(count)
        })
    }

    /// Alias for `set_many` (Python dict convention).
    pub fn update(&self, py: Python<'_>, items: &Bound<'_, PyAny>) -> PyResult<usize> {
        self.set_many(py, items)
    }

    /// Deletes a key and returns its previous value (or None if absent).
    pub fn delete(&self, py: Python<'_>, key: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        let k = encode_key(key, self.raw)?;
        let tx = self.inner.begin_write(None)?;
        let prev = {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
            let mut table = tx.open_table(def).map_err(db_err)?;
            table
                .remove(k.as_slice())
                .map_err(db_err)?
                .map(|g| g.value().to_vec())
        };
        tx.commit().map_err(db_err)?;
        match prev {
            Some(bytes) => decode_value(py, &bytes, self.raw),
            None => Ok(py.None()),
        }
    }

    #[pyo3(signature = (key, default=None))]
    pub fn pop(
        &self,
        py: Python<'_>,
        key: &Bound<'_, PyAny>,
        default: Option<Py<PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let k = encode_key(key, self.raw)?;
        let tx = self.inner.begin_write(None)?;
        let prev = {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
            let mut table = tx.open_table(def).map_err(db_err)?;
            table
                .remove(k.as_slice())
                .map_err(db_err)?
                .map(|g| g.value().to_vec())
        };
        tx.commit().map_err(db_err)?;
        match prev {
            Some(bytes) => decode_value(py, &bytes, self.raw),
            None => Ok(default.unwrap_or_else(|| py.None())),
        }
    }

    /// Deletes many keys in a single write transaction. Returns count of removed keys.
    pub fn delete_many(&self, py: Python<'_>, keys: &Bound<'_, PyAny>) -> PyResult<usize> {
        let mut encoded = Vec::new();
        for k in keys.try_iter()? {
            encoded.push(encode_key(&k?, self.raw)?);
        }
        let inner = Arc::clone(&self.inner);
        let name = self.name.clone();
        py.detach(move || {
            let tx = inner.begin_write(None)?;
            let mut removed = 0usize;
            {
                let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&name);
                let mut table = tx.open_table(def).map_err(db_err)?;
                for k in &encoded {
                    if table.remove(k.as_slice()).map_err(db_err)?.is_some() {
                        removed += 1;
                    }
                }
            }
            tx.commit().map_err(db_err)?;
            Ok::<usize, PyErr>(removed)
        })
    }

    /// Atomically increments an integer counter by `delta` and returns the new value.
    #[pyo3(signature = (key, delta=1))]
    pub fn incr(&self, key: &Bound<'_, PyAny>, delta: i64) -> PyResult<i64> {
        if self.raw {
            return Err(PyTypeError::new_err(
                "incr() is only supported on typed tables (raw=False)",
            ));
        }
        let k = encode_key(key, false)?;
        let tx = self.inner.begin_write(None)?;
        let new_val = {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
            let mut table = tx.open_table(def).map_err(db_err)?;
            let current: i64 = match table.get(k.as_slice()).map_err(db_err)? {
                Some(guard) => {
                    let b = guard.value();
                    if b.len() == 9 && b[0] == VAL_I64 {
                        i64::from_le_bytes(b[1..9].try_into().unwrap())
                    } else {
                        return Err(PyTypeError::new_err(
                            "Existing value is not a 64-bit integer",
                        ));
                    }
                }
                None => 0,
            };
            let next = current
                .checked_add(delta)
                .ok_or_else(|| PyValueError::new_err("Integer counter overflow"))?;
            let mut buf = [0u8; 9];
            buf[0] = VAL_I64;
            buf[1..9].copy_from_slice(&next.to_le_bytes());
            table.insert(k.as_slice(), buf.as_slice()).map_err(db_err)?;
            next
        };
        tx.commit().map_err(db_err)?;
        Ok(new_val)
    }

    pub fn contains(&self, key: &Bound<'_, PyAny>) -> PyResult<bool> {
        let k = encode_key(key, self.raw)?;
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => Ok(table.get(k.as_slice()).map_err(db_err)?.is_some()),
            Err(TableError::TableDoesNotExist(_)) => Ok(false),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn len(&self) -> PyResult<usize> {
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => Ok(table.len().map_err(db_err)? as usize),
            Err(TableError::TableDoesNotExist(_)) => Ok(0),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn is_empty(&self) -> PyResult<bool> {
        Ok(self.len()? == 0)
    }

    /// Removes all entries in this table. Returns the number of cleared entries.
    pub fn clear(&self) -> PyResult<usize> {
        let tx = self.inner.begin_write(None)?;
        let count = {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
            let n = {
                let table = tx.open_table(def).map_err(db_err)?;
                table.len().map_err(db_err)? as usize
            };
            let _ = tx.delete_table(def).map_err(db_err)?;
            n
        };
        tx.commit().map_err(db_err)?;
        Ok(count)
    }

    #[pyo3(signature = (*, prefix=None, limit=None))]
    pub fn keys(
        &self,
        py: Python<'_>,
        prefix: Option<&Bound<'_, PyAny>>,
        limit: Option<usize>,
    ) -> PyResult<Py<PyList>> {
        let (start, end) = build_prefix_bounds(prefix, self.raw)?;
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => collect_range_from_readable(
                py,
                &table,
                as_slice_bounds(&start, &end, false),
                false,
                limit,
                self.raw,
                ScanMode::Keys,
            ),
            Err(TableError::TableDoesNotExist(_)) => Ok(PyList::empty(py).unbind()),
            Err(e) => Err(db_err(e)),
        }
    }

    #[pyo3(signature = (*, prefix=None, limit=None))]
    pub fn values(
        &self,
        py: Python<'_>,
        prefix: Option<&Bound<'_, PyAny>>,
        limit: Option<usize>,
    ) -> PyResult<Py<PyList>> {
        let (start, end) = build_prefix_bounds(prefix, self.raw)?;
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => collect_range_from_readable(
                py,
                &table,
                as_slice_bounds(&start, &end, false),
                false,
                limit,
                self.raw,
                ScanMode::Values,
            ),
            Err(TableError::TableDoesNotExist(_)) => Ok(PyList::empty(py).unbind()),
            Err(e) => Err(db_err(e)),
        }
    }

    #[pyo3(signature = (*, prefix=None, limit=None))]
    pub fn items(
        &self,
        py: Python<'_>,
        prefix: Option<&Bound<'_, PyAny>>,
        limit: Option<usize>,
    ) -> PyResult<Py<PyList>> {
        let (start, end) = build_prefix_bounds(prefix, self.raw)?;
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => collect_range_from_readable(
                py,
                &table,
                as_slice_bounds(&start, &end, false),
                false,
                limit,
                self.raw,
                ScanMode::Items,
            ),
            Err(TableError::TableDoesNotExist(_)) => Ok(PyList::empty(py).unbind()),
            Err(e) => Err(db_err(e)),
        }
    }

    /// Performs a B+Tree range scan returning `(key, value)` pairs.
    #[pyo3(signature = (start=None, end=None, *, inclusive_end=false, reverse=false, limit=None))]
    pub fn range(
        &self,
        py: Python<'_>,
        start: Option<&Bound<'_, PyAny>>,
        end: Option<&Bound<'_, PyAny>>,
        inclusive_end: bool,
        reverse: bool,
        limit: Option<usize>,
    ) -> PyResult<Py<PyList>> {
        let start_b = start.map(|k| encode_key(k, self.raw)).transpose()?;
        let end_b = end.map(|k| encode_key(k, self.raw)).transpose()?;
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => collect_range_from_readable(
                py,
                &table,
                as_slice_bounds(&start_b, &end_b, inclusive_end),
                reverse,
                limit,
                self.raw,
                ScanMode::Items,
            ),
            Err(TableError::TableDoesNotExist(_)) => Ok(PyList::empty(py).unbind()),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn first(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => match table.first().map_err(db_err)? {
                Some((k, v)) => {
                    let k_py = decode_key(py, k.value(), self.raw)?;
                    let v_py = decode_value(py, v.value(), self.raw)?;
                    Ok(PyTuple::new(py, [k_py, v_py])?.into_any().unbind())
                }
                None => Ok(py.None()),
            },
            Err(TableError::TableDoesNotExist(_)) => Ok(py.None()),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn last(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => match table.last().map_err(db_err)? {
                Some((k, v)) => {
                    let k_py = decode_key(py, k.value(), self.raw)?;
                    let v_py = decode_value(py, v.value(), self.raw)?;
                    Ok(PyTuple::new(py, [k_py, v_py])?.into_any().unbind())
                }
                None => Ok(py.None()),
            },
            Err(TableError::TableDoesNotExist(_)) => Ok(py.None()),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn __getitem__(&self, py: Python<'_>, key: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        let k = encode_key(key, self.raw)?;
        let tx = self.inner.begin_read()?;
        let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
        match tx.open_table(def) {
            Ok(table) => match table.get(k.as_slice()).map_err(db_err)? {
                Some(guard) => decode_value(py, guard.value(), self.raw),
                None => Err(PyKeyError::new_err(key.repr()?.to_string())),
            },
            Err(TableError::TableDoesNotExist(_)) => Err(PyKeyError::new_err(key.repr()?.to_string())),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn __setitem__(&self, key: &Bound<'_, PyAny>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.set(key, value)
    }

    pub fn __delitem__(&self, key: &Bound<'_, PyAny>) -> PyResult<()> {
        let k = encode_key(key, self.raw)?;
        let tx = self.inner.begin_write(None)?;
        let existed = {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(&self.name);
            let mut table = tx.open_table(def).map_err(db_err)?;
            table.remove(k.as_slice()).map_err(db_err)?.is_some()
        };
        tx.commit().map_err(db_err)?;
        if !existed {
            return Err(PyKeyError::new_err(key.repr()?.to_string()));
        }
        Ok(())
    }

    pub fn __contains__(&self, key: &Bound<'_, PyAny>) -> PyResult<bool> {
        self.contains(key)
    }

    pub fn __len__(&self) -> PyResult<usize> {
        self.len()
    }

    pub fn __repr__(&self) -> String {
        format!("Table(name={:?}, raw={})", self.name, self.raw)
    }
}

// ─── MultimapTable (1-to-Many B+Tree Handle) ─────────────────────────────────

/// Rust-backed multimap table mapping each key to multiple unique sorted values.
#[pyclass(name = "MultimapTable")]
pub struct MultimapTable {
    inner: Arc<DbInner>,
    name: String,
    raw: bool,
}

#[pymethods]
impl MultimapTable {
    #[getter]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[getter]
    pub fn raw(&self) -> bool {
        self.raw
    }

    /// Inserts `(key, value)`. Returns True if newly added, False if already existed.
    pub fn insert(&self, key: &Bound<'_, PyAny>, value: &Bound<'_, PyAny>) -> PyResult<bool> {
        let k = encode_key(key, self.raw)?;
        let v = encode_value(value, self.raw)?;
        let tx = self.inner.begin_write(None)?;
        let already_present = {
            let def: MultimapTableDefinition<&[u8], &[u8]> =
                MultimapTableDefinition::new(&self.name);
            let mut mm = tx.open_multimap_table(def).map_err(db_err)?;
            mm.insert(k.as_slice(), v.as_slice()).map_err(db_err)?
        };
        tx.commit().map_err(db_err)?;
        Ok(!already_present)
    }

    /// Inserts many `(key, value)` pairs in a single write transaction. Returns newly added count.
    pub fn insert_many(&self, py: Python<'_>, pairs: &Bound<'_, PyAny>) -> PyResult<usize> {
        let encoded = collect_kv_pairs(pairs, self.raw)?;
        let inner = Arc::clone(&self.inner);
        let name = self.name.clone();
        py.detach(move || {
            let tx = inner.begin_write(None)?;
            let mut added = 0usize;
            {
                let def: MultimapTableDefinition<&[u8], &[u8]> =
                    MultimapTableDefinition::new(&name);
                let mut mm = tx.open_multimap_table(def).map_err(db_err)?;
                for (k, v) in &encoded {
                    if !mm.insert(k.as_slice(), v.as_slice()).map_err(db_err)? {
                        added += 1;
                    }
                }
            }
            tx.commit().map_err(db_err)?;
            Ok::<usize, PyErr>(added)
        })
    }

    /// Returns a list of all values stored under `key`.
    pub fn get(&self, py: Python<'_>, key: &Bound<'_, PyAny>) -> PyResult<Py<PyList>> {
        let k = encode_key(key, self.raw)?;
        let tx = self.inner.begin_read()?;
        let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(&self.name);
        let list = PyList::empty(py);
        match tx.open_multimap_table(def) {
            Ok(mm) => {
                for item in mm.get(k.as_slice()).map_err(db_err)? {
                    let guard = item.map_err(db_err)?;
                    list.append(decode_value(py, guard.value(), self.raw)?)?;
                }
                Ok(list.unbind())
            }
            Err(TableError::TableDoesNotExist(_)) => Ok(list.unbind()),
            Err(e) => Err(db_err(e)),
        }
    }

    /// Removes a specific `(key, value)` pair. Returns True if it existed.
    pub fn remove(&self, key: &Bound<'_, PyAny>, value: &Bound<'_, PyAny>) -> PyResult<bool> {
        let k = encode_key(key, self.raw)?;
        let v = encode_value(value, self.raw)?;
        let tx = self.inner.begin_write(None)?;
        let existed = {
            let def: MultimapTableDefinition<&[u8], &[u8]> =
                MultimapTableDefinition::new(&self.name);
            let mut mm = tx.open_multimap_table(def).map_err(db_err)?;
            mm.remove(k.as_slice(), v.as_slice()).map_err(db_err)?
        };
        tx.commit().map_err(db_err)?;
        Ok(existed)
    }

    /// Removes all values under `key` and returns them as a list.
    pub fn remove_all(&self, py: Python<'_>, key: &Bound<'_, PyAny>) -> PyResult<Py<PyList>> {
        let k = encode_key(key, self.raw)?;
        let tx = self.inner.begin_write(None)?;
        let mut removed_raw = Vec::new();
        {
            let def: MultimapTableDefinition<&[u8], &[u8]> =
                MultimapTableDefinition::new(&self.name);
            let mut mm = tx.open_multimap_table(def).map_err(db_err)?;
            for item in mm.remove_all(k.as_slice()).map_err(db_err)? {
                removed_raw.push(item.map_err(db_err)?.value().to_vec());
            }
        }
        tx.commit().map_err(db_err)?;
        let list = PyList::empty(py);
        for bytes in removed_raw {
            list.append(decode_value(py, &bytes, self.raw)?)?;
        }
        Ok(list.unbind())
    }

    pub fn contains(&self, key: &Bound<'_, PyAny>) -> PyResult<bool> {
        let k = encode_key(key, self.raw)?;
        let tx = self.inner.begin_read()?;
        let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(&self.name);
        match tx.open_multimap_table(def) {
            Ok(mm) => Ok(mm.get(k.as_slice()).map_err(db_err)?.next().is_some()),
            Err(TableError::TableDoesNotExist(_)) => Ok(false),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn len(&self) -> PyResult<usize> {
        let tx = self.inner.begin_read()?;
        let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(&self.name);
        match tx.open_multimap_table(def) {
            Ok(mm) => Ok(mm.len().map_err(db_err)? as usize),
            Err(TableError::TableDoesNotExist(_)) => Ok(0),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn is_empty(&self) -> PyResult<bool> {
        Ok(self.len()? == 0)
    }

    #[pyo3(signature = (*, limit=None))]
    pub fn keys(&self, py: Python<'_>, limit: Option<usize>) -> PyResult<Py<PyList>> {
        let tx = self.inner.begin_read()?;
        let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(&self.name);
        let list = PyList::empty(py);
        let max_items = limit.unwrap_or(usize::MAX);
        match tx.open_multimap_table(def) {
            Ok(mm) => {
                for (count, entry) in mm.iter().map_err(db_err)?.enumerate() {
                    if count >= max_items {
                        break;
                    }
                    let (k, _vals) = entry.map_err(db_err)?;
                    list.append(decode_key(py, k.value(), self.raw)?)?;
                }
                Ok(list.unbind())
            }
            Err(TableError::TableDoesNotExist(_)) => Ok(list.unbind()),
            Err(e) => Err(db_err(e)),
        }
    }

    #[pyo3(signature = (*, limit=None))]
    pub fn items(&self, py: Python<'_>, limit: Option<usize>) -> PyResult<Py<PyList>> {
        let tx = self.inner.begin_read()?;
        let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(&self.name);
        let list = PyList::empty(py);
        let max_items = limit.unwrap_or(usize::MAX);
        match tx.open_multimap_table(def) {
            Ok(mm) => {
                for (count, entry) in mm.iter().map_err(db_err)?.enumerate() {
                    if count >= max_items {
                        break;
                    }
                    let (k, vals) = entry.map_err(db_err)?;
                    let k_py = decode_key(py, k.value(), self.raw)?;
                    let v_list = PyList::empty(py);
                    for item in vals {
                        let g = item.map_err(db_err)?;
                        v_list.append(decode_value(py, g.value(), self.raw)?)?;
                    }
                    let pair = PyTuple::new(py, [k_py, v_list.into_any().unbind()])?;
                    list.append(pair)?;
                }
                Ok(list.unbind())
            }
            Err(TableError::TableDoesNotExist(_)) => Ok(list.unbind()),
            Err(e) => Err(db_err(e)),
        }
    }

    pub fn clear(&self) -> PyResult<usize> {
        let tx = self.inner.begin_write(None)?;
        let count = {
            let def: MultimapTableDefinition<&[u8], &[u8]> =
                MultimapTableDefinition::new(&self.name);
            let n = {
                let mm = tx.open_multimap_table(def).map_err(db_err)?;
                mm.len().map_err(db_err)? as usize
            };
            let _ = tx.delete_multimap_table(def).map_err(db_err)?;
            n
        };
        tx.commit().map_err(db_err)?;
        Ok(count)
    }

    pub fn __contains__(&self, key: &Bound<'_, PyAny>) -> PyResult<bool> {
        self.contains(key)
    }

    pub fn __len__(&self) -> PyResult<usize> {
        self.len()
    }

    pub fn __repr__(&self) -> String {
        format!("MultimapTable(name={:?}, raw={})", self.name, self.raw)
    }
}

// ─── ReadTransaction (MVCC Snapshot) ─────────────────────────────────────────

/// MVCC snapshot-isolated read transaction.
#[pyclass(name = "ReadTransaction")]
pub struct ReadTransaction {
    tx: Mutex<Option<RedbReadTransaction>>,
}

impl ReadTransaction {
    fn with_tx<R>(
        &self,
        f: impl FnOnce(&RedbReadTransaction) -> PyResult<R>,
    ) -> PyResult<R> {
        let guard = self.tx.lock().map_err(db_err)?;
        let tx = guard
            .as_ref()
            .ok_or_else(|| DatabaseError::new_err("ReadTransaction is already closed"))?;
        f(tx)
    }
}

#[pymethods]
impl ReadTransaction {
    #[pyo3(signature = (table, key, default=None, *, raw=false))]
    pub fn get(
        &self,
        py: Python<'_>,
        table: &str,
        key: &Bound<'_, PyAny>,
        default: Option<Py<PyAny>>,
        raw: bool,
    ) -> PyResult<Py<PyAny>> {
        let k = encode_key(key, raw)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            match tx.open_table(def) {
                Ok(t) => match t.get(k.as_slice()).map_err(db_err)? {
                    Some(g) => decode_value(py, g.value(), raw),
                    None => Ok(default.unwrap_or_else(|| py.None())),
                },
                Err(TableError::TableDoesNotExist(_)) => Ok(default.unwrap_or_else(|| py.None())),
                Err(e) => Err(db_err(e)),
            }
        })
    }

    #[pyo3(signature = (table, keys, *, raw=false))]
    pub fn get_many<'py>(
        &self,
        py: Python<'py>,
        table: &str,
        keys: &Bound<'py, PyAny>,
        raw: bool,
    ) -> PyResult<Bound<'py, PyDict>> {
        let mut encoded = Vec::new();
        for k in keys.try_iter()? {
            let k = k?;
            let kb = encode_key(&k, raw)?;
            encoded.push((k.unbind(), kb));
        }
        let out = PyDict::new(py);
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            match tx.open_table(def) {
                Ok(t) => {
                    for (k_py, k_b) in encoded {
                        if let Some(g) = t.get(k_b.as_slice()).map_err(db_err)? {
                            out.set_item(k_py, decode_value(py, g.value(), raw)?)?;
                        }
                    }
                    Ok(())
                }
                Err(TableError::TableDoesNotExist(_)) => Ok(()),
                Err(e) => Err(db_err(e)),
            }
        })?;
        Ok(out)
    }

    #[pyo3(signature = (table, key, *, raw=false))]
    pub fn contains(&self, table: &str, key: &Bound<'_, PyAny>, raw: bool) -> PyResult<bool> {
        let k = encode_key(key, raw)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            match tx.open_table(def) {
                Ok(t) => Ok(t.get(k.as_slice()).map_err(db_err)?.is_some()),
                Err(TableError::TableDoesNotExist(_)) => Ok(false),
                Err(e) => Err(db_err(e)),
            }
        })
    }

    pub fn len(&self, table: &str) -> PyResult<usize> {
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            match tx.open_table(def) {
                Ok(t) => Ok(t.len().map_err(db_err)? as usize),
                Err(TableError::TableDoesNotExist(_)) => Ok(0),
                Err(e) => Err(db_err(e)),
            }
        })
    }

    #[pyo3(signature = (table, *, prefix=None, limit=None, raw=false))]
    pub fn keys(
        &self,
        py: Python<'_>,
        table: &str,
        prefix: Option<&Bound<'_, PyAny>>,
        limit: Option<usize>,
        raw: bool,
    ) -> PyResult<Py<PyList>> {
        let (start, end) = build_prefix_bounds(prefix, raw)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            match tx.open_table(def) {
                Ok(t) => collect_range_from_readable(
                    py,
                    &t,
                    as_slice_bounds(&start, &end, false),
                    false,
                    limit,
                    raw,
                    ScanMode::Keys,
                ),
                Err(TableError::TableDoesNotExist(_)) => Ok(PyList::empty(py).unbind()),
                Err(e) => Err(db_err(e)),
            }
        })
    }

    #[pyo3(signature = (table, *, prefix=None, limit=None, raw=false))]
    pub fn values(
        &self,
        py: Python<'_>,
        table: &str,
        prefix: Option<&Bound<'_, PyAny>>,
        limit: Option<usize>,
        raw: bool,
    ) -> PyResult<Py<PyList>> {
        let (start, end) = build_prefix_bounds(prefix, raw)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            match tx.open_table(def) {
                Ok(t) => collect_range_from_readable(
                    py,
                    &t,
                    as_slice_bounds(&start, &end, false),
                    false,
                    limit,
                    raw,
                    ScanMode::Values,
                ),
                Err(TableError::TableDoesNotExist(_)) => Ok(PyList::empty(py).unbind()),
                Err(e) => Err(db_err(e)),
            }
        })
    }

    #[pyo3(signature = (table, *, prefix=None, limit=None, raw=false))]
    pub fn items(
        &self,
        py: Python<'_>,
        table: &str,
        prefix: Option<&Bound<'_, PyAny>>,
        limit: Option<usize>,
        raw: bool,
    ) -> PyResult<Py<PyList>> {
        let (start, end) = build_prefix_bounds(prefix, raw)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            match tx.open_table(def) {
                Ok(t) => collect_range_from_readable(
                    py,
                    &t,
                    as_slice_bounds(&start, &end, false),
                    false,
                    limit,
                    raw,
                    ScanMode::Items,
                ),
                Err(TableError::TableDoesNotExist(_)) => Ok(PyList::empty(py).unbind()),
                Err(e) => Err(db_err(e)),
            }
        })
    }

    #[pyo3(signature = (table, start=None, end=None, *, inclusive_end=false, reverse=false, limit=None, raw=false))]
    pub fn range(
        &self,
        py: Python<'_>,
        table: &str,
        start: Option<&Bound<'_, PyAny>>,
        end: Option<&Bound<'_, PyAny>>,
        inclusive_end: bool,
        reverse: bool,
        limit: Option<usize>,
        raw: bool,
    ) -> PyResult<Py<PyList>> {
        let start_b = start.map(|k| encode_key(k, raw)).transpose()?;
        let end_b = end.map(|k| encode_key(k, raw)).transpose()?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            match tx.open_table(def) {
                Ok(t) => collect_range_from_readable(
                    py,
                    &t,
                    as_slice_bounds(&start_b, &end_b, inclusive_end),
                    reverse,
                    limit,
                    raw,
                    ScanMode::Items,
                ),
                Err(TableError::TableDoesNotExist(_)) => Ok(PyList::empty(py).unbind()),
                Err(e) => Err(db_err(e)),
            }
        })
    }

    #[pyo3(signature = (table, *, raw=false))]
    pub fn first(&self, py: Python<'_>, table: &str, raw: bool) -> PyResult<Py<PyAny>> {
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            match tx.open_table(def) {
                Ok(t) => match t.first().map_err(db_err)? {
                    Some((k, v)) => {
                        let k_py = decode_key(py, k.value(), raw)?;
                        let v_py = decode_value(py, v.value(), raw)?;
                        Ok(PyTuple::new(py, [k_py, v_py])?.into_any().unbind())
                    }
                    None => Ok(py.None()),
                },
                Err(TableError::TableDoesNotExist(_)) => Ok(py.None()),
                Err(e) => Err(db_err(e)),
            }
        })
    }

    #[pyo3(signature = (table, *, raw=false))]
    pub fn last(&self, py: Python<'_>, table: &str, raw: bool) -> PyResult<Py<PyAny>> {
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            match tx.open_table(def) {
                Ok(t) => match t.last().map_err(db_err)? {
                    Some((k, v)) => {
                        let k_py = decode_key(py, k.value(), raw)?;
                        let v_py = decode_value(py, v.value(), raw)?;
                        Ok(PyTuple::new(py, [k_py, v_py])?.into_any().unbind())
                    }
                    None => Ok(py.None()),
                },
                Err(TableError::TableDoesNotExist(_)) => Ok(py.None()),
                Err(e) => Err(db_err(e)),
            }
        })
    }

    #[pyo3(signature = (table, key, *, raw=false))]
    pub fn mm_get(
        &self,
        py: Python<'_>,
        table: &str,
        key: &Bound<'_, PyAny>,
        raw: bool,
    ) -> PyResult<Py<PyList>> {
        let k = encode_key(key, raw)?;
        let list = PyList::empty(py);
        self.with_tx(|tx| {
            let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(table);
            match tx.open_multimap_table(def) {
                Ok(mm) => {
                    for item in mm.get(k.as_slice()).map_err(db_err)? {
                        let g = item.map_err(db_err)?;
                        list.append(decode_value(py, g.value(), raw)?)?;
                    }
                    Ok(())
                }
                Err(TableError::TableDoesNotExist(_)) => Ok(()),
                Err(e) => Err(db_err(e)),
            }
        })?;
        Ok(list.unbind())
    }

    pub fn tables(&self) -> PyResult<Vec<String>> {
        self.with_tx(|tx| {
            let mut names: Vec<String> = tx
                .list_tables()
                .map_err(db_err)?
                .map(|h| h.name().to_string())
                .collect();
            names.sort();
            Ok(names)
        })
    }

    pub fn multimap_tables(&self) -> PyResult<Vec<String>> {
        self.with_tx(|tx| {
            let mut names: Vec<String> = tx
                .list_multimap_tables()
                .map_err(db_err)?
                .map(|h| h.name().to_string())
                .collect();
            names.sort();
            Ok(names)
        })
    }

    pub fn close(&self) -> PyResult<()> {
        let mut guard = self.tx.lock().map_err(db_err)?;
        if let Some(tx) = guard.take() {
            tx.close().map_err(db_err)?;
        }
        Ok(())
    }

    pub fn __enter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    #[pyo3(signature = (_exc_type=None, _exc_val=None, _exc_tb=None))]
    pub fn __exit__(
        &self,
        _exc_type: Option<&Bound<'_, PyAny>>,
        _exc_val: Option<&Bound<'_, PyAny>>,
        _exc_tb: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<bool> {
        self.close()?;
        Ok(false)
    }

    pub fn __repr__(&self) -> String {
        let open = self.tx.lock().map(|g| g.is_some()).unwrap_or(false);
        format!("ReadTransaction(open={open})")
    }
}

// ─── WriteTransaction (ACID Atomic) ──────────────────────────────────────────

/// ACID atomic write transaction. Auto-commits on normal `with` exit, auto-aborts on error.
#[pyclass(name = "WriteTransaction")]
pub struct WriteTransaction {
    tx: Mutex<Option<RedbWriteTransaction>>,
}

impl WriteTransaction {
    fn with_tx<R>(
        &self,
        f: impl FnOnce(&RedbWriteTransaction) -> PyResult<R>,
    ) -> PyResult<R> {
        let guard = self.tx.lock().map_err(db_err)?;
        let tx = guard
            .as_ref()
            .ok_or_else(|| DatabaseError::new_err("WriteTransaction is already finalized"))?;
        f(tx)
    }
}

#[pymethods]
impl WriteTransaction {
    #[pyo3(signature = (table, key, default=None, *, raw=false))]
    pub fn get(
        &self,
        py: Python<'_>,
        table: &str,
        key: &Bound<'_, PyAny>,
        default: Option<Py<PyAny>>,
        raw: bool,
    ) -> PyResult<Py<PyAny>> {
        let k = encode_key(key, raw)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            let t = tx.open_table(def).map_err(db_err)?;
            match t.get(k.as_slice()).map_err(db_err)? {
                Some(g) => decode_value(py, g.value(), raw),
                None => Ok(default.unwrap_or_else(|| py.None())),
            }
        })
    }

    #[pyo3(signature = (table, key, value, *, raw=false))]
    pub fn set(
        &self,
        table: &str,
        key: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
        raw: bool,
    ) -> PyResult<()> {
        let k = encode_key(key, raw)?;
        let v = encode_value(value, raw)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            let mut t = tx.open_table(def).map_err(db_err)?;
            t.insert(k.as_slice(), v.as_slice()).map_err(db_err)?;
            Ok(())
        })
    }

    #[pyo3(signature = (table, items, *, raw=false))]
    pub fn set_many(
        &self,
        table: &str,
        items: &Bound<'_, PyAny>,
        raw: bool,
    ) -> PyResult<usize> {
        let pairs = collect_kv_pairs(items, raw)?;
        let count = pairs.len();
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            let mut t = tx.open_table(def).map_err(db_err)?;
            for (k, v) in &pairs {
                t.insert(k.as_slice(), v.as_slice()).map_err(db_err)?;
            }
            Ok(count)
        })
    }

    #[pyo3(signature = (table, key, *, raw=false))]
    pub fn delete(
        &self,
        py: Python<'_>,
        table: &str,
        key: &Bound<'_, PyAny>,
        raw: bool,
    ) -> PyResult<Py<PyAny>> {
        let k = encode_key(key, raw)?;
        let prev = self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            let mut t = tx.open_table(def).map_err(db_err)?;
            Ok(t.remove(k.as_slice())
                .map_err(db_err)?
                .map(|g| g.value().to_vec()))
        })?;
        match prev {
            Some(bytes) => decode_value(py, &bytes, raw),
            None => Ok(py.None()),
        }
    }

    #[pyo3(signature = (table, key, *, raw=false))]
    pub fn contains(&self, table: &str, key: &Bound<'_, PyAny>, raw: bool) -> PyResult<bool> {
        let k = encode_key(key, raw)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            let t = tx.open_table(def).map_err(db_err)?;
            Ok(t.get(k.as_slice()).map_err(db_err)?.is_some())
        })
    }

    pub fn len(&self, table: &str) -> PyResult<usize> {
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            let t = tx.open_table(def).map_err(db_err)?;
            Ok(t.len().map_err(db_err)? as usize)
        })
    }

    #[pyo3(signature = (table, key, delta=1))]
    pub fn incr(&self, table: &str, key: &Bound<'_, PyAny>, delta: i64) -> PyResult<i64> {
        let k = encode_key(key, false)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            let mut t = tx.open_table(def).map_err(db_err)?;
            let current: i64 = match t.get(k.as_slice()).map_err(db_err)? {
                Some(g) => {
                    let b = g.value();
                    if b.len() == 9 && b[0] == VAL_I64 {
                        i64::from_le_bytes(b[1..9].try_into().unwrap())
                    } else {
                        return Err(PyTypeError::new_err(
                            "Existing value is not a 64-bit integer",
                        ));
                    }
                }
                None => 0,
            };
            let next = current
                .checked_add(delta)
                .ok_or_else(|| PyValueError::new_err("Integer counter overflow"))?;
            let mut buf = [0u8; 9];
            buf[0] = VAL_I64;
            buf[1..9].copy_from_slice(&next.to_le_bytes());
            t.insert(k.as_slice(), buf.as_slice()).map_err(db_err)?;
            Ok(next)
        })
    }

    #[pyo3(signature = (table, *, prefix=None, limit=None, raw=false))]
    pub fn keys(
        &self,
        py: Python<'_>,
        table: &str,
        prefix: Option<&Bound<'_, PyAny>>,
        limit: Option<usize>,
        raw: bool,
    ) -> PyResult<Py<PyList>> {
        let (start, end) = build_prefix_bounds(prefix, raw)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            let t = tx.open_table(def).map_err(db_err)?;
            collect_range_from_readable(
                py,
                &t,
                as_slice_bounds(&start, &end, false),
                false,
                limit,
                raw,
                ScanMode::Keys,
            )
        })
    }

    #[pyo3(signature = (table, *, prefix=None, limit=None, raw=false))]
    pub fn items(
        &self,
        py: Python<'_>,
        table: &str,
        prefix: Option<&Bound<'_, PyAny>>,
        limit: Option<usize>,
        raw: bool,
    ) -> PyResult<Py<PyList>> {
        let (start, end) = build_prefix_bounds(prefix, raw)?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            let t = tx.open_table(def).map_err(db_err)?;
            collect_range_from_readable(
                py,
                &t,
                as_slice_bounds(&start, &end, false),
                false,
                limit,
                raw,
                ScanMode::Items,
            )
        })
    }

    #[pyo3(signature = (table, start=None, end=None, *, inclusive_end=false, reverse=false, limit=None, raw=false))]
    pub fn range(
        &self,
        py: Python<'_>,
        table: &str,
        start: Option<&Bound<'_, PyAny>>,
        end: Option<&Bound<'_, PyAny>>,
        inclusive_end: bool,
        reverse: bool,
        limit: Option<usize>,
        raw: bool,
    ) -> PyResult<Py<PyList>> {
        let start_b = start.map(|k| encode_key(k, raw)).transpose()?;
        let end_b = end.map(|k| encode_key(k, raw)).transpose()?;
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            let t = tx.open_table(def).map_err(db_err)?;
            collect_range_from_readable(
                py,
                &t,
                as_slice_bounds(&start_b, &end_b, inclusive_end),
                reverse,
                limit,
                raw,
                ScanMode::Items,
            )
        })
    }

    #[pyo3(signature = (table, key, value, *, raw=false))]
    pub fn mm_insert(
        &self,
        table: &str,
        key: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
        raw: bool,
    ) -> PyResult<bool> {
        let k = encode_key(key, raw)?;
        let v = encode_value(value, raw)?;
        self.with_tx(|tx| {
            let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(table);
            let mut mm = tx.open_multimap_table(def).map_err(db_err)?;
            Ok(!mm.insert(k.as_slice(), v.as_slice()).map_err(db_err)?)
        })
    }

    #[pyo3(signature = (table, key, *, raw=false))]
    pub fn mm_get(
        &self,
        py: Python<'_>,
        table: &str,
        key: &Bound<'_, PyAny>,
        raw: bool,
    ) -> PyResult<Py<PyList>> {
        let k = encode_key(key, raw)?;
        let list = PyList::empty(py);
        self.with_tx(|tx| {
            let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(table);
            let mm = tx.open_multimap_table(def).map_err(db_err)?;
            for item in mm.get(k.as_slice()).map_err(db_err)? {
                let g = item.map_err(db_err)?;
                list.append(decode_value(py, g.value(), raw)?)?;
            }
            Ok(())
        })?;
        Ok(list.unbind())
    }

    #[pyo3(signature = (table, key, value, *, raw=false))]
    pub fn mm_remove(
        &self,
        table: &str,
        key: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
        raw: bool,
    ) -> PyResult<bool> {
        let k = encode_key(key, raw)?;
        let v = encode_value(value, raw)?;
        self.with_tx(|tx| {
            let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(table);
            let mut mm = tx.open_multimap_table(def).map_err(db_err)?;
            mm.remove(k.as_slice(), v.as_slice()).map_err(db_err)
        })
    }

    #[pyo3(signature = (table, key, *, raw=false))]
    pub fn mm_remove_all(
        &self,
        py: Python<'_>,
        table: &str,
        key: &Bound<'_, PyAny>,
        raw: bool,
    ) -> PyResult<Py<PyList>> {
        let k = encode_key(key, raw)?;
        let mut removed = Vec::new();
        self.with_tx(|tx| {
            let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(table);
            let mut mm = tx.open_multimap_table(def).map_err(db_err)?;
            for item in mm.remove_all(k.as_slice()).map_err(db_err)? {
                removed.push(item.map_err(db_err)?.value().to_vec());
            }
            Ok(())
        })?;
        let list = PyList::empty(py);
        for bytes in removed {
            list.append(decode_value(py, &bytes, raw)?)?;
        }
        Ok(list.unbind())
    }

    pub fn delete_table(&self, table: &str) -> PyResult<bool> {
        self.with_tx(|tx| {
            let def: TableDefinition<&[u8], &[u8]> = TableDefinition::new(table);
            tx.delete_table(def).map_err(db_err)
        })
    }

    pub fn delete_multimap_table(&self, table: &str) -> PyResult<bool> {
        self.with_tx(|tx| {
            let def: MultimapTableDefinition<&[u8], &[u8]> = MultimapTableDefinition::new(table);
            tx.delete_multimap_table(def).map_err(db_err)
        })
    }

    pub fn tables(&self) -> PyResult<Vec<String>> {
        self.with_tx(|tx| {
            let mut names: Vec<String> = tx
                .list_tables()
                .map_err(db_err)?
                .map(|h| h.name().to_string())
                .collect();
            names.sort();
            Ok(names)
        })
    }

    pub fn multimap_tables(&self) -> PyResult<Vec<String>> {
        self.with_tx(|tx| {
            let mut names: Vec<String> = tx
                .list_multimap_tables()
                .map_err(db_err)?
                .map(|h| h.name().to_string())
                .collect();
            names.sort();
            Ok(names)
        })
    }

    /// Sets durability level (`'immediate'`, `'eventual'`, or `'none'`).
    pub fn set_durability(&self, durability: &str) -> PyResult<()> {
        let d = parse_durability(durability)?;
        let mut guard = self.tx.lock().map_err(db_err)?;
        let tx = guard
            .as_mut()
            .ok_or_else(|| DatabaseError::new_err("WriteTransaction is already finalized"))?;
        tx.set_durability(d);
        Ok(())
    }

    /// Commits all changes atomically to disk.
    pub fn commit(&self, py: Python<'_>) -> PyResult<()> {
        let tx = {
            let mut guard = self.tx.lock().map_err(db_err)?;
            guard
                .take()
                .ok_or_else(|| DatabaseError::new_err("WriteTransaction is already finalized"))?
        };
        py.detach(move || tx.commit().map_err(db_err))
    }

    /// Aborts and rolls back all uncommitted changes.
    pub fn abort(&self) -> PyResult<()> {
        let tx = {
            let mut guard = self.tx.lock().map_err(db_err)?;
            guard.take()
        };
        if let Some(tx) = tx {
            tx.abort().map_err(db_err)?;
        }
        Ok(())
    }

    pub fn __enter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    #[pyo3(signature = (exc_type=None, _exc_val=None, _exc_tb=None))]
    pub fn __exit__(
        &self,
        py: Python<'_>,
        exc_type: Option<&Bound<'_, PyAny>>,
        _exc_val: Option<&Bound<'_, PyAny>>,
        _exc_tb: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<bool> {
        let maybe_tx = {
            let mut guard = self.tx.lock().map_err(db_err)?;
            guard.take()
        };
        if let Some(tx) = maybe_tx {
            if exc_type.is_some() {
                tx.abort().map_err(db_err)?;
            } else {
                py.detach(move || tx.commit().map_err(db_err))?;
            }
        }
        Ok(false)
    }

    pub fn __repr__(&self) -> String {
        let open = self.tx.lock().map(|g| g.is_some()).unwrap_or(false);
        format!("WriteTransaction(open={open})")
    }
}

// ─── Module-Level Convenience Functions ──────────────────────────────────────

#[pyfunction]
#[pyo3(signature = (path, *, create=true, cache_size=None, read_only=false))]
fn open(
    py: Python<'_>,
    path: &str,
    create: bool,
    cache_size: Option<usize>,
    read_only: bool,
) -> PyResult<Database> {
    Database::open(py, path, create, cache_size, read_only)
}

#[pyfunction]
#[pyo3(signature = (path, *, cache_size=None))]
fn create(py: Python<'_>, path: &str, cache_size: Option<usize>) -> PyResult<Database> {
    Database::create(py, path, cache_size)
}

#[pyfunction]
#[pyo3(signature = (path, *, cache_size=None))]
fn open_read_only(py: Python<'_>, path: &str, cache_size: Option<usize>) -> PyResult<Database> {
    Database::open_read_only(py, path, cache_size)
}

pub fn register_db_submodule(py: Python<'_>, parent: &Bound<'_, PyModule>) -> PyResult<()> {
    let sub = PyModule::new(py, "db")?;
    sub.add("DatabaseError", py.get_type::<DatabaseError>())?;
    sub.add_class::<Database>()?;
    sub.add_class::<Table>()?;
    sub.add_class::<MultimapTable>()?;
    sub.add_class::<ReadTransaction>()?;
    sub.add_class::<WriteTransaction>()?;
    sub.add_function(wrap_pyfunction!(open, &sub)?)?;
    sub.add_function(wrap_pyfunction!(create, &sub)?)?;
    sub.add_function(wrap_pyfunction!(open_read_only, &sub)?)?;
    parent.add_submodule(&sub)?;
    Ok(())
}
