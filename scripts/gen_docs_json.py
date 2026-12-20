#!/usr/bin/env python3
"""Automatic API & TL Layer 222 documentation extractor for GramRs.

Parses:
  - `python/gramrs/gramrs.pyi` & `python/gramrs/*.py` (high-level Python API)
  - `crates/gramrs-py/src/*.rs` (Rust `///` doc comments)
  - `crates/gramrs-tl/tl/api.tl` (ALL Telegram Layer 222 TL constructors & functions)

Outputs:
  - `docs-site/src/data/api-docs.json`
  - `docs-site/src/data/tl-schema.json`
"""

from __future__ import annotations

import ast
import json
import re
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
PY_DIR = ROOT / "python" / "gramrs"
RS_DIR = ROOT / "crates" / "gramrs-py" / "src"
TL_FILE = ROOT / "crates" / "gramrs-tl" / "tl" / "api.tl"
OUT_API_FILE = ROOT / "docs-site" / "src" / "data" / "api-docs.json"
OUT_TL_FILE = ROOT / "docs-site" / "src" / "data" / "tl-schema.json"

ERROR_DOCS: dict[str, tuple[str, str]] = {
    "GramError": ("Exception", "Base exception for all GramRs errors."),
    "RPCError": ("GramError", "Base Telegram MTProto RPC error returned by Telegram servers."),
    "RpcError": ("RPCError", "Alias for RPCError."),
    "BadRequest": ("RPCError", "HTTP 400-class Telegram RPC error caused by invalid parameters or state."),
    "Unauthorized": ("RPCError", "HTTP 401-class error indicating missing, revoked, or invalid authorization."),
    "Forbidden": ("RPCError", "HTTP 403-class error indicating insufficient permissions for the requested action."),
    "NotFound": ("RPCError", "HTTP 404-class error when the requested Telegram resource does not exist."),
    "FloodWait": ("RPCError", "HTTP 420 rate-limit error; inspect `.value` / wait duration before retrying."),
    "MigrateError": ("RPCError", "HTTP 303 datacenter migration error (phone, file, network, or user migrate)."),
    "ServerError": ("RPCError", "HTTP 500-class internal Telegram server error; usually safe to retry."),
    "ConnectionError": ("GramError", "Raised when the MTProto transport cannot connect or drops unexpectedly."),
    "TimeoutError": ("GramError", "Raised when an RPC request or wait_for_message call exceeds its timeout."),
    "SessionLockedError": ("GramError", "Raised when another process already holds an exclusive lock on the SQLite session."),
    "SessionPasswordNeeded": ("Unauthorized", "Two-step verification (2FA) password is required to finish signing in."),
    "SessionRevoked": ("Unauthorized", "The authorization session was terminated from another device."),
    "AuthKeyUnregistered": ("Unauthorized", "The session auth key is no longer registered on Telegram."),
    "PhoneCodeInvalid": ("BadRequest", "The confirmation code entered during login is invalid."),
    "PhoneCodeExpired": ("BadRequest", "The login confirmation code has expired; request a new code."),
    "UsernameInvalid": ("BadRequest", "The provided username does not match Telegram formatting rules."),
    "UsernameNotOccupied": ("BadRequest", "No Telegram user, group, or channel owns the requested username."),
    "PeerIdInvalid": ("BadRequest", "The target chat or user peer ID is invalid or not yet cached."),
    "ChannelPrivate": ("BadRequest", "The channel or supergroup is private or the account was banned from it."),
    "ChatAdminRequired": ("Forbidden", "Administrator rights are required in this chat to perform the action."),
    "ChatWriteForbidden": ("Forbidden", "The account does not have permission to send messages in this chat."),
    "UserAdminInvalid": ("BadRequest", "Cannot modify or restrict the target administrator."),
    "UserIsBlocked": ("Forbidden", "The target user has blocked this account or bot."),
    "UserNotParticipant": ("BadRequest", "The target user is not a member of the specified chat."),
    "MessageIdInvalid": ("BadRequest", "The specified message ID does not exist or is inaccessible."),
    "MessageNotModified": ("BadRequest", "The edited message text and markup are identical to the existing content."),
    "MessageDeleteForbidden": ("Forbidden", "You do not have permission to delete the target message."),
    "FileReferenceExpired": ("BadRequest", "The media file reference has expired; refetch the parent message."),
    "StopPropagation": ("Exception", "Raise inside a handler to stop lower-priority handler groups from running."),
    "ContinuePropagation": ("Exception", "Raise inside a handler to explicitly continue running remaining handlers."),
    "StopTransmission": ("Exception", "Raise inside a download/upload progress callback to abort the transfer cleanly."),
}


