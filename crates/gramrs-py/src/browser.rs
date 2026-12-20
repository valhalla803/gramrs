//! Focused Pure-Rust Headless Chrome / Chromium CDP wrapper (`chromiumoxide`)
//! exposed as `gramrs.browser`.
//!
//! Designed specifically for JavaScript-rendered pages, SPAs, DOM interaction,
//! JS execution (`evaluate` / `evaluate_function`), cookies/storage extraction
//! (with seamless handoff to `gramrs.http`), and screenshot/PDF capture — with
//! zero OpenSSL dependencies and clean child-process lifecycle management.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chromiumoxide::browser::{Browser as CdpBrowser, BrowserConfig};
use chromiumoxide::cdp::browser_protocol::network::{
    CookieParam, DeleteCookiesParams, Headers, SetExtraHttpHeadersParams,
};
use chromiumoxide::cdp::browser_protocol::page::{CaptureScreenshotFormat, PrintToPdfParams};
use chromiumoxide::cdp::js_protocol::runtime::{CallArgument, CallFunctionOnParams};
use chromiumoxide::element::Element as CdpElement;
use chromiumoxide::handler::viewport::Viewport;
use chromiumoxide::page::{Page as CdpPage, ScreenshotParams};
use futures_util::StreamExt;
use pyo3::exceptions::{PyRuntimeError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

pyo3::create_exception!(gramrs.browser, BrowserError, PyRuntimeError);

fn browser_err(err: impl std::fmt::Display) -> PyErr {
    BrowserError::new_err(err.to_string())
}

// ─── JSON <-> Python Conversion Helpers ──────────────────────────────────────

fn serde_value_to_py(py: Python<'_>, val: &serde_json::Value) -> PyResult<Py<PyAny>> {
    match val {
        serde_json::Value::Null => Ok(py.None()),
        serde_json::Value::Bool(b) => Ok(PyBool::new(py, *b).to_owned().into_any().unbind()),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(i.into_pyobject(py)?.into_any().unbind())
            } else if let Some(u) = n.as_u64() {
                Ok(u.into_pyobject(py)?.into_any().unbind())
            } else if let Some(f) = n.as_f64() {
                Ok(f.into_pyobject(py)?.into_any().unbind())
            } else {
                Ok(py.None())
            }
        }
        serde_json::Value::String(s) => Ok(PyString::new(py, s).into_any().unbind()),
        serde_json::Value::Array(arr) => {
            let list = PyList::empty(py);
            for item in arr {
                list.append(serde_value_to_py(py, item)?)?;
            }
            Ok(list.into_any().unbind())
        }
        serde_json::Value::Object(map) => {
            let dict = PyDict::new(py);
            for (k, v) in map {
                dict.set_item(k, serde_value_to_py(py, v)?)?;
            }
            Ok(dict.into_any().unbind())
        }
    }
}

fn py_to_serde_value(obj: &Bound<'_, PyAny>) -> PyResult<serde_json::Value> {
    if obj.is_none() {
        return Ok(serde_json::Value::Null);
    }
    if obj.is_instance_of::<PyBool>() {
        let b: bool = obj.extract()?;
        return Ok(serde_json::Value::Bool(b));
    }
    if let Ok(i) = obj.cast::<PyInt>() {
        if let Ok(v) = i.extract::<i64>() {
            return Ok(serde_json::Value::Number(v.into()));
        }
        if let Ok(v) = i.extract::<u64>() {
            return Ok(serde_json::Value::Number(v.into()));
        }
        let v: f64 = i.extract()?;
        let n = serde_json::Number::from_f64(v)
            .ok_or_else(|| PyValueError::new_err("Integer out of JSON range"))?;
        return Ok(serde_json::Value::Number(n));
    }
    if let Ok(f) = obj.cast::<PyFloat>() {
        let v: f64 = f.extract()?;
        let n = serde_json::Number::from_f64(v)
            .ok_or_else(|| PyValueError::new_err("NaN/Infinity are not valid JSON numbers"))?;
        return Ok(serde_json::Value::Number(n));
    }
    if let Ok(s) = obj.cast::<PyString>() {
        return Ok(serde_json::Value::String(s.to_str()?.to_string()));
    }
    if let Ok(list) = obj.cast::<PyList>() {
        let mut out = Vec::with_capacity(list.len());
        for item in list.iter() {
            out.push(py_to_serde_value(&item)?);
        }
        return Ok(serde_json::Value::Array(out));
    }
    if let Ok(tuple) = obj.cast::<PyTuple>() {
        let mut out = Vec::with_capacity(tuple.len());
        for item in tuple.iter() {
            out.push(py_to_serde_value(&item)?);
        }
        return Ok(serde_json::Value::Array(out));
    }
    if let Ok(dict) = obj.cast::<PyDict>() {
        let mut map = serde_json::Map::with_capacity(dict.len());
        for (k, v) in dict.iter() {
            let key = k.str()?.to_str()?.to_string();
            map.insert(key, py_to_serde_value(&v)?);
        }
        return Ok(serde_json::Value::Object(map));
    }
    Err(PyTypeError::new_err(format!(
        "Object of type '{}' is not JSON serializable for JS evaluation",
        obj.get_type().name()?
    )))
}

