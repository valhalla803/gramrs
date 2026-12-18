//! Pure-Rust async HTTP client (`reqwest` + `rustls-tls`) exposed as `gramrs.http`.
//!
//! Features connection pooling (Keep-Alive), HTTP/2, transparent gzip/brotli/deflate
//! decompression, cookies, HTTP/HTTPS/SOCKS5 proxies, streaming file downloads to disk,
//! multipart uploads, and a zero-dependency RFC 8259 Rust JSON codec — with zero OpenSSL
//! dependencies and zero `unsafe` code.

use std::collections::HashMap;
use std::io::{BufWriter, Write};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use pyo3::exceptions::{PyRuntimeError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, CONTENT_TYPE};
use reqwest::multipart::{Form as MultipartForm, Part as MultipartPart};
use reqwest::{Client as ReqwestClient, Method, Proxy, redirect::Policy as RedirectPolicy};

pyo3::create_exception!(gramrs.http, HttpError, PyRuntimeError);

fn http_err(err: impl std::fmt::Display) -> PyErr {
    HttpError::new_err(err.to_string())
}

// ─── Global Shared Pooled Client ─────────────────────────────────────────────

static GLOBAL_CLIENT: OnceLock<ReqwestClient> = OnceLock::new();

fn global_client() -> PyResult<ReqwestClient> {
    if let Some(c) = GLOBAL_CLIENT.get() {
        return Ok(c.clone());
    }
    let client = ReqwestClient::builder()
        .tcp_nodelay(true)
        .pool_max_idle_per_host(32)
        .user_agent(concat!("GramRs/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(http_err)?;
    Ok(GLOBAL_CLIENT.get_or_init(|| client).clone())
}

// ─── Zero-Dependency RFC 8259 Rust JSON Codec ────────────────────────────────

fn json_escape_str(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn py_to_json_into(obj: &Bound<'_, PyAny>, out: &mut String) -> PyResult<()> {
    if obj.is_none() {
        out.push_str("null");
        return Ok(());
    }
    if obj.is_instance_of::<PyBool>() {
        let b: bool = obj.extract()?;
        out.push_str(if b { "true" } else { "false" });
        return Ok(());
    }
    if let Ok(i) = obj.cast::<PyInt>() {
        let s = i.str()?;
        out.push_str(s.to_str()?);
        return Ok(());
    }
    if let Ok(f) = obj.cast::<PyFloat>() {
        let v: f64 = f.extract()?;
        if !v.is_finite() {
            return Err(PyValueError::new_err(
                "Out of range float values (NaN/Infinity) are not JSON compliant",
            ));
        }
        use std::fmt::Write as _;
        let _ = write!(out, "{v}");
        return Ok(());
    }
    if let Ok(s) = obj.cast::<PyString>() {
        json_escape_str(s.to_str()?, out);
        return Ok(());
    }
    if let Ok(list) = obj.cast::<PyList>() {
        out.push('[');
        for (idx, item) in list.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            py_to_json_into(&item, out)?;
        }
        out.push(']');
        return Ok(());
    }
    if let Ok(tup) = obj.cast::<PyTuple>() {
        out.push('[');
        for (idx, item) in tup.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            py_to_json_into(&item, out)?;
        }
        out.push(']');
        return Ok(());
    }
    if let Ok(dict) = obj.cast::<PyDict>() {
        out.push('{');
        for (idx, (k, v)) in dict.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let ks = k.cast::<PyString>().map_err(|_| {
                PyTypeError::new_err("JSON object keys must be `str`")
            })?;
            json_escape_str(ks.to_str()?, out);
            out.push(':');
            py_to_json_into(&v, out)?;
        }
        out.push('}');
        return Ok(());
    }

    Err(PyTypeError::new_err(format!(
        "Object of type `{}` is not JSON serializable",
        obj.get_type().name()?
    )))
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self {
            bytes: input,
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next_byte(&mut self) -> PyResult<u8> {
        if self.pos >= self.bytes.len() {
            return Err(PyValueError::new_err("Unexpected end of JSON input"));
        }
        let b = self.bytes[self.pos];
        self.pos += 1;
        Ok(b)
    }

    fn parse_hex4(&mut self) -> PyResult<u16> {
        if self.pos + 4 > self.bytes.len() {
            return Err(PyValueError::new_err("Incomplete \\uXXXX escape in JSON"));
        }
        let s = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
            .map_err(|_| PyValueError::new_err("Invalid \\uXXXX escape in JSON"))?;
        self.pos += 4;
        u16::from_str_radix(s, 16)
            .map_err(|_| PyValueError::new_err("Invalid hex digit in \\uXXXX escape"))
    }

    fn parse_string(&mut self) -> PyResult<String> {
        if self.next_byte()? != b'"' {
            return Err(PyValueError::new_err("Expected '\"' in JSON"));
        }
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let start = self.pos;
            while self.pos < self.bytes.len()
                && self.bytes[self.pos] != b'"'
                && self.bytes[self.pos] != b'\\'
            {
                self.pos += 1;
            }
            if self.pos > start {
                let chunk = std::str::from_utf8(&self.bytes[start..self.pos])
                    .map_err(|e| PyValueError::new_err(format!("Invalid UTF-8 in JSON: {e}")))?;
                out.push_str(chunk);
            }
            let b = self.next_byte()?;
            if b == b'"' {
                return Ok(out);
            }
            let esc = self.next_byte()?;
            match esc {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'b' => out.push('\x08'),
                b'f' => out.push('\x0c'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'u' => {
                    let code = self.parse_hex4()?;
                    if (0xD800..=0xDBFF).contains(&code) {
                        if self.pos + 2 <= self.bytes.len()
                            && self.bytes[self.pos] == b'\\'
                            && self.bytes[self.pos + 1] == b'u'
                        {
                            self.pos += 2;
                            let low = self.parse_hex4()?;
                            if (0xDC00..=0xDFFF).contains(&low) {
                                let cp = 0x10000
                                    + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                                if let Some(ch) = char::from_u32(cp) {
                                    out.push(ch);
                                    continue;
                                }
                            }
                        }
                        out.push(char::REPLACEMENT_CHARACTER);
                    } else if let Some(ch) = char::from_u32(code as u32) {
                        out.push(ch);
                    } else {
                        out.push(char::REPLACEMENT_CHARACTER);
                    }
                }
                _ => {
                    return Err(PyValueError::new_err(format!(
                        "Invalid JSON escape sequence `\\{}`",
                        esc as char
                    )));
                }
            }
        }
        Err(PyValueError::new_err("Unterminated JSON string"))
    }

    fn parse_number(&mut self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let start = self.pos;
        let mut is_float = false;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.peek() == Some(b'.') {
            is_float = true;
            self.pos += 1;
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| PyValueError::new_err("Invalid JSON number"))?;
        if is_float {
            let v: f64 = s
                .parse()
                .map_err(|_| PyValueError::new_err(format!("Invalid JSON float `{s}`")))?;
            Ok(v.into_pyobject(py)?.into_any().unbind())
        } else if let Ok(v) = s.parse::<i64>() {
            Ok(v.into_pyobject(py)?.into_any().unbind())
        } else if let Ok(v) = s.parse::<i128>() {
            Ok(v.into_pyobject(py)?.into_any().unbind())
        } else {
            let v: f64 = s
                .parse()
                .map_err(|_| PyValueError::new_err(format!("Invalid JSON integer `{s}`")))?;
            Ok(v.into_pyobject(py)?.into_any().unbind())
        }
    }

    fn parse_value(&mut self, py: Python<'_>, depth: usize) -> PyResult<Py<PyAny>> {
        if depth > 128 {
            return Err(PyValueError::new_err("JSON nesting depth exceeded"));
        }
        self.skip_ws();
        match self.peek() {
            Some(b'n') => {
                if self.bytes.get(self.pos..self.pos + 4) == Some(b"null") {
                    self.pos += 4;
                    Ok(py.None())
                } else {
                    Err(PyValueError::new_err("Invalid JSON token (expected null)"))
                }
            }
            Some(b't') => {
                if self.bytes.get(self.pos..self.pos + 4) == Some(b"true") {
                    self.pos += 4;
                    Ok(true.into_pyobject(py)?.to_owned().into_any().unbind())
                } else {
                    Err(PyValueError::new_err("Invalid JSON token (expected true)"))
                }
            }
            Some(b'f') => {
                if self.bytes.get(self.pos..self.pos + 5) == Some(b"false") {
                    self.pos += 5;
                    Ok(false.into_pyobject(py)?.to_owned().into_any().unbind())
                } else {
                    Err(PyValueError::new_err("Invalid JSON token (expected false)"))
                }
            }
            Some(b'"') => {
                let s = self.parse_string()?;
                Ok(PyString::new(py, &s).into_any().unbind())
            }
            Some(b'[') => {
                self.pos += 1;
                self.skip_ws();
                let list = PyList::empty(py);
                if self.peek() == Some(b']') {
                    self.pos += 1;
                    return Ok(list.into_any().unbind());
                }
                loop {
                    let val = self.parse_value(py, depth + 1)?;
                    list.append(val)?;
                    self.skip_ws();
                    match self.next_byte()? {
                        b',' => continue,
                        b']' => break,
                        _ => return Err(PyValueError::new_err("Expected ',' or ']' in JSON array")),
                    }
                }
                Ok(list.into_any().unbind())
            }
            Some(b'{') => {
                self.pos += 1;
                self.skip_ws();
                let dict = PyDict::new(py);
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                    return Ok(dict.into_any().unbind());
                }
                loop {
                    self.skip_ws();
                    let key = self.parse_string()?;
                    self.skip_ws();
                    if self.next_byte()? != b':' {
                        return Err(PyValueError::new_err("Expected ':' after JSON object key"));
                    }
                    let val = self.parse_value(py, depth + 1)?;
                    dict.set_item(key, val)?;
                    self.skip_ws();
                    match self.next_byte()? {
                        b',' => continue,
                        b'}' => break,
                        _ => {
                            return Err(PyValueError::new_err("Expected ',' or '}' in JSON object"));
                        }
                    }
                }
                Ok(dict.into_any().unbind())
            }
            Some(b'-' | b'0'..=b'9') => self.parse_number(py),
            _ => Err(PyValueError::new_err("Invalid JSON value")),
        }
    }
}

