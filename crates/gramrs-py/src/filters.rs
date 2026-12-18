use gramrs_mtproto::FilterExpr;
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

/// Global registry for Python custom filter callables and compiled `re.Pattern` objects.
/// Native filters evaluate 100% off-GIL in Rust; Python callables are only invoked if reached.
pub enum CustomFilterEntry {
    Regex(Py<PyAny>),
    Callable(Py<PyAny>),
}

static NEXT_CUSTOM_ID: AtomicU64 = AtomicU64::new(1);
static CUSTOM_REGISTRY: LazyLock<Mutex<HashMap<u64, CustomFilterEntry>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn register_custom(entry: CustomFilterEntry) -> u64 {
    let id = NEXT_CUSTOM_ID.fetch_add(1, Ordering::Relaxed);
    CUSTOM_REGISTRY
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id, entry);
    id
}

/// Evaluates a registered Python regex or custom callable filter against a Python event object.
/// For regex matches, sets `event.matches = list(pattern.finditer(text))` when matched.
pub fn eval_custom_filter(
    py: Python<'_>,
    id: u64,
    client_obj: &Bound<'_, PyAny>,
    event_obj: &Bound<'_, PyAny>,
    text_for_regex: &str,
) -> PyResult<bool> {
    let kind_and_obj = {
        let guard = CUSTOM_REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
        guard.get(&id).map(|entry| match entry {
            CustomFilterEntry::Regex(pat) => (true, pat.clone_ref(py)),
            CustomFilterEntry::Callable(cb) => (false, cb.clone_ref(py)),
        })
    };
    let Some((is_regex, obj)) = kind_and_obj else {
        return Ok(false);
    };

    if is_regex {
        let pat = obj.bind(py);
        let iter = pat.call_method1("finditer", (text_for_regex,))?;
        let list = pyo3::types::PyList::empty(py);
        for item in iter.try_iter()? {
            list.append(item?)?;
        }
        if list.is_empty() {
            Ok(false)
        } else {
            let _ = event_obj.setattr("matches", list);
            Ok(true)
        }
    } else {
        let cb = obj.bind(py);
        let res = match cb.call1((client_obj, event_obj)) {
            Ok(v) => v,
            Err(_) => cb.call1((event_obj,))?,
        };
        res.is_truthy()
    }
}

/// Rust-native composable filter object supporting `&`, `|`, and `~`.
#[pyclass(from_py_object)]
#[derive(Clone, Debug)]
pub struct Filter {
    pub expr: FilterExpr,
    pub name: String,
}

impl Filter {
    pub fn new_native(expr: FilterExpr, name: &str) -> Self {
        Self {
            expr,
            name: name.to_string(),
        }
    }
}

#[pymethods]
impl Filter {
    fn __and__(&self, other: &Filter) -> Filter {
        Filter {
            expr: FilterExpr::and(self.expr.clone(), other.expr.clone()),
            name: format!("({} & {})", self.name, other.name),
        }
    }

    fn __or__(&self, other: &Filter) -> Filter {
        Filter {
            expr: FilterExpr::or(self.expr.clone(), other.expr.clone()),
            name: format!("({} | {})", self.name, other.name),
        }
    }

    fn __invert__(&self) -> Filter {
        Filter {
            expr: FilterExpr::invert(self.expr.clone()),
            name: format!("~{}", self.name),
        }
    }

    fn __repr__(&self) -> String {
        format!("Filter({})", self.name)
    }
}

#[pyfunction]
#[pyo3(signature = (commands, prefixes=None, case_sensitive=false))]
pub fn command(
    commands: &Bound<'_, PyAny>,
    prefixes: Option<&Bound<'_, PyAny>>,
    case_sensitive: bool,
) -> PyResult<Filter> {
    let raw_cmds: Vec<String> = if let Ok(s) = commands.extract::<String>() {
        vec![s]
    } else if let Ok(v) = commands.extract::<Vec<String>>() {
        v
    } else {
        return Err(PyTypeError::new_err(
            "commands must be a str or list[str]",
        ));
    };

    let cmd_set: HashSet<String> = raw_cmds
        .into_iter()
        .map(|c| {
            let trimmed = c.trim_start_matches('/');
            if case_sensitive {
                trimmed.to_string()
            } else {
                trimmed.to_ascii_lowercase()
            }
        })
        .collect();

    let pref_vec: Vec<String> = match prefixes {
        None => vec!["/".to_string()],
        Some(p) => {
            if let Ok(s) = p.extract::<String>() {
                vec![s]
            } else if let Ok(v) = p.extract::<Vec<String>>() {
                v
            } else {
                return Err(PyTypeError::new_err(
                    "prefixes must be a str or list[str]",
                ));
            }
        }
    };

    Ok(Filter::new_native(
        FilterExpr::Command {
            commands: cmd_set,
            prefixes: pref_vec,
            case_sensitive,
        },
        "command",
    ))
}