def clean_doc(text: str) -> str:
    if not text:
        return ""
    text = re.sub(r"\s*/\s*Kurigram\b", "", text, flags=re.IGNORECASE)
    text = re.sub(r"\bKurigram\s*/\s*", "", text, flags=re.IGNORECASE)
    text = re.sub(r"\bKurigram\b", "Pyrogram", text, flags=re.IGNORECASE)
    return " ".join(text.split())


def sanitize_tree(obj: Any) -> Any:
    if isinstance(obj, str):
        return clean_doc(obj)
    if isinstance(obj, list):
        return [sanitize_tree(x) for x in obj]
    if isinstance(obj, dict):
        return {k: sanitize_tree(v) for k, v in obj.items()}
    return obj


def extract_rust_docs() -> dict[str, str]:
    """Extract `///` doc comments mapped to Rust fn / struct names."""
    docs: dict[str, str] = {}
    if not RS_DIR.exists():
        return docs

    fn_re = re.compile(r"^\s*(?:pub\s+)?(?:async\s+)?fn\s+([a-zA-Z0-9_]+)\s*\(")
    struct_re = re.compile(r"^\s*(?:pub\s+)?struct\s+([a-zA-Z0-9_]+)\b")
    py_name_re = re.compile(r'name\s*=\s*"([a-zA-Z0-9_]+)"')

    for rs_file in sorted(RS_DIR.glob("*.rs")):
        lines = rs_file.read_text(encoding="utf-8", errors="ignore").splitlines()
        doc_buf: list[str] = []
        alias_name: str | None = None

        for line in lines:
            stripped = line.strip()
            if stripped.startswith("///"):
                doc_buf.append(stripped[3:].strip())
            elif stripped.startswith("#["):
                m_alias = py_name_re.search(stripped)
                if m_alias:
                    alias_name = m_alias.group(1)
            else:
                m_fn = fn_re.match(line)
                m_st = struct_re.match(line)
                if (m_fn or m_st) and doc_buf:
                    name = alias_name or (m_fn or m_st).group(1)  # type: ignore[union-attr]
                    text = " ".join(doc_buf).strip()
                    if name and text and name not in docs:
                        docs[name] = text
                doc_buf = []
                alias_name = None
    return docs


def unparse_expr(node: ast.AST | None) -> str:
    if node is None:
        return "Any"
    try:
        return ast.unparse(node)
    except Exception:
        return "Any"


def parse_args(func: ast.FunctionDef | ast.AsyncFunctionDef) -> list[dict[str, Any]]:
    args_list: list[dict[str, Any]] = []
    a = func.args
    pos_args = list(a.posonlyargs) + list(a.args)
    defaults = [None] * (len(pos_args) - len(a.defaults)) + list(a.defaults)

    for arg, default in zip(pos_args, defaults):
        if arg.arg in ("self", "cls"):
            continue
        args_list.append({
            "name": arg.arg,
            "type": unparse_expr(arg.annotation),
            "default": None if default is None else unparse_expr(default),
            "required": default is None,
        })

    if a.vararg:
        args_list.append({
            "name": f"*{a.vararg.arg}",
            "type": unparse_expr(a.vararg.annotation),
            "default": None,
            "required": False,
        })

    for arg, default in zip(a.kwonlyargs, a.kw_defaults):
        args_list.append({
            "name": arg.arg,
            "type": unparse_expr(arg.annotation),
            "default": None if default is None else unparse_expr(default),
            "required": default is None,
        })

    if a.kwarg:
        args_list.append({
            "name": f"**{a.kwarg.arg}",
            "type": unparse_expr(a.kwarg.annotation),
            "default": None,
            "required": False,
        })

    return args_list