fn parse_json_bytes(py: Python<'_>, data: &[u8]) -> PyResult<Py<PyAny>> {
    let mut parser = JsonParser::new(data);
    let value = parser.parse_value(py, 0)?;
    parser.skip_ws();
    if parser.pos != data.len() {
        return Err(PyValueError::new_err("Trailing characters after JSON value"));
    }
    Ok(value)
}

// ─── Request Parameter Extraction Helpers ────────────────────────────────────

fn extract_str_pairs(obj: Option<&Bound<'_, PyAny>>) -> PyResult<Vec<(String, String)>> {
    let Some(obj) = obj else {
        return Ok(Vec::new());
    };
    if obj.is_none() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    if let Ok(dict) = obj.cast::<PyDict>() {
        out.reserve(dict.len());
        for (k, v) in dict.iter() {
            out.push((k.str()?.to_string(), v.str()?.to_string()));
        }
        return Ok(out);
    }
    for item in obj.try_iter()? {
        let item = item?;
        let (k, v): (Bound<'_, PyAny>, Bound<'_, PyAny>) = item.extract().map_err(|_| {
            PyTypeError::new_err("Expected a dict or iterable of (key, value) pairs")
        })?;
        out.push((k.str()?.to_string(), v.str()?.to_string()));
    }
    Ok(out)
}