#[pyfunction]
#[pyo3(signature = (pattern, flags=0))]
pub fn regex(py: Python<'_>, pattern: &str, flags: i32) -> PyResult<Filter> {
    let re_mod = py.import("re")?;
    let compiled = re_mod.call_method1("compile", (pattern, flags))?;
    let id = register_custom(CustomFilterEntry::Regex(compiled.unbind()));
    Ok(Filter::new_native(
        FilterExpr::Custom(id),
        &format!("regex({pattern:?})"),
    ))
}

#[pyfunction]
pub fn chat(chats: &Bound<'_, PyAny>) -> PyResult<Filter> {
    let ids: HashSet<i64> = if let Ok(id) = chats.extract::<i64>() {
        HashSet::from([id])
    } else if let Ok(list) = chats.extract::<Vec<i64>>() {
        list.into_iter().collect()
    } else {
        return Err(PyTypeError::new_err("chat() expects an int or list[int]"));
    };
    Ok(Filter::new_native(FilterExpr::ChatIds(ids), "chat"))
}

#[pyfunction]
pub fn user(users: &Bound<'_, PyAny>) -> PyResult<Filter> {
    let ids: HashSet<i64> = if let Ok(id) = users.extract::<i64>() {
        HashSet::from([id])
    } else if let Ok(list) = users.extract::<Vec<i64>>() {
        list.into_iter().collect()
    } else {
        return Err(PyTypeError::new_err("user() expects an int or list[int]"));
    };
    Ok(Filter::new_native(FilterExpr::UserIds(ids), "user"))
}

#[pyfunction]
#[pyo3(signature = (data, prefix=false))]
pub fn callback_data(data: String, prefix: bool) -> Filter {
    if prefix {
        Filter::new_native(
            FilterExpr::CallbackDataPrefix(data),
            "callback_data_prefix",
        )
    } else {
        Filter::new_native(FilterExpr::CallbackDataExact(data), "callback_data")
    }
}

#[pyfunction]
#[pyo3(signature = (func, name="custom"))]
pub fn create(func: Py<PyAny>, name: &str) -> Filter {
    let id = register_custom(CustomFilterEntry::Callable(func));
    Filter::new_native(FilterExpr::Custom(id), name)
}

pub fn register_filters_submodule(py: Python<'_>, parent: &Bound<'_, PyModule>) -> PyResult<()> {
    let sub = PyModule::new(py, "filters")?;
    sub.add_class::<Filter>()?;

    // Singletons
    let singletons: &[(&str, FilterExpr)] = &[
        ("all", FilterExpr::All),
        ("me", FilterExpr::Me),
        ("incoming", FilterExpr::Incoming),
        ("outgoing", FilterExpr::Outgoing),
        ("text", FilterExpr::Text),
        ("caption", FilterExpr::Caption),
        ("media", FilterExpr::Media),
        ("photo", FilterExpr::MediaKind("photo".to_string())),
        ("video", FilterExpr::MediaKind("video".to_string())),
        ("document", FilterExpr::MediaKind("document".to_string())),
        ("audio", FilterExpr::MediaKind("audio".to_string())),
        ("voice", FilterExpr::MediaKind("voice".to_string())),
        ("video_note", FilterExpr::MediaKind("video_note".to_string())),
        ("animation", FilterExpr::MediaKind("animation".to_string())),
        ("sticker", FilterExpr::MediaKind("sticker".to_string())),
        ("poll", FilterExpr::MediaKind("poll".to_string())),
        ("dice", FilterExpr::MediaKind("dice".to_string())),
        ("location", FilterExpr::MediaKind("location".to_string())),
        ("contact", FilterExpr::MediaKind("contact".to_string())),
        ("private", FilterExpr::Private),
        ("group", FilterExpr::Group),
        ("channel", FilterExpr::Channel),
        ("forum", FilterExpr::Forum),
        ("topic", FilterExpr::Topic),
        ("reply", FilterExpr::Reply),
        ("forwarded", FilterExpr::Forwarded),
        ("mentioned", FilterExpr::Mentioned),
        ("service", FilterExpr::Service),
    ];
    for (name, expr) in singletons {
        sub.add(*name, Py::new(py, Filter::new_native(expr.clone(), name))?)?;
    }

    // Constructors
    sub.add_function(wrap_pyfunction!(command, &sub)?)?;
    sub.add_function(wrap_pyfunction!(regex, &sub)?)?;
    sub.add_function(wrap_pyfunction!(chat, &sub)?)?;
    sub.add_function(wrap_pyfunction!(user, &sub)?)?;
    sub.add_function(wrap_pyfunction!(callback_data, &sub)?)?;
    sub.add_function(wrap_pyfunction!(create, &sub)?)?;

    parent.add_submodule(&sub)?;
    Ok(())
}