def format_signature(name: str, is_async: bool, params: list[dict[str, Any]], ret: str) -> str:
    parts = []
    for p in params:
        s = p["name"]
        if p["type"] and p["type"] != "Any":
            s += f": {p['type']}"
        if p["default"] is not None:
            s += f" = {p['default']}"
        parts.append(s)
    prefix = "async def " if is_async else "def "
    return f"{prefix}{name}({', '.join(parts)}) -> {ret}"


def categorize_method(name: str) -> str:
    if name.startswith("on_") or name in ("add_handler", "remove_handler", "register_handler", "stop_propagation", "continue_propagation"):
        return "Handlers & Lifecycle"
    if name in ("start", "stop", "run", "restart", "connect", "disconnect", "log_out", "export_session_string", "sign_in", "sign_up", "send_code", "check_password", "qr_login", "set_inactive_session_ttl", "get_active_sessions", "reset_session", "reset_sessions", "invoke", "invoke_raw", "recover_gaps"):
        return "Auth & Lifecycle"
    if any(k in name for k in ("story", "stories", "boost", "gift", "star", "paid_media", "checklist", "business", "quick_repl", "effect", "birthday", "emoji_status", "personal_channel", "transcribe")):
        return "Layer 222 & Modern Features"
    if any(k in name for k in ("invoice", "payment", "checkout", "shipping", "callback", "inline", "bot_command", "menu_button", "game", "web_app", "answer_")):
        return "Bots, Inline & Payments"
    if any(k in name for k in ("photo", "video", "audio", "voice", "document", "animation", "sticker", "media", "download", "upload", "stream", "file", "stop_transmission", "save_file", "location", "venue", "contact", "dice", "poll")):
        return "Media & Transfers"
    if any(k in name for k in ("chat", "channel", "forum", "topic", "member", "ban", "unban", "kick", "mute", "restrict", "promote", "invite", "join", "leave", "dialog", "folder", "admin", "archive", "unarchive", "slow_mode", "permissions", "privileges", "linked", "discussion", "history")):
        return "Chats, Channels & Forums"
    if any(k in name for k in ("user", "me", "profile", "contact", "block", "unblock", "privacy", "username", "bio", "common_chats", "peer", "resolve")):
        return "Users & Account"
    if any(k in name for k in ("message", "send_", "edit_", "delete_", "forward", "copy_", "pin", "unpin", "reaction", "read_", "search", "view", "draft", "schedule", "ask", "wait_for", "conversation", "listen", "reply")):
        return "Messaging & Formatting"
    return "Utilities & Misc"


def make_example(name: str, is_async: bool, params: list[dict[str, Any]]) -> str:
    if name.startswith("on_"):
        return f"@app.{name}()\nasync def handler(client, update):\n    print(update)"
    sample_args = []
    for p in params[:3]:
        if p["name"].startswith("*"):
            continue
        if not p["required"] and len(sample_args) >= 2:
            break
        pname = p["name"]
        ptype = p["type"]
        if "chat" in pname or "peer" in pname:
            val = '"me"'
        elif "user" in pname:
            val = "123456789"
        elif "text" in pname or "caption" in pname or "query" in pname:
            val = '"Hello from GramRs!"'
        elif "path" in pname or "file" in pname:
            val = '"file.png"'
        elif "int" in ptype:
            val = "1"
        elif "bool" in ptype:
            val = "True"
        elif "list" in ptype:
            val = "[]"
        elif "bytes" in ptype:
            val = 'b"payload"'
        else:
            val = '"..."'
        sample_args.append(f"{pname}={val}" if not p["required"] else val)

    call = f"app.{name}({', '.join(sample_args)})"
    if is_async:
        return f"result = await {call}"
    return f"result = {call}"