fn parse_screenshot_format(format: &str) -> PyResult<CaptureScreenshotFormat> {
    match format.to_ascii_lowercase().as_str() {
        "png" => Ok(CaptureScreenshotFormat::Png),
        "jpeg" | "jpg" => Ok(CaptureScreenshotFormat::Jpeg),
        "webp" => Ok(CaptureScreenshotFormat::Webp),
        other => Err(PyValueError::new_err(format!(
            "Unsupported screenshot format '{other}'. Expected 'png', 'jpeg', or 'webp'."
        ))),
    }
}

fn is_js_truthy(val: &serde_json::Value) -> bool {
    match val {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_f64().map(|f| f != 0.0 && !f.is_nan()).unwrap_or(false),
        serde_json::Value::String(s) => !s.is_empty(),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => true,
    }
}

fn parse_cookie_dict(dict: &Bound<'_, PyDict>) -> PyResult<CookieParam> {
    let name: String = dict
        .get_item("name")?
        .ok_or_else(|| PyValueError::new_err("Cookie dict requires 'name'"))?
        .extract()?;
    let value: String = dict
        .get_item("value")?
        .ok_or_else(|| PyValueError::new_err("Cookie dict requires 'value'"))?
        .extract()?;

    let mut cp = CookieParam::new(name, value);
    if let Some(v) = dict.get_item("domain")? {
        if !v.is_none() {
            cp.domain = Some(v.extract()?);
        }
    }
    if let Some(v) = dict.get_item("path")? {
        if !v.is_none() {
            cp.path = Some(v.extract()?);
        }
    }
    if let Some(v) = dict.get_item("url")? {
        if !v.is_none() {
            cp.url = Some(v.extract()?);
        }
    }
    if let Some(v) = dict.get_item("secure")? {
        if !v.is_none() {
            cp.secure = Some(v.extract()?);
        }
    }
    if let Some(v) = dict.get_item("http_only")? {
        if !v.is_none() {
            cp.http_only = Some(v.extract()?);
        }
    }
    Ok(cp)
}