fn build_header_map(pairs: &[(String, String)]) -> PyResult<HeaderMap> {
    let mut map = HeaderMap::with_capacity(pairs.len());
    for (k, v) in pairs {
        let name = HeaderName::from_bytes(k.as_bytes())
            .map_err(|e| PyValueError::new_err(format!("Invalid header name `{k}`: {e}")))?;
        let value = HeaderValue::from_str(v)
            .map_err(|e| PyValueError::new_err(format!("Invalid header value for `{k}`: {e}")))?;
        map.append(name, value);
    }
    Ok(map)
}

enum ExtractedBody {
    None,
    Json(String),
    Form(Vec<(String, String)>),
    Raw(Vec<u8>),
    Multipart(Vec<(String, String, Vec<u8>)>), // (field, filename, bytes)
}

fn extract_files(obj: &Bound<'_, PyAny>) -> PyResult<Vec<(String, String, Vec<u8>)>> {
    let dict = obj.cast::<PyDict>().map_err(|_| {
        PyTypeError::new_err("`files` must be a dict mapping field_name -> bytes | path | (filename, bytes)")
    })?;
    let mut parts = Vec::with_capacity(dict.len());
    for (k, v) in dict.iter() {
        let field = k.str()?.to_string();
        if let Ok(b) = v.cast::<PyBytes>() {
            parts.push((field.clone(), field, b.as_bytes().to_vec()));
        } else if let Ok(path_str) = v.cast::<PyString>() {
            let p = path_str.to_str()?;
            let bytes = std::fs::read(p).map_err(http_err)?;
            let fname = std::path::Path::new(p)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| field.clone());
            parts.push((field, fname, bytes));
        } else if let Ok(tup) = v.cast::<PyTuple>() {
            if tup.len() != 2 {
                return Err(PyValueError::new_err(
                    "`files` tuple entry must be (filename, bytes)",
                ));
            }
            let fname = tup.get_item(0)?.str()?.to_string();
            let item1 = tup.get_item(1)?;
            let bytes = if let Ok(b) = item1.cast::<PyBytes>() {
                b.as_bytes().to_vec()
            } else if let Ok(s) = item1.cast::<PyString>() {
                s.to_str()?.as_bytes().to_vec()
            } else {
                return Err(PyTypeError::new_err(
                    "`files` tuple second element must be `bytes` or `str`",
                ));
            };
            parts.push((field, fname, bytes));
        } else {
            return Err(PyTypeError::new_err(
                "`files` value must be `bytes`, file path `str`, or `(filename, bytes)`",
            ));
        }
    }
    Ok(parts)
}

struct PreparedRequest {
    method: Method,
    url: String,
    params: Vec<(String, String)>,
    headers: HeaderMap,
    body: ExtractedBody,
    basic_auth: Option<(String, String)>,
    bearer: Option<String>,
    timeout: Option<Duration>,
}