def auto_description(name: str, category: str) -> str:
    words = name.replace("_", " ").strip()
    if name.startswith("on_"):
        event = words[3:]
        return f"Decorator to register a handler for {event} events."
    if name.startswith("get_"):
        return f"Fetch {words[4:]} from Telegram."
    if name.startswith("send_"):
        return f"Send {words[5:]} to a chat or user."
    if name.startswith("edit_"):
        return f"Edit {words[5:]}."
    if name.startswith("delete_"):
        return f"Delete {words[7:]}."
    if name.startswith("set_"):
        return f"Update or configure {words[4:]}."
    if name.startswith("create_"):
        return f"Create {words[7:]}."
    return f"{words.capitalize()} ({category})."


def parse_tl_schema() -> dict[str, Any]:
    """Parse ALL Telegram Layer 222 constructors and functions from api.tl."""
    constructors: list[dict[str, Any]] = []
    functions: list[dict[str, Any]] = []
    layer = 222

    if not TL_FILE.exists():
        return {
            "layer": layer,
            "constructor_namespaces": [],
            "function_namespaces": [],
            "constructors": [],
            "functions": [],
        }

    section = "types"
    line_re = re.compile(r"^([a-zA-Z0-9_.]+)#([0-9a-fA-F]+)(?:\s+(.*?))?\s*=\s*([^;]+);\s*$")
    layer_re = re.compile(r"//\s*LAYER\s+(\d+)", re.IGNORECASE)

    for raw_line in TL_FILE.read_text(encoding="utf-8", errors="ignore").splitlines():
        line = raw_line.strip()
        if not line:
            continue
        m_layer = layer_re.match(line)
        if m_layer:
            layer = int(m_layer.group(1))
            continue
        if line.startswith("//"):
            continue
        if line == "---functions---":
            section = "functions"
            continue
        if line == "---types---":
            section = "types"
            continue

        m = line_re.match(line)
        if not m:
            continue

        full_name, hex_id, params_raw, ret_type = m.groups()
        hex_norm = f"0x{hex_id.lower().zfill(8)}"
        namespace = full_name.split(".", 1)[0] if "." in full_name else "core"
        short_name = full_name.split(".", 1)[1] if "." in full_name else full_name

        params: list[dict[str, Any]] = []
        if params_raw:
            # Remove generic type parameter blocks like {X:Type}
            cleaned_params = re.sub(r"\{[^}]+\}", "", params_raw).strip()
            for token in cleaned_params.split():
                if ":" not in token:
                    continue
                pname, ptype = token.split(":", 1)
                if ptype == "#":
                    # Bitmask flags field
                    params.append({
                        "name": pname,
                        "type": "#",
                        "optional": False,
                        "flag": None,
                    })
                    continue
                m_flag = re.match(r"^(flags\d*\.\d+)\?(.+)$", ptype)
                if m_flag:
                    params.append({
                        "name": pname,
                        "type": m_flag.group(2),
                        "optional": True,
                        "flag": m_flag.group(1),
                    })
                else:
                    params.append({
                        "name": pname,
                        "type": ptype,
                        "optional": False,
                        "flag": None,
                    })

        entry = {
            "id": hex_norm,
            "name": full_name,
            "short": short_name,
            "ns": namespace,
            "ret": ret_type.strip(),
            "params": params,
            "raw": line,
        }
        if section == "functions":
            functions.append(entry)
        else:
            constructors.append(entry)

    fn_ns = sorted({x["ns"] for x in functions}, key=lambda n: ("" if n == "core" else n))
    ct_ns = sorted({x["ns"] for x in constructors}, key=lambda n: ("" if n == "core" else n))

    return {
        "layer": layer,
        "function_namespaces": fn_ns,
        "constructor_namespaces": ct_ns,
        "functions": sorted(functions, key=lambda x: (x["ns"], x["short"])),
        "constructors": sorted(constructors, key=lambda x: (x["ns"], x["short"])),
    }