fn find_system_browser_fallback() -> Option<std::path::PathBuf> {
    let candidates: &[&str] = if cfg!(windows) {
        &["chrome.exe", "brave.exe", "msedge.exe", "chromium.exe"]
    } else {
        &[
            "chromium",
            "chromium-browser",
            "google-chrome",
            "google-chrome-stable",
            "brave",
            "brave-browser",
            "microsoft-edge",
            "microsoft-edge-stable",
            "vivaldi",
        ]
    };
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            for bin in candidates {
                let p = dir.join(bin);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}

// ─── Element ─────────────────────────────────────────────────────────────────

/// Lightweight handle to a DOM element inside a `Page`.
#[pyclass(name = "Element", skip_from_py_object)]
#[derive(Clone)]
pub struct Element {
    inner: Arc<CdpElement>,
}

#[pymethods]
impl Element {
    /// Returns the element's `innerText`.
    fn text<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let txt = el.inner_text().await.map_err(browser_err)?;
            Ok(txt)
        })
    }

    /// Returns the element's `innerHTML`.
    fn html<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let h = el.inner_html().await.map_err(browser_err)?;
            Ok(h)
        })
    }

    /// Returns the element's `outerHTML`.
    fn outer_html<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let h = el.outer_html().await.map_err(browser_err)?;
            Ok(h)
        })
    }

    /// Returns the value of the given HTML attribute, or `None` if absent.
    fn attr<'py>(&self, py: Python<'py>, name: String) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let val = el.attribute(&name).await.map_err(browser_err)?;
            Ok(val)
        })
    }

    /// Returns a JavaScript property on the DOM element (e.g. `"value"`, `"checked"`).
    fn prop<'py>(&self, py: Python<'py>, name: String) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let val = el.property(&name).await.map_err(browser_err)?;
            Python::attach(|py| match val {
                Some(v) => serde_value_to_py(py, &v),
                None => Ok(py.None()),
            })
        })
    }

    /// Scrolls into view and clicks the element.
    fn click<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            el.click().await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Scrolls into view and hovers the mouse over the element.
    fn hover<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            el.hover().await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Focuses the element.
    fn focus<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            el.focus().await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Scrolls the element into the visible viewport.
    fn scroll_into_view<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            el.scroll_into_view().await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Types text keystroke-by-keystroke into the element.
    fn type_text<'py>(&self, py: Python<'py>, text: String) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            el.type_str(&text).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Presses a keyboard key (e.g. `"Enter"`, `"Escape"`, `"Tab"`).
    fn press_key<'py>(&self, py: Python<'py>, key: String) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            el.press_key(&key).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Sets an input/textarea value cleanly and dispatches `input` & `change` events
    /// (compatible with React, Vue, Angular, and vanilla JS).
    fn fill<'py>(&self, py: Python<'py>, value: String) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let encoded = serde_json::to_string(&value).map_err(browser_err)?;
            let js = format!(
                r#"function() {{
                    this.focus();
                    const val = {encoded};
                    const proto = this.tagName === 'TEXTAREA'
                        ? window.HTMLTextAreaElement.prototype
                        : window.HTMLInputElement.prototype;
                    const desc = Object.getOwnPropertyDescriptor(proto, 'value');
                    if (desc && desc.set) {{
                        desc.set.call(this, val);
                    }} else {{
                        this.value = val;
                    }}
                    this.dispatchEvent(new Event('input', {{ bubbles: true }}));
                    this.dispatchEvent(new Event('change', {{ bubbles: true }}));
                }}"#
            );
            el.call_js_fn(js, false).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Finds the first descendant matching the CSS selector, or `None`.
    fn query<'py>(&self, py: Python<'py>, selector: String) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            match el.find_element(&selector).await {
                Ok(child) => Ok(Some(Element {
                    inner: Arc::new(child),
                })),
                Err(_) => Ok(None),
            }
        })
    }

    /// Finds all descendants matching the CSS selector.
    fn query_all<'py>(&self, py: Python<'py>, selector: String) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let children = el.find_elements(&selector).await.map_err(browser_err)?;
            Ok(children
                .into_iter()
                .map(|c| Element { inner: Arc::new(c) })
                .collect::<Vec<_>>())
        })
    }

    /// Captures a screenshot of this element and returns raw image bytes.
    #[pyo3(signature = (*, format="png"))]
    fn screenshot<'py>(&self, py: Python<'py>, format: &str) -> PyResult<Bound<'py, PyAny>> {
        let el = self.inner.clone();
        let fmt = parse_screenshot_format(format)?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let bytes = el.screenshot(fmt).await.map_err(browser_err)?;
            Python::attach(|py| Ok::<Py<PyAny>, PyErr>(PyBytes::new(py, &bytes).into_any().unbind()))
        })
    }

    fn __repr__(&self) -> String {
        "<gramrs.browser.Element>".to_string()
    }
}

// ─── Page ────────────────────────────────────────────────────────────────────

/// A single browser tab/page controlled over Chrome DevTools Protocol (CDP).
#[pyclass(name = "Page", skip_from_py_object)]
#[derive(Clone)]
pub struct Page {
    inner: CdpPage,
}