#[allow(clippy::too_many_arguments)]
fn prepare_request(
    method: &str,
    url: String,
    params: Option<&Bound<'_, PyAny>>,
    headers: Option<&Bound<'_, PyAny>>,
    json: Option<&Bound<'_, PyAny>>,
    data: Option<&Bound<'_, PyAny>>,
    body: Option<&Bound<'_, PyAny>>,
    files: Option<&Bound<'_, PyAny>>,
    auth: Option<(String, String)>,
    bearer: Option<String>,
    timeout: Option<f64>,
) -> PyResult<PreparedRequest> {
    let m = Method::from_bytes(method.trim().to_ascii_uppercase().as_bytes())
        .map_err(|_| PyValueError::new_err(format!("Invalid HTTP method `{method}`")))?;
    let params_vec = extract_str_pairs(params)?;
    let headers_vec = extract_str_pairs(headers)?;
    let header_map = build_header_map(&headers_vec)?;

    let extracted_body = if let Some(f) = files.filter(|o| !o.is_none()) {
        ExtractedBody::Multipart(extract_files(f)?)
    } else if let Some(j) = json.filter(|o| !o.is_none()) {
        let mut buf = String::with_capacity(64);
        py_to_json_into(j, &mut buf)?;
        ExtractedBody::Json(buf)
    } else if let Some(d) = data.filter(|o| !o.is_none()) {
        if let Ok(b) = d.cast::<PyBytes>() {
            ExtractedBody::Raw(b.as_bytes().to_vec())
        } else if let Ok(s) = d.cast::<PyString>() {
            ExtractedBody::Raw(s.to_str()?.as_bytes().to_vec())
        } else {
            ExtractedBody::Form(extract_str_pairs(Some(d))?)
        }
    } else if let Some(b_obj) = body.filter(|o| !o.is_none()) {
        if let Ok(b) = b_obj.cast::<PyBytes>() {
            ExtractedBody::Raw(b.as_bytes().to_vec())
        } else if let Ok(s) = b_obj.cast::<PyString>() {
            ExtractedBody::Raw(s.to_str()?.as_bytes().to_vec())
        } else {
            return Err(PyTypeError::new_err("`body` must be `bytes` or `str`"));
        }
    } else {
        ExtractedBody::None
    };

    let dur = match timeout {
        Some(secs) if secs > 0.0 => Some(Duration::from_secs_f64(secs)),
        Some(_) => return Err(PyValueError::new_err("`timeout` must be positive")),
        None => None,
    };

    Ok(PreparedRequest {
        method: m,
        url,
        params: params_vec,
        headers: header_map,
        body: extracted_body,
        basic_auth: auth,
        bearer,
        timeout: dur,
    })
}

async fn execute_request(client: ReqwestClient, req: PreparedRequest) -> PyResult<Response> {
    let start = Instant::now();
    let mut rb = client.request(req.method, &req.url);
    if !req.params.is_empty() {
        rb = rb.query(&req.params);
    }
    if !req.headers.is_empty() {
        rb = rb.headers(req.headers);
    }
    if let Some((u, p)) = req.basic_auth {
        rb = rb.basic_auth(u, Some(p));
    }
    if let Some(tok) = req.bearer {
        rb = rb.bearer_auth(tok);
    }
    if let Some(t) = req.timeout {
        rb = rb.timeout(t);
    }
    match req.body {
        ExtractedBody::None => {}
        ExtractedBody::Json(s) => {
            rb = rb
                .header(CONTENT_TYPE, HeaderValue::from_static("application/json"))
                .body(s);
        }
        ExtractedBody::Form(pairs) => {
            rb = rb.form(&pairs);
        }
        ExtractedBody::Raw(bytes) => {
            rb = rb.body(bytes);
        }
        ExtractedBody::Multipart(parts) => {
            let mut form = MultipartForm::new();
            for (field, fname, bytes) in parts {
                let part = MultipartPart::bytes(bytes).file_name(fname);
                form = form.part(field, part);
            }
            rb = rb.multipart(form);
        }
    }

    let resp = rb.send().await.map_err(http_err)?;
    let status = resp.status().as_u16();
    let final_url = resp.url().to_string();
    let version = format!("{:?}", resp.version());

    let mut headers_map = HashMap::with_capacity(resp.headers().len());
    for (k, v) in resp.headers().iter() {
        let key = k.as_str().to_string();
        let val = v.to_str().unwrap_or("").to_string();
        headers_map
            .entry(key)
            .and_modify(|existing: &mut String| {
                existing.push_str(", ");
                existing.push_str(&val);
            })
            .or_insert(val);
    }

    let content = resp.bytes().await.map_err(http_err)?.to_vec();
    let elapsed = start.elapsed().as_secs_f64();

    Ok(Response {
        status,
        url: final_url,
        version,
        headers: headers_map,
        content,
        elapsed,
    })
}

async fn execute_download(
    client: ReqwestClient,
    req: PreparedRequest,
    path: String,
) -> PyResult<(String, u64, u16, String, f64)> {
    let start = Instant::now();
    let mut rb = client.request(req.method, &req.url);
    if !req.params.is_empty() {
        rb = rb.query(&req.params);
    }
    if !req.headers.is_empty() {
        rb = rb.headers(req.headers);
    }
    if let Some((u, p)) = req.basic_auth {
        rb = rb.basic_auth(u, Some(p));
    }
    if let Some(tok) = req.bearer {
        rb = rb.bearer_auth(tok);
    }
    if let Some(t) = req.timeout {
        rb = rb.timeout(t);
    }

    let resp = rb.send().await.map_err(http_err)?;
    let status = resp.status().as_u16();
    let final_url = resp.url().to_string();
    if status >= 400 {
        return Err(HttpError::new_err(format!(
            "HTTP {status} while downloading {final_url}"
        )));
    }

    let file = std::fs::File::create(&path).map_err(http_err)?;
    let mut writer = BufWriter::with_capacity(256 * 1024, file);
    let mut total: u64 = 0;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(http_err)?;
        writer.write_all(&bytes).map_err(http_err)?;
        total += bytes.len() as u64;
    }
    writer.flush().map_err(http_err)?;
    let elapsed = start.elapsed().as_secs_f64();

    Ok((path, total, status, final_url, elapsed))
}