def parse_pyi_and_init(rust_docs: dict[str, str], tl_data: dict[str, Any]) -> dict[str, Any]:
    pyi_tree = ast.parse((PY_DIR / "gramrs.pyi").read_text(encoding="utf-8"))
    init_tree = ast.parse((PY_DIR / "__init__.py").read_text(encoding="utf-8"))

    client_methods: dict[str, dict[str, Any]] = {}
    types_list: list[dict[str, Any]] = []
    top_functions: list[dict[str, Any]] = []

    def process_client_class(cls_node: ast.ClassDef, source: str) -> None:
        for item in cls_node.body:
            if isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef)):
                if item.name.startswith("_"):
                    continue
                is_async = isinstance(item, ast.AsyncFunctionDef)
                params = parse_args(item)
                ret = unparse_expr(item.returns)
                doc = ast.get_docstring(item) or rust_docs.get(item.name) or ""
                cat = categorize_method(item.name)
                if not doc:
                    doc = auto_description(item.name, cat)
                entry = {
                    "name": item.name,
                    "category": cat,
                    "is_async": is_async,
                    "signature": format_signature(item.name, is_async, params, ret),
                    "params": params,
                    "returns": ret,
                    "doc": doc,
                    "example": make_example(item.name, is_async, params),
                    "source": source,
                }
                if item.name not in client_methods or source == "python":
                    client_methods[item.name] = entry

    for node in pyi_tree.body:
        if isinstance(node, ast.ClassDef):
            if node.name == "Client":
                process_client_class(node, "rust")
                continue
            if node.name.startswith("_"):
                continue
            fields: list[dict[str, str]] = []
            methods: list[dict[str, Any]] = []
            for item in node.body:
                if isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name):
                    fname = item.target.id
                    if node.name == "Chat" and fname == "kind":
                        fname = "type"
                    fields.append({"name": fname, "type": unparse_expr(item.annotation)})
                elif isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef)) and not item.name.startswith("_"):
                    is_async = isinstance(item, ast.AsyncFunctionDef)
                    params = parse_args(item)
                    ret = unparse_expr(item.returns)
                    methods.append({
                        "name": item.name,
                        "is_async": is_async,
                        "signature": format_signature(item.name, is_async, params, ret),
                        "doc": ast.get_docstring(item) or rust_docs.get(item.name) or "",
                    })
            types_list.append({
                "name": node.name,
                "doc": ast.get_docstring(node) or rust_docs.get(node.name) or f"Telegram {node.name} object.",
                "fields": fields,
                "methods": methods,
            })
        elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and not node.name.startswith("_"):
            is_async = isinstance(node, ast.AsyncFunctionDef)
            params = parse_args(node)
            ret = unparse_expr(node.returns)
            top_functions.append({
                "name": node.name,
                "is_async": is_async,
                "signature": format_signature(node.name, is_async, params, ret),
                "params": params,
                "returns": ret,
                "doc": ast.get_docstring(node) or rust_docs.get(node.name) or auto_description(node.name, "Top-level Helper"),
            })

    for node in init_tree.body:
        if isinstance(node, ast.ClassDef) and node.name == "Client":
            process_client_class(node, "python")
        elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and node.name in ("idle", "compose"):
            is_async = isinstance(node, ast.AsyncFunctionDef)
            params = parse_args(node)
            ret = unparse_expr(node.returns)
            top_functions.append({
                "name": node.name,
                "is_async": is_async,
                "signature": format_signature(node.name, is_async, params, ret),
                "params": params,
                "returns": ret,
                "doc": ast.get_docstring(node) or "",
            })

    # Parse handlers.py
    handlers_list: list[dict[str, str]] = []
    h_tree = ast.parse((PY_DIR / "handlers.py").read_text(encoding="utf-8"))
    for node in h_tree.body:
        if isinstance(node, ast.ClassDef) and not node.name.startswith("_"):
            handlers_list.append({
                "name": node.name,
                "doc": ast.get_docstring(node) or f"Handler class for {node.name.replace('Handler', '')} updates.",
            })

    # Parse filters.py
    filters_list: list[dict[str, str]] = []
    f_tree = ast.parse((PY_DIR / "filters.py").read_text(encoding="utf-8"))
    for node in f_tree.body:
        if isinstance(node, ast.Assign):
            for t in node.targets:
                if isinstance(t, ast.Name) and not t.id.startswith("_"):
                    filters_list.append({"name": t.id, "kind": "built-in", "signature": f"filters.{t.id}"})
        elif isinstance(node, ast.FunctionDef) and not node.name.startswith("_"):
            params = parse_args(node)
            filters_list.append({
                "name": node.name,
                "kind": "factory",
                "signature": format_signature(f"filters.{node.name}", False, params, "Filter"),
                "doc": ast.get_docstring(node) or "",
            })

    # Parse enums.py
    enums_list: list[dict[str, Any]] = []
    e_tree = ast.parse((PY_DIR / "enums.py").read_text(encoding="utf-8"))
    for node in e_tree.body:
        if isinstance(node, ast.ClassDef) and not node.name.startswith("_"):
            members = []
            for item in node.body:
                if isinstance(item, ast.Assign):
                    for t in item.targets:
                        if isinstance(t, ast.Name) and not t.id.startswith("_"):
                            members.append({"name": t.id, "value": unparse_expr(item.value)})
            if members:
                enums_list.append({"name": node.name, "members": members})

    # Parse errors.py
    errors_seen: set[str] = set()
    errors_list: list[dict[str, str]] = []
    err_tree = ast.parse((PY_DIR / "errors.py").read_text(encoding="utf-8"))
    for node in err_tree.body:
        if isinstance(node, ast.ClassDef) and not node.name.startswith("_"):
            bases = ", ".join(unparse_expr(b) for b in node.bases)
            default_base, default_doc = ERROR_DOCS.get(node.name, ("GramError", f"Telegram {node.name} exception."))
            errors_list.append({
                "name": node.name,
                "base": bases or default_base,
                "doc": ast.get_docstring(node) or rust_docs.get(node.name) or default_doc,
            })
            errors_seen.add(node.name)
        elif isinstance(node, ast.Assign):
            for t in node.targets:
                if isinstance(t, ast.Name) and not t.id.startswith("_") and t.id != "__all__" and t.id not in errors_seen:
                    default_base, default_doc = ERROR_DOCS.get(t.id, ("GramError", f"Telegram {t.id} exception."))
                    errors_list.append({
                        "name": t.id,
                        "base": default_base,
                        "doc": rust_docs.get(t.id) or default_doc,
                    })
                    errors_seen.add(t.id)

    category_order = [
        "Auth & Lifecycle",
        "Handlers & Lifecycle",
        "Messaging & Formatting",
        "Media & Transfers",
        "Chats, Channels & Forums",
        "Users & Account",
        "Bots, Inline & Payments",
        "Layer 222 & Modern Features",
        "Utilities & Misc",
    ]
    sorted_methods = sorted(
        client_methods.values(),
        key=lambda m: (category_order.index(m["category"]) if m["category"] in category_order else 99, m["name"]),
    )

    db_data = parse_submodule_pyi("db.pyi")
    http_data = parse_submodule_pyi("http.pyi")
    crypto_data = parse_submodule_pyi("crypto.pyi")
    browser_data = parse_submodule_pyi("browser.pyi")
    return {
        "meta": {
            "name": "GramRs",
            "version": read_crate_version(),
            "layer": tl_data["layer"],
            "repo": "https://github.com/valhalla803/gramrs",
            "pypi": "https://pypi.org/project/gramrs/",
            "counts": {
                "methods": len(sorted_methods),
                "types": len(types_list),
                "handlers": len(handlers_list),
                "filters": len(filters_list),
                "enums": len(enums_list),
                "errors": len(errors_list),
                "functions": len(top_functions),
                "tl_functions": len(tl_data["functions"]),
                "tl_constructors": len(tl_data["constructors"]),
                "db": sum(len(c["methods"]) + len(c["properties"]) + 1 for c in db_data["classes"]) + len(db_data["functions"]),
                "http": sum(len(c["methods"]) + len(c["properties"]) + 1 for c in http_data["classes"]) + len(http_data["functions"]),
                "crypto": sum(len(c["methods"]) + len(c["properties"]) + 1 for c in crypto_data["classes"]) + len(crypto_data["functions"]),
            },
        },
        "categories": category_order,
        "methods": sorted_methods,
        "types": sorted(types_list, key=lambda x: x["name"]),
        "functions": sorted(top_functions, key=lambda x: x["name"]),
        "handlers": handlers_list,
        "filters": filters_list,
        "enums": enums_list,
        "errors": errors_list,
        "db": db_data,
        "http": http_data,
        "crypto": crypto_data,
        "browser": browser_data,
    }