#[pymethods]
impl Page {
    /// Navigates to `url` and waits until the page load event completes.
    fn goto<'py>(&self, py: Python<'py>, url: String) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            page.goto(url).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Reloads the current page.
    fn reload<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            page.reload().await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Replaces the page's HTML content directly.
    fn set_content<'py>(&self, py: Python<'py>, html: String) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            page.set_content(html).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Returns the full rendered HTML content of the page (after JS execution).
    fn content<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let html = page.content().await.map_err(browser_err)?;
            Ok(html)
        })
    }

    /// Returns the current document title, or `None`.
    fn title<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let t = page.get_title().await.map_err(browser_err)?;
            Ok(t)
        })
    }

    /// Returns the current page URL, or `None`.
    fn url<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let u = page.url().await.map_err(browser_err)?;
            Ok(u)
        })
    }

    /// Returns the active User-Agent string of this page.
    fn user_agent<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let ua = page.user_agent().await.map_err(browser_err)?;
            Ok(ua)
        })
    }

    /// Overrides the User-Agent string for this page.
    fn set_user_agent<'py>(&self, py: Python<'py>, user_agent: String) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            page.set_user_agent(user_agent).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Enables stealth patches (`navigator.webdriver`, plugins, permissions, `window.chrome`).
    #[pyo3(signature = (user_agent=None))]
    fn enable_stealth<'py>(
        &self,
        py: Python<'py>,
        user_agent: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            if let Some(ua) = user_agent {
                page.enable_stealth_mode_with_agent(&ua)
                    .await
                    .map_err(browser_err)?;
            } else {
                page.enable_stealth_mode().await.map_err(browser_err)?;
            }
            Ok(ret)
        })
    }

    /// Injects a JavaScript snippet to run on every new document before page scripts execute.
    fn add_init_script<'py>(&self, py: Python<'py>, script: String) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let id = page.add_init_script(script).await.map_err(browser_err)?;
            Ok(id.as_ref().to_string())
        })
    }

    /// Sets extra HTTP headers sent on every request from this page.
    fn set_extra_headers<'py>(
        &self,
        py: Python<'py>,
        headers: HashMap<String, String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let params = SetExtraHttpHeadersParams::new(Headers::new(serde_json::json!(headers)));
            page.execute(params).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Waits for an in-flight navigation triggered by a click or script to finish.
    fn wait_for_navigation<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            page.wait_for_navigation().await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Polls until a DOM element matching `selector` appears or `timeout` seconds elapse.
    #[pyo3(signature = (selector, *, timeout=30.0, poll_interval=0.1))]
    fn wait_for_selector<'py>(
        &self,
        py: Python<'py>,
        selector: String,
        timeout: f64,
        poll_interval: f64,
    ) -> PyResult<Bound<'py, PyAny>> {
        if timeout <= 0.0 || !timeout.is_finite() {
            return Err(PyValueError::new_err("timeout must be a positive finite number"));
        }
        let interval = Duration::from_secs_f64(poll_interval.clamp(0.01, 5.0));
        let deadline = Instant::now() + Duration::from_secs_f64(timeout);
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            loop {
                if let Ok(el) = page.find_element(&selector).await {
                    return Ok(Element {
                        inner: Arc::new(el),
                    });
                }
                if Instant::now() >= deadline {
                    return Err(BrowserError::new_err(format!(
                        "Timed out after {timeout:.1}s waiting for selector '{selector}'"
                    )));
                }
                tokio::time::sleep(interval).await;
            }
        })
    }

    /// Polls until a JavaScript expression or function evaluates to a truthy value.
    #[pyo3(signature = (expression, *, timeout=30.0, poll_interval=0.1))]
    fn wait_for_function<'py>(
        &self,
        py: Python<'py>,
        expression: String,
        timeout: f64,
        poll_interval: f64,
    ) -> PyResult<Bound<'py, PyAny>> {
        if timeout <= 0.0 || !timeout.is_finite() {
            return Err(PyValueError::new_err("timeout must be a positive finite number"));
        }
        let interval = Duration::from_secs_f64(poll_interval.clamp(0.01, 5.0));
        let deadline = Instant::now() + Duration::from_secs_f64(timeout);
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            loop {
                if let Ok(res) = page.evaluate(expression.as_str()).await {
                    if let Some(val) = res.value() {
                        if is_js_truthy(val) {
                            let owned = val.clone();
                            return Python::attach(|py| serde_value_to_py(py, &owned));
                        }
                    }
                }
                if Instant::now() >= deadline {
                    return Err(BrowserError::new_err(format!(
                        "Timed out after {timeout:.1}s waiting for JS condition"
                    )));
                }
                tokio::time::sleep(interval).await;
            }
        })
    }

    /// Evaluates a JavaScript expression or function (sync or async Promise) in the page context.
    fn evaluate<'py>(&self, py: Python<'py>, script: String) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let res = page.evaluate(script).await.map_err(browser_err)?;
            let owned = res.value().cloned();
            Python::attach(|py| match owned {
                Some(v) => serde_value_to_py(py, &v),
                None => Ok(py.None()),
            })
        })
    }

    /// Calls a JavaScript function declaration (e.g. `"(a, b) => a + b"` or `"async (x) => ..."`)
    /// with JSON-serialized Python arguments and awaits any returned Promise.
    #[pyo3(signature = (function_declaration, args=None))]
    fn evaluate_function<'py>(
        &self,
        py: Python<'py>,
        function_declaration: String,
        args: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut call_args: Vec<CallArgument> = Vec::new();
        if let Some(a) = args {
            if let Ok(list) = a.cast::<PyList>() {
                for item in list.iter() {
                    let v = py_to_serde_value(&item)?;
                    call_args.push(CallArgument::builder().value(v).build());
                }
            } else if let Ok(tuple) = a.cast::<PyTuple>() {
                for item in tuple.iter() {
                    let v = py_to_serde_value(&item)?;
                    call_args.push(CallArgument::builder().value(v).build());
                }
            } else {
                return Err(PyTypeError::new_err("args must be a list or tuple"));
            }
        }
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let mut builder = CallFunctionOnParams::builder()
                .function_declaration(function_declaration)
                .await_promise(true)
                .return_by_value(true);
            for arg in call_args {
                builder = builder.argument(arg);
            }
            let params = builder.build().map_err(browser_err)?;
            let res = page.evaluate_function(params).await.map_err(browser_err)?;
            let owned = res.value().cloned();
            Python::attach(|py| match owned {
                Some(v) => serde_value_to_py(py, &v),
                None => Ok(py.None()),
            })
        })
    }

    /// Returns the first DOM element matching `selector`, or `None`.
    fn query<'py>(&self, py: Python<'py>, selector: String) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            match page.find_element(&selector).await {
                Ok(el) => Ok(Some(Element {
                    inner: Arc::new(el),
                })),
                Err(_) => Ok(None),
            }
        })
    }

    /// Returns all DOM elements matching `selector`.
    fn query_all<'py>(&self, py: Python<'py>, selector: String) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let els = page.find_elements(&selector).await.map_err(browser_err)?;
            Ok(els
                .into_iter()
                .map(|e| Element { inner: Arc::new(e) })
                .collect::<Vec<_>>())
        })
    }

    /// Returns the first DOM element matching an XPath expression, or `None`.
    fn xpath<'py>(&self, py: Python<'py>, expression: String) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            match page.find_xpath(&expression).await {
                Ok(el) => Ok(Some(Element {
                    inner: Arc::new(el),
                })),
                Err(_) => Ok(None),
            }
        })
    }

    /// Returns all DOM elements matching an XPath expression.
    fn xpath_all<'py>(&self, py: Python<'py>, expression: String) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let els = page.find_xpaths(&expression).await.map_err(browser_err)?;
            Ok(els
                .into_iter()
                .map(|e| Element { inner: Arc::new(e) })
                .collect::<Vec<_>>())
        })
    }

    /// Convenience shortcut: finds `selector` and clicks it.
    fn click<'py>(&self, py: Python<'py>, selector: String) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let el = page.find_element(&selector).await.map_err(browser_err)?;
            el.click().await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Convenience shortcut: finds `selector` and fills its value (React/Vue/vanilla compatible).
    fn fill<'py>(
        &self,
        py: Python<'py>,
        selector: String,
        value: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let el = page.find_element(&selector).await.map_err(browser_err)?;
            let encoded = serde_json::to_string(&value).map_err(browser_err)?;
            let js = format!(
                r#"function() {{
                    this.focus();
                    const val = {encoded};
                    const proto = this.tagName === 'TEXTAREA'
                        ? window.HTMLTextAreaElement.prototype
                        : window.HTMLInputElement.prototype;
                    const desc = Object.getOwnPropertyDescriptor(proto, 'value');
                    if (desc && desc.set) {{
                        desc.set.call(this, val);
                    }} else {{
                        this.value = val;
                    }}
                    this.dispatchEvent(new Event('input', {{ bubbles: true }}));
                    this.dispatchEvent(new Event('change', {{ bubbles: true }}));
                }}"#
            );
            el.call_js_fn(js, false).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Convenience shortcut: finds `selector`, clicks it, and types `text`.
    fn type_text<'py>(
        &self,
        py: Python<'py>,
        selector: String,
        text: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let el = page.find_element(&selector).await.map_err(browser_err)?;
            el.click().await.map_err(browser_err)?;
            el.type_str(&text).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Returns all cookies matching the page's current URL as a list of dicts.
    fn cookies<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let cookies = page.get_cookies().await.map_err(browser_err)?;
            Python::attach(|py| {
                let list = PyList::empty(py);
                for c in cookies {
                    let d = PyDict::new(py);
                    d.set_item("name", c.name)?;
                    d.set_item("value", c.value)?;
                    d.set_item("domain", c.domain)?;
                    d.set_item("path", c.path)?;
                    d.set_item("expires", c.expires)?;
                    d.set_item("http_only", c.http_only)?;
                    d.set_item("secure", c.secure)?;
                    d.set_item("session", c.session)?;
                    if let Some(ss) = c.same_site {
                        d.set_item("same_site", format!("{ss:?}"))?;
                    } else {
                        d.set_item("same_site", py.None())?;
                    }
                    list.append(d)?;
                }
                Ok::<Py<PyAny>, PyErr>(list.into_any().unbind())
            })
        })
    }

    /// Returns cookies as a flat `{name: value}` dict (ready for `gramrs.http`).
    fn cookies_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let cookies = page.get_cookies().await.map_err(browser_err)?;
            let mut map = HashMap::with_capacity(cookies.len());
            for c in cookies {
                map.insert(c.name, c.value);
            }
            Ok(map)
        })
    }

    /// Returns a formatted HTTP `Cookie` header string (`"k1=v1; k2=v2"`).
    fn cookie_header<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let cookies = page.get_cookies().await.map_err(browser_err)?;
            let joined = cookies
                .into_iter()
                .map(|c| format!("{}={}", c.name, c.value))
                .collect::<Vec<_>>()
                .join("; ");
            Ok(joined)
        })
    }

    /// Sets a single cookie on the page.
    #[pyo3(signature = (name, value, *, domain=None, path=None, url=None, secure=None, http_only=None))]
    #[allow(clippy::too_many_arguments)]
    fn set_cookie<'py>(
        &self,
        py: Python<'py>,
        name: String,
        value: String,
        domain: Option<String>,
        path: Option<String>,
        url: Option<String>,
        secure: Option<bool>,
        http_only: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        let mut cp = CookieParam::new(name, value);
        cp.domain = domain;
        cp.path = path;
        cp.url = url;
        cp.secure = secure;
        cp.http_only = http_only;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            page.set_cookie(cp).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Sets multiple cookies from a list of dicts (`{"name": ..., "value": ..., ...}`).
    fn set_cookies<'py>(
        &self,
        py: Python<'py>,
        cookies: &Bound<'py, PyList>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut params = Vec::with_capacity(cookies.len());
        for item in cookies.iter() {
            let d = item
                .cast::<PyDict>()
                .map_err(|_| PyTypeError::new_err("Each cookie must be a dict"))?;
            params.push(parse_cookie_dict(d)?);
        }
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            page.set_cookies(params).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Deletes all cookies matching the page's current URL.
    fn clear_cookies<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let cookies = page.get_cookies().await.map_err(browser_err)?;
            let dels: Vec<DeleteCookiesParams> = cookies
                .into_iter()
                .map(|c| {
                    let mut p = DeleteCookiesParams::new(c.name);
                    p.domain = Some(c.domain);
                    p.path = Some(c.path);
                    p
                })
                .collect();
            if !dels.is_empty() {
                page.delete_cookies(dels).await.map_err(browser_err)?;
            }
            Ok(ret)
        })
    }

    /// Returns all entries in `window.localStorage` as a `{key: value}` dict.
    fn local_storage<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let res = page
                .evaluate("Object.assign({}, window.localStorage)")
                .await
                .map_err(browser_err)?;
            let map: HashMap<String, String> = res
                .into_value()
                .map_err(browser_err)?;
            Ok(map)
        })
    }

    /// Sets a key/value pair in `window.localStorage`.
    fn set_local_storage<'py>(
        &self,
        py: Python<'py>,
        key: String,
        value: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let params = CallFunctionOnParams::builder()
                .function_declaration("(k, v) => { window.localStorage.setItem(k, v); }")
                .argument(CallArgument::builder().value(serde_json::json!(key)).build())
                .argument(CallArgument::builder().value(serde_json::json!(value)).build())
                .build()
                .map_err(browser_err)?;
            page.evaluate_function(params).await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Returns all entries in `window.sessionStorage` as a `{key: value}` dict.
    fn session_storage<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let res = page
                .evaluate("Object.assign({}, window.sessionStorage)")
                .await
                .map_err(browser_err)?;
            let map: HashMap<String, String> = res
                .into_value()
                .map_err(browser_err)?;
            Ok(map)
        })
    }

    /// Captures a screenshot of the page and returns image bytes (optionally saving to `path`).
    #[pyo3(signature = (*, full_page=false, format="png", quality=None, omit_background=false, path=None))]
    fn screenshot<'py>(
        &self,
        py: Python<'py>,
        full_page: bool,
        format: &str,
        quality: Option<i64>,
        omit_background: bool,
        path: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let fmt = parse_screenshot_format(format)?;
        let mut builder = ScreenshotParams::builder()
            .format(fmt)
            .full_page(full_page)
            .omit_background(omit_background);
        if let Some(q) = quality {
            builder = builder.quality(q);
        }
        let params = builder.build();
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let bytes = if let Some(p) = path {
                page.save_screenshot(params, p).await.map_err(browser_err)?
            } else {
                page.screenshot(params).await.map_err(browser_err)?
            };
            Python::attach(|py| Ok::<Py<PyAny>, PyErr>(PyBytes::new(py, &bytes).into_any().unbind()))
        })
    }

    /// Prints the page to PDF (headless Chrome) and returns PDF bytes (optionally saving to `path`).
    #[pyo3(signature = (*, landscape=false, print_background=true, scale=1.0, paper_width=None, paper_height=None, path=None))]
    #[allow(clippy::too_many_arguments)]
    fn pdf<'py>(
        &self,
        py: Python<'py>,
        landscape: bool,
        print_background: bool,
        scale: f64,
        paper_width: Option<f64>,
        paper_height: Option<f64>,
        path: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut builder = PrintToPdfParams::builder()
            .landscape(landscape)
            .print_background(print_background)
            .scale(scale);
        if let Some(w) = paper_width {
            builder = builder.paper_width(w);
        }
        if let Some(h) = paper_height {
            builder = builder.paper_height(h);
        }
        let params = builder.build();
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let bytes = if let Some(p) = path {
                page.save_pdf(params, p).await.map_err(browser_err)?
            } else {
                page.pdf(params).await.map_err(browser_err)?
            };
            Python::attach(|py| Ok::<Py<PyAny>, PyErr>(PyBytes::new(py, &bytes).into_any().unbind()))
        })
    }

    /// Brings this tab to the front.
    fn bring_to_front<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            page.bring_to_front().await.map_err(browser_err)?;
            Ok(ret)
        })
    }

    /// Closes this page/tab.
    fn close<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            page.close().await.map_err(browser_err)?;
            Ok(())
        })
    }

    fn __aenter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move { Ok(ret) })
    }

    #[pyo3(signature = (_exc_type=None, _exc_val=None, _exc_tb=None))]
    fn __aexit__<'py>(
        &self,
        py: Python<'py>,
        _exc_type: Option<&Bound<'py, PyAny>>,
        _exc_val: Option<&Bound<'py, PyAny>>,
        _exc_tb: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let page = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let _ = page.close().await;
            Ok(false)
        })
    }

    fn __repr__(&self) -> String {
        "<gramrs.browser.Page>".to_string()
    }
}