// ─── Response ────────────────────────────────────────────────────────────────

/// HTTP response returned by `gramrs.http`.
#[pyclass(name = "Response")]
pub struct Response {
    status: u16,
    url: String,
    version: String,
    headers: HashMap<String, String>,
    content: Vec<u8>,
    elapsed: f64,
}

#[pymethods]
impl Response {
    #[getter]
    pub fn status(&self) -> u16 {
        self.status
    }

    #[getter]
    pub fn status_code(&self) -> u16 {
        self.status
    }

    #[getter]
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    #[getter]
    pub fn url(&self) -> &str {
        &self.url
    }

    #[getter]
    pub fn version(&self) -> &str {
        &self.version
    }

    #[getter]
    pub fn headers<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        for (k, v) in &self.headers {
            d.set_item(k, v)?;
        }
        Ok(d)
    }

    #[getter]
    pub fn content<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.content)
    }

    #[getter]
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.content).into_owned()
    }

    #[getter]
    pub fn elapsed(&self) -> f64 {
        self.elapsed
    }

    #[getter]
    pub fn content_length(&self) -> usize {
        self.content.len()
    }

    /// Case-insensitive header lookup.
    #[pyo3(signature = (name, default=None))]
    pub fn header(&self, name: &str, default: Option<String>) -> Option<String> {
        let lower = name.to_ascii_lowercase();
        self.headers.get(&lower).cloned().or(default)
    }

    /// Parses the response body as JSON in pure Rust.
    pub fn json(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        parse_json_bytes(py, &self.content)
    }

    /// Raises `HttpError` if status >= 400, otherwise returns `self`.
    pub fn raise_for_status<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let br = slf.borrow();
            if br.status >= 400 {
                return Err(HttpError::new_err(format!(
                    "HTTP {} for url {}",
                    br.status, br.url
                )));
            }
        }
        Ok(slf)
    }

    pub fn __repr__(&self) -> String {
        format!(
            "Response(status={}, bytes={}, elapsed={:.3}s, url={:?})",
            self.status,
            self.content.len(),
            self.elapsed,
            self.url
        )
    }
}

// ─── Session (Reusable Pooled HTTP Client) ───────────────────────────────────

/// Reusable async HTTP client with connection pooling, cookies, base URL, and proxy support.
#[pyclass(name = "Session")]
pub struct Session {
    base_url: Option<String>,
    client: Arc<RwLock<Option<ReqwestClient>>>,
}

impl Session {
    fn resolve_url(&self, url: &str) -> String {
        if url.starts_with("http://") || url.starts_with("https://") {
            return url.to_string();
        }
        match &self.base_url {
            Some(base) => {
                let b = base.trim_end_matches('/');
                let p = url.trim_start_matches('/');
                format!("{b}/{p}")
            }
            None => url.to_string(),
        }
    }

    fn get_client(&self) -> PyResult<ReqwestClient> {
        let guard = self.client.read().map_err(http_err)?;
        guard
            .as_ref()
            .cloned()
            .ok_or_else(|| HttpError::new_err("HTTP Session is closed"))
    }
}