def parse_submodule_pyi(filename: str) -> dict:
    pyi_path = ROOT / "python" / "gramrs" / filename
    if not pyi_path.exists():
        return {"classes": [], "functions": []}
    tree = ast.parse(pyi_path.read_text(encoding="utf-8"))
    classes = []
    functions = []

    for node in tree.body:
        if isinstance(node, ast.ClassDef):
            base = ast.unparse(node.bases[0]) if node.bases else ""
            doc = clean_doc(ast.get_docstring(node) or "")
            props = []
            methods = []
            for item in node.body:
                if isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef)):
                    is_prop = any(
                        isinstance(d, ast.Name) and d.id == "property"
                        for d in item.decorator_list
                    )
                    is_static = any(
                        isinstance(d, ast.Name) and d.id == "staticmethod"
                        for d in item.decorator_list
                    )
                    ret = ast.unparse(item.returns) if item.returns else "Any"
                    if is_prop:
                        props.append({"name": item.name, "type": ret})
                    else:
                        args_str = ast.unparse(item.args)
                        prefix = "@staticmethod " if is_static else ""
                        async_pfx = "async " if isinstance(item, ast.AsyncFunctionDef) else ""
                        sig = f"{prefix}{async_pfx}def {item.name}({args_str}) -> {ret}"
                        methods.append({
                            "name": item.name,
                            "signature": sig,
                            "returns": ret,
                            "doc": clean_doc(ast.get_docstring(item) or ""),
                            "is_static": is_static,
                        })
            classes.append({
                "name": node.name,
                "base": base,
                "doc": doc,
                "properties": props,
                "methods": methods,
            })
        elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            args_str = ast.unparse(node.args)
            ret = ast.unparse(node.returns) if node.returns else "Any"
            functions.append({
                "name": node.name,
                "is_async": isinstance(node, ast.AsyncFunctionDef) or ret.startswith("Awaitable["),
                "signature": f"{'async ' if isinstance(node, ast.AsyncFunctionDef) else ''}def {node.name}({args_str}) -> {ret}",
                "params": [],
                "returns": ret,
                "doc": clean_doc(ast.get_docstring(node) or ""),
            })
    return {"classes": classes, "functions": functions}