// ─── Browser ─────────────────────────────────────────────────────────────────

/// High-level async Chrome / Chromium controller backed by Pure-Rust `chromiumoxide`.
#[pyclass(name = "Browser", skip_from_py_object)]
#[derive(Clone)]
pub struct Browser {
    inner: Arc<Mutex<Option<CdpBrowser>>>,
    handler_task: Arc<Mutex<Option<JoinHandle<()>>>>,
    owned_process: bool,
}

#[pymethods]
impl Browser {
    /// Launches a local Chrome or Chromium process over CDP.
    #[staticmethod]
    #[pyo3(signature = (
        *,
        headless=true,
        new_headless=true,
        executable_path=None,
        user_data_dir=None,
        proxy=None,
        user_agent=None,
        viewport=Some((1280, 720)),
        window_size=None,
        no_sandbox=false,
        incognito=false,
        stealth=false,
        args=None,
        launch_timeout=20.0,
        request_timeout=30.0
    ))]
    #[allow(clippy::too_many_arguments)]
    fn launch<'py>(
        py: Python<'py>,
        headless: bool,
        new_headless: bool,
        executable_path: Option<String>,
        user_data_dir: Option<String>,
        proxy: Option<String>,
        user_agent: Option<String>,
        viewport: Option<(u32, u32)>,
        window_size: Option<(u32, u32)>,
        no_sandbox: bool,
        incognito: bool,
        stealth: bool,
        args: Option<Vec<String>>,
        launch_timeout: f64,
        request_timeout: f64,
    ) -> PyResult<Bound<'py, PyAny>> {
        if launch_timeout <= 0.0 || !launch_timeout.is_finite() {
            return Err(PyValueError::new_err("launch_timeout must be positive"));
        }
        if request_timeout <= 0.0 || !request_timeout.is_finite() {
            return Err(PyValueError::new_err("request_timeout must be positive"));
        }

        let mut builder = BrowserConfig::builder()
            .launch_timeout(Duration::from_secs_f64(launch_timeout))
            .request_timeout(Duration::from_secs_f64(request_timeout));

        if !headless {
            builder = builder.with_head();
        } else if new_headless {
            builder = builder.new_headless_mode();
        }

        if no_sandbox {
            builder = builder.no_sandbox();
        }
        if incognito {
            builder = builder.incognito();
        }
        if stealth {
            builder = builder.hide();
        }
        if let Some(path) = executable_path {
            builder = builder.chrome_executable(path);
        } else if let Some(found) = find_system_browser_fallback() {
            builder = builder.chrome_executable(found);
        }
        if let Some(dir) = user_data_dir {
            builder = builder.user_data_dir(dir);
        }
        if let Some(p) = proxy {
            builder = builder.arg(format!("--proxy-server={p}"));
        }
        if let Some(ua) = user_agent {
            builder = builder.arg(format!("--user-agent={ua}"));
        }
        if let Some((w, h)) = viewport {
            builder = builder.viewport(Some(Viewport {
                width: w,
                height: h,
                ..Default::default()
            }));
        } else {
            builder = builder.viewport(None);
        }
        if let Some((w, h)) = window_size {
            builder = builder.window_size(w, h);
        }
        if let Some(extra) = args {
            builder = builder.args(extra);
        }

        let config = builder.build().map_err(browser_err)?;

        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let (browser, mut handler) = CdpBrowser::launch(config).await.map_err(browser_err)?;
            let task = tokio::spawn(async move {
                while let Some(item) = handler.next().await {
                    if item.is_err() {
                        break;
                    }
                }
            });
            Ok(Browser {
                inner: Arc::new(Mutex::new(Some(browser))),
                handler_task: Arc::new(Mutex::new(Some(task))),
                owned_process: true,
            })
        })
    }

    /// Connects to an already-running Chrome/Chromium instance (`ws://...` or `http://127.0.0.1:9222`).
    #[staticmethod]
    fn connect<'py>(py: Python<'py>, url: String) -> PyResult<Bound<'py, PyAny>> {
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let (browser, mut handler) = CdpBrowser::connect(url).await.map_err(browser_err)?;
            let task = tokio::spawn(async move {
                while let Some(item) = handler.next().await {
                    if item.is_err() {
                        break;
                    }
                }
            });
            Ok(Browser {
                inner: Arc::new(Mutex::new(Some(browser))),
                handler_task: Arc::new(Mutex::new(Some(task))),
                owned_process: false,
            })
        })
    }

    /// Opens a new tab/page and optionally navigates to `url` and applies stealth/User-Agent.
    #[pyo3(signature = (url="about:blank", *, stealth=false, user_agent=None))]
    fn new_page<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        stealth: bool,
        user_agent: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let inner = self.inner.clone();
        let url_owned = url.to_string();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let guard = inner.lock().await;
            let browser = guard
                .as_ref()
                .ok_or_else(|| BrowserError::new_err("Browser is already closed"))?;
            let page = browser.new_page(url_owned).await.map_err(browser_err)?;
            drop(guard);

            if stealth {
                if let Some(ua) = user_agent {
                    page.enable_stealth_mode_with_agent(&ua)
                        .await
                        .map_err(browser_err)?;
                } else {
                    page.enable_stealth_mode().await.map_err(browser_err)?;
                }
            } else if let Some(ua) = user_agent {
                page.set_user_agent(ua).await.map_err(browser_err)?;
            }

            Ok(Page { inner: page })
        })
    }

    /// Returns all currently open pages/tabs in this browser.
    fn pages<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let inner = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let guard = inner.lock().await;
            let browser = guard
                .as_ref()
                .ok_or_else(|| BrowserError::new_err("Browser is already closed"))?;
            let pages = browser.pages().await.map_err(browser_err)?;
            Ok(pages.into_iter().map(|p| Page { inner: p }).collect::<Vec<_>>())
        })
    }

    /// Returns browser version metadata (`product`, `protocol_version`, `js_version`, `user_agent`, `revision`).
    fn version<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let inner = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let guard = inner.lock().await;
            let browser = guard
                .as_ref()
                .ok_or_else(|| BrowserError::new_err("Browser is already closed"))?;
            let v = browser.version().await.map_err(browser_err)?;
            let mut map = HashMap::new();
            map.insert("product".to_string(), v.product);
            map.insert("protocol_version".to_string(), v.protocol_version);
            map.insert("js_version".to_string(), v.js_version);
            map.insert("user_agent".to_string(), v.user_agent);
            map.insert("revision".to_string(), v.revision);
            Ok(map)
        })
    }

    /// Returns the browser's default User-Agent string.
    fn user_agent<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let inner = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let guard = inner.lock().await;
            let browser = guard
                .as_ref()
                .ok_or_else(|| BrowserError::new_err("Browser is already closed"))?;
            let ua = browser.user_agent().await.map_err(browser_err)?;
            Ok(ua)
        })
    }

    /// Gracefully closes the browser and reaps the child process (no zombie processes).
    fn close<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let inner = self.inner.clone();
        let handler_task = self.handler_task.clone();
        let owned = self.owned_process;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let mut guard = inner.lock().await;
            if let Some(mut browser) = guard.take() {
                let _ = browser.close().await;
                if owned {
                    let wait_res =
                        tokio::time::timeout(Duration::from_secs(5), browser.wait()).await;
                    if wait_res.is_err() {
                        let _ = browser.kill().await;
                    }
                }
            }
            let mut t_guard = handler_task.lock().await;
            if let Some(handle) = t_guard.take() {
                handle.abort();
            }
            Ok(())
        })
    }

    fn __aenter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let ret = self.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move { Ok(ret) })
    }

    #[pyo3(signature = (_exc_type=None, _exc_val=None, _exc_tb=None))]
    fn __aexit__<'py>(
        &self,
        py: Python<'py>,
        _exc_type: Option<&Bound<'py, PyAny>>,
        _exc_val: Option<&Bound<'py, PyAny>>,
        _exc_tb: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.close(py)
    }

    fn __repr__(&self) -> String {
        "<gramrs.browser.Browser>".to_string()
    }
}

// ─── Submodule Registration ──────────────────────────────────────────────────

pub fn register_browser_submodule(py: Python<'_>, parent: &Bound<'_, PyModule>) -> PyResult<()> {
    let sub = PyModule::new(py, "browser")?;
    sub.add("BrowserError", py.get_type::<BrowserError>())?;
    sub.add_class::<Browser>()?;
    sub.add_class::<Page>()?;
    sub.add_class::<Element>()?;
    parent.add_submodule(&sub)?;
    Ok(())
}