#[pymethods]
impl Session {
    #[new]
    #[pyo3(signature = (
        *,
        base_url=None,
        headers=None,
        timeout=30.0,
        cookies=true,
        proxy=None,
        user_agent=None,
        verify=true,
        follow_redirects=true,
        max_redirects=10,
        pool_max_idle_per_host=32,
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        base_url: Option<String>,
        headers: Option<&Bound<'_, PyAny>>,
        timeout: Option<f64>,
        cookies: bool,
        proxy: Option<String>,
        user_agent: Option<String>,
        verify: bool,
        follow_redirects: bool,
        max_redirects: usize,
        pool_max_idle_per_host: usize,
    ) -> PyResult<Self> {
        let mut builder = ReqwestClient::builder()
            .tcp_nodelay(true)
            .cookie_store(cookies)
            .pool_max_idle_per_host(pool_max_idle_per_host)
            .danger_accept_invalid_certs(!verify);

        if let Some(secs) = timeout {
            if secs <= 0.0 {
                return Err(PyValueError::new_err("`timeout` must be positive"));
            }
            builder = builder.timeout(Duration::from_secs_f64(secs));
        }

        if follow_redirects {
            builder = builder.redirect(RedirectPolicy::limited(max_redirects));
        } else {
            builder = builder.redirect(RedirectPolicy::none());
        }

        if let Some(p) = proxy {
            builder = builder.proxy(Proxy::all(&p).map_err(http_err)?);
        }

        let ua = user_agent
            .unwrap_or_else(|| concat!("GramRs/", env!("CARGO_PKG_VERSION")).to_string());
        builder = builder.user_agent(ua);

        let header_pairs = extract_str_pairs(headers)?;
        if !header_pairs.is_empty() {
            builder = builder.default_headers(build_header_map(&header_pairs)?);
        }

        let client = builder.build().map_err(http_err)?;
        Ok(Self {
            base_url,
            client: Arc::new(RwLock::new(Some(client))),
        })
    }

    #[getter]
    pub fn base_url(&self) -> Option<&str> {
        self.base_url.as_deref()
    }

    #[getter]
    pub fn is_closed(&self) -> bool {
        self.client.read().map(|g| g.is_none()).unwrap_or(true)
    }

    pub fn close(&self) -> PyResult<()> {
        let mut guard = self.client.write().map_err(http_err)?;
        guard.take();
        Ok(())
    }

    #[pyo3(signature = (method, url, *, params=None, headers=None, json=None, data=None, body=None, files=None, auth=None, bearer=None, timeout=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn request<'py>(
        &self,
        py: Python<'py>,
        method: &str,
        url: &str,
        params: Option<&Bound<'py, PyAny>>,
        headers: Option<&Bound<'py, PyAny>>,
        json: Option<&Bound<'py, PyAny>>,
        data: Option<&Bound<'py, PyAny>>,
        body: Option<&Bound<'py, PyAny>>,
        files: Option<&Bound<'py, PyAny>>,
        auth: Option<(String, String)>,
        bearer: Option<String>,
        timeout: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let full_url = self.resolve_url(url);
        let req = prepare_request(
            method, full_url, params, headers, json, data, body, files, auth, bearer, timeout,
        )?;
        pyo3_async_runtimes::tokio::future_into_py(py, execute_request(client, req))
    }

    #[pyo3(signature = (url, *, params=None, headers=None, auth=None, bearer=None, timeout=None))]
    pub fn get<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        params: Option<&Bound<'py, PyAny>>,
        headers: Option<&Bound<'py, PyAny>>,
        auth: Option<(String, String)>,
        bearer: Option<String>,
        timeout: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.request(
            py, "GET", url, params, headers, None, None, None, None, auth, bearer, timeout,
        )
    }

    #[pyo3(signature = (url, *, params=None, headers=None, json=None, data=None, body=None, files=None, auth=None, bearer=None, timeout=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn post<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        params: Option<&Bound<'py, PyAny>>,
        headers: Option<&Bound<'py, PyAny>>,
        json: Option<&Bound<'py, PyAny>>,
        data: Option<&Bound<'py, PyAny>>,
        body: Option<&Bound<'py, PyAny>>,
        files: Option<&Bound<'py, PyAny>>,
        auth: Option<(String, String)>,
        bearer: Option<String>,
        timeout: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.request(
            py, "POST", url, params, headers, json, data, body, files, auth, bearer, timeout,
        )
    }

    #[pyo3(signature = (url, *, params=None, headers=None, json=None, data=None, body=None, files=None, auth=None, bearer=None, timeout=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn put<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        params: Option<&Bound<'py, PyAny>>,
        headers: Option<&Bound<'py, PyAny>>,
        json: Option<&Bound<'py, PyAny>>,
        data: Option<&Bound<'py, PyAny>>,
        body: Option<&Bound<'py, PyAny>>,
        files: Option<&Bound<'py, PyAny>>,
        auth: Option<(String, String)>,
        bearer: Option<String>,
        timeout: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.request(
            py, "PUT", url, params, headers, json, data, body, files, auth, bearer, timeout,
        )
    }

    #[pyo3(signature = (url, *, params=None, headers=None, json=None, data=None, body=None, files=None, auth=None, bearer=None, timeout=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn patch<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        params: Option<&Bound<'py, PyAny>>,
        headers: Option<&Bound<'py, PyAny>>,
        json: Option<&Bound<'py, PyAny>>,
        data: Option<&Bound<'py, PyAny>>,
        body: Option<&Bound<'py, PyAny>>,
        files: Option<&Bound<'py, PyAny>>,
        auth: Option<(String, String)>,
        bearer: Option<String>,
        timeout: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.request(
            py, "PATCH", url, params, headers, json, data, body, files, auth, bearer, timeout,
        )
    }

    #[pyo3(signature = (url, *, params=None, headers=None, json=None, data=None, body=None, auth=None, bearer=None, timeout=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn delete<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        params: Option<&Bound<'py, PyAny>>,
        headers: Option<&Bound<'py, PyAny>>,
        json: Option<&Bound<'py, PyAny>>,
        data: Option<&Bound<'py, PyAny>>,
        body: Option<&Bound<'py, PyAny>>,
        auth: Option<(String, String)>,
        bearer: Option<String>,
        timeout: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.request(
            py, "DELETE", url, params, headers, json, data, body, None, auth, bearer, timeout,
        )
    }

    #[pyo3(signature = (url, *, params=None, headers=None, auth=None, bearer=None, timeout=None))]
    pub fn head<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        params: Option<&Bound<'py, PyAny>>,
        headers: Option<&Bound<'py, PyAny>>,
        auth: Option<(String, String)>,
        bearer: Option<String>,
        timeout: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.request(
            py, "HEAD", url, params, headers, None, None, None, None, auth, bearer, timeout,
        )
    }

    /// Streams a remote URL directly to `path` on disk in Rust (zero Python buffer).
    #[pyo3(signature = (url, path, *, params=None, headers=None, auth=None, bearer=None, timeout=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn download<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        path: String,
        params: Option<&Bound<'py, PyAny>>,
        headers: Option<&Bound<'py, PyAny>>,
        auth: Option<(String, String)>,
        bearer: Option<String>,
        timeout: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let full_url = self.resolve_url(url);
        let req = prepare_request(
            "GET", full_url, params, headers, None, None, None, None, auth, bearer, timeout,
        )?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let (saved_path, bytes, status, final_url, elapsed) =
                execute_download(client, req, path).await?;
            Python::attach(|py| {
                let d = PyDict::new(py);
                d.set_item("path", saved_path)?;
                d.set_item("bytes", bytes)?;
                d.set_item("status", status)?;
                d.set_item("url", final_url)?;
                d.set_item("elapsed", elapsed)?;
                Ok::<Py<PyAny>, PyErr>(d.into_any().unbind())
            })
        })
    }

    pub fn __aenter__<'py>(slf: Py<Self>, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        pyo3_async_runtimes::tokio::future_into_py(py, async move { Ok(slf) })
    }

    #[pyo3(signature = (_exc_type=None, _exc_val=None, _exc_tb=None))]
    pub fn __aexit__<'py>(
        &self,
        py: Python<'py>,
        _exc_type: Option<&Bound<'py, PyAny>>,
        _exc_val: Option<&Bound<'py, PyAny>>,
        _exc_tb: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let _ = self.close();
        pyo3_async_runtimes::tokio::future_into_py(py, async move { Ok(false) })
    }

    pub fn __repr__(&self) -> String {
        format!(
            "Session(base_url={:?}, open={})",
            self.base_url,
            !self.is_closed()
        )
    }
}