def read_crate_version() -> str:
    cargo = ROOT / "crates" / "gramrs-py" / "Cargo.toml"
    if cargo.exists():
        m = re.search(r'^version\s*=\s*"([^"]+)"', cargo.read_text(encoding="utf-8"), re.M)
        if m:
            return m.group(1)
    return "0.3.0"


def main() -> None:
    rust_docs = extract_rust_docs()
    tl_data = parse_tl_schema()
    api_data = sanitize_tree(parse_pyi_and_init(rust_docs, tl_data))
    OUT_API_FILE.parent.mkdir(parents=True, exist_ok=True)
    OUT_API_FILE.write_text(json.dumps(api_data, indent=2, ensure_ascii=False), encoding="utf-8")
    OUT_TL_FILE.write_text(json.dumps(tl_data, separators=(",", ":"), ensure_ascii=False), encoding="utf-8")
    c = api_data["meta"]["counts"]
    print(
        f"Generated docs JSON (Layer {api_data['meta']['layer']}) | "
        f"{c['methods']} methods, {c['types']} types, {c['handlers']} handlers, "
        f"{c['filters']} filters, {c['enums']} enums, {c['errors']} errors | "
        f"TL Raw: {c['tl_functions']} functions + {c['tl_constructors']} constructors"
    )


if __name__ == "__main__":
    main()