// ─── Module-Level Async Functions (Global Pooled Client) ─────────────────────

#[pyfunction]
#[pyo3(signature = (method, url, *, params=None, headers=None, json=None, data=None, body=None, files=None, auth=None, bearer=None, timeout=None))]
#[allow(clippy::too_many_arguments)]
fn request<'py>(
    py: Python<'py>,
    method: &str,
    url: &str,
    params: Option<&Bound<'py, PyAny>>,
    headers: Option<&Bound<'py, PyAny>>,
    json: Option<&Bound<'py, PyAny>>,
    data: Option<&Bound<'py, PyAny>>,
    body: Option<&Bound<'py, PyAny>>,
    files: Option<&Bound<'py, PyAny>>,
    auth: Option<(String, String)>,
    bearer: Option<String>,
    timeout: Option<f64>,
) -> PyResult<Bound<'py, PyAny>> {
    let client = global_client()?;
    let req = prepare_request(
        method,
        url.to_string(),
        params,
        headers,
        json,
        data,
        body,
        files,
        auth,
        bearer,
        timeout,
    )?;
    pyo3_async_runtimes::tokio::future_into_py(py, execute_request(client, req))
}

#[pyfunction]
#[pyo3(signature = (url, *, params=None, headers=None, auth=None, bearer=None, timeout=None))]
fn get<'py>(
    py: Python<'py>,
    url: &str,
    params: Option<&Bound<'py, PyAny>>,
    headers: Option<&Bound<'py, PyAny>>,
    auth: Option<(String, String)>,
    bearer: Option<String>,
    timeout: Option<f64>,
) -> PyResult<Bound<'py, PyAny>> {
    request(
        py, "GET", url, params, headers, None, None, None, None, auth, bearer, timeout,
    )
}

#[pyfunction]
#[pyo3(signature = (url, *, params=None, headers=None, json=None, data=None, body=None, files=None, auth=None, bearer=None, timeout=None))]
#[allow(clippy::too_many_arguments)]
fn post<'py>(
    py: Python<'py>,
    url: &str,
    params: Option<&Bound<'py, PyAny>>,
    headers: Option<&Bound<'py, PyAny>>,
    json: Option<&Bound<'py, PyAny>>,
    data: Option<&Bound<'py, PyAny>>,
    body: Option<&Bound<'py, PyAny>>,
    files: Option<&Bound<'py, PyAny>>,
    auth: Option<(String, String)>,
    bearer: Option<String>,
    timeout: Option<f64>,
) -> PyResult<Bound<'py, PyAny>> {
    request(
        py, "POST", url, params, headers, json, data, body, files, auth, bearer, timeout,
    )
}

#[pyfunction]
#[pyo3(signature = (url, *, params=None, headers=None, json=None, data=None, body=None, files=None, auth=None, bearer=None, timeout=None))]
#[allow(clippy::too_many_arguments)]
fn put<'py>(
    py: Python<'py>,
    url: &str,
    params: Option<&Bound<'py, PyAny>>,
    headers: Option<&Bound<'py, PyAny>>,
    json: Option<&Bound<'py, PyAny>>,
    data: Option<&Bound<'py, PyAny>>,
    body: Option<&Bound<'py, PyAny>>,
    files: Option<&Bound<'py, PyAny>>,
    auth: Option<(String, String)>,
    bearer: Option<String>,
    timeout: Option<f64>,
) -> PyResult<Bound<'py, PyAny>> {
    request(
        py, "PUT", url, params, headers, json, data, body, files, auth, bearer, timeout,
    )
}

#[pyfunction]
#[pyo3(signature = (url, *, params=None, headers=None, json=None, data=None, body=None, files=None, auth=None, bearer=None, timeout=None))]
#[allow(clippy::too_many_arguments)]
fn patch<'py>(
    py: Python<'py>,
    url: &str,
    params: Option<&Bound<'py, PyAny>>,
    headers: Option<&Bound<'py, PyAny>>,
    json: Option<&Bound<'py, PyAny>>,
    data: Option<&Bound<'py, PyAny>>,
    body: Option<&Bound<'py, PyAny>>,
    files: Option<&Bound<'py, PyAny>>,
    auth: Option<(String, String)>,
    bearer: Option<String>,
    timeout: Option<f64>,
) -> PyResult<Bound<'py, PyAny>> {
    request(
        py, "PATCH", url, params, headers, json, data, body, files, auth, bearer, timeout,
    )
}

#[pyfunction]
#[pyo3(signature = (url, *, params=None, headers=None, json=None, data=None, body=None, auth=None, bearer=None, timeout=None))]
#[allow(clippy::too_many_arguments)]
fn delete<'py>(
    py: Python<'py>,
    url: &str,
    params: Option<&Bound<'py, PyAny>>,
    headers: Option<&Bound<'py, PyAny>>,
    json: Option<&Bound<'py, PyAny>>,
    data: Option<&Bound<'py, PyAny>>,
    body: Option<&Bound<'py, PyAny>>,
    auth: Option<(String, String)>,
    bearer: Option<String>,
    timeout: Option<f64>,
) -> PyResult<Bound<'py, PyAny>> {
    request(
        py, "DELETE", url, params, headers, json, data, body, None, auth, bearer, timeout,
    )
}

#[pyfunction]
#[pyo3(signature = (url, *, params=None, headers=None, auth=None, bearer=None, timeout=None))]
fn head<'py>(
    py: Python<'py>,
    url: &str,
    params: Option<&Bound<'py, PyAny>>,
    headers: Option<&Bound<'py, PyAny>>,
    auth: Option<(String, String)>,
    bearer: Option<String>,
    timeout: Option<f64>,
) -> PyResult<Bound<'py, PyAny>> {
    request(
        py, "HEAD", url, params, headers, None, None, None, None, auth, bearer, timeout,
    )
}

#[pyfunction]
#[pyo3(signature = (url, path, *, params=None, headers=None, auth=None, bearer=None, timeout=None))]
#[allow(clippy::too_many_arguments)]
fn download<'py>(
    py: Python<'py>,
    url: &str,
    path: String,
    params: Option<&Bound<'py, PyAny>>,
    headers: Option<&Bound<'py, PyAny>>,
    auth: Option<(String, String)>,
    bearer: Option<String>,
    timeout: Option<f64>,
) -> PyResult<Bound<'py, PyAny>> {
    let client = global_client()?;
    let req = prepare_request(
        "GET",
        url.to_string(),
        params,
        headers,
        None,
        None,
        None,
        None,
        auth,
        bearer,
        timeout,
    )?;
    pyo3_async_runtimes::tokio::future_into_py(py, async move {
        let (saved_path, bytes, status, final_url, elapsed) =
            execute_download(client, req, path).await?;
        Python::attach(|py| {
            let d = PyDict::new(py);
            d.set_item("path", saved_path)?;
            d.set_item("bytes", bytes)?;
            d.set_item("status", status)?;
            d.set_item("url", final_url)?;
            d.set_item("elapsed", elapsed)?;
            Ok::<Py<PyAny>, PyErr>(d.into_any().unbind())
        })
    })
}

pub fn register_http_submodule(py: Python<'_>, parent: &Bound<'_, PyModule>) -> PyResult<()> {
    let sub = PyModule::new(py, "http")?;
    sub.add("HttpError", py.get_type::<HttpError>())?;
    sub.add_class::<Session>()?;
    sub.add_class::<Response>()?;
    sub.add_function(wrap_pyfunction!(request, &sub)?)?;
    sub.add_function(wrap_pyfunction!(get, &sub)?)?;
    sub.add_function(wrap_pyfunction!(post, &sub)?)?;
    sub.add_function(wrap_pyfunction!(put, &sub)?)?;
    sub.add_function(wrap_pyfunction!(patch, &sub)?)?;
    sub.add_function(wrap_pyfunction!(delete, &sub)?)?;
    sub.add_function(wrap_pyfunction!(head, &sub)?)?;
    sub.add_function(wrap_pyfunction!(download, &sub)?)?;
    parent.add_submodule(&sub)?;
    Ok(())
}
