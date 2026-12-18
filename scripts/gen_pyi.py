#!/usr/bin/env python3
"""Generate complete Layer 222 `.pyi` type stubs for `app.api` from `crates/gramrs-tl/tl/api.tl`.

Produces `python/gramrs/_tl_api.pyi` with full static typing and IDE autocomplete for:
  - All 754 Telegram Layer 222 RPC functions (`app.api.<namespace>.<method>(...)`)
  - All 1,537 Telegram Layer 222 TL constructors (`app.api.types.<name>(...)`)
  - `TlObject`, `ApiRoot`, and every namespace class
"""

from __future__ import annotations

import ast
import keyword
import re
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TL_FILE = ROOT / "crates" / "gramrs-tl" / "tl" / "api.tl"
OUT_PYI = ROOT / "python" / "gramrs" / "_tl_api.pyi"

PEER_TYPES = {"InputPeer", "InputUser", "InputChannel"}
SKIP_BUILTINS = {"vector", "true", "boolFalse", "boolTrue"}


def to_snake(s: str) -> str:
    out: list[str] = []
    for i, c in enumerate(s):
        if c.isupper():
            if i > 0:
                prev = s[i - 1]
                next_lower = i + 1 < len(s) and s[i + 1].islower()
                if prev.islower() or prev.isdigit() or (prev.isupper() and next_lower):
                    out.append("_")
            out.append(c.lower())
        else:
            out.append(c)
    return "".join(out)


def to_pascal(s: str) -> str:
    return "".join(part.capitalize() for part in re.split(r"[_\-.]+", s) if part)


def map_tl_param_type(tl_ty: str) -> str:
    if tl_ty.startswith("Vector<") and tl_ty.endswith(">"):
        inner = map_tl_param_type(tl_ty[7:-1])
        return f"list[{inner}]"
    if tl_ty in PEER_TYPES:
        return "PeerLike"
    if tl_ty in ("int", "long"):
        return "int"
    if tl_ty == "double":
        return "float"
    if tl_ty in ("Bool", "true"):
        return "bool"
    if tl_ty == "string":
        return "str"
    if tl_ty in ("bytes", "int128", "int256"):
        return "bytes"
    if tl_ty == "!X":
        return "TlObject | bytes"
    return "TlLike"


def map_tl_return_type(tl_ty: str) -> str:
    if tl_ty.startswith("Vector<") and tl_ty.endswith(">"):
        inner = map_tl_return_type(tl_ty[7:-1])
        return f"list[{inner}]"
    if tl_ty in ("int", "long"):
        return "int"
    if tl_ty == "double":
        return "float"
    if tl_ty in ("Bool", "true"):
        return "bool"
    if tl_ty == "string":
        return "str"
    if tl_ty in ("bytes", "int128", "int256"):
        return "bytes"
    if tl_ty in ("X", "!X"):
        return "Any"
    return "TlObject"


def parse_tl() -> tuple[int, list[dict], list[dict]]:
    layer = 222
    in_functions = False
    constructors: list[dict] = []
    functions: list[dict] = []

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
            in_functions = True
            continue
        if line == "---types---":
            in_functions = False
            continue

        m = line_re.match(line)
        if not m:
            continue

        full_name, hex_id, params_raw, ret_type = m.groups()
        if full_name in SKIP_BUILTINS:
            continue

        if "." in full_name:
            ns, short = full_name.split(".", 1)
        else:
            ns, short = "core", full_name

        snake = to_snake(short)
        params: list[dict] = []
        if params_raw:
            cleaned = re.sub(r"\{[^}]+\}", "", params_raw).strip()
            for tok in cleaned.split():
                if ":" not in tok:
                    continue
                pname, pty = tok.split(":", 1)
                if pty == "#":
                    continue
                m_flag = re.match(r"^flags\d*\.\d+\?(.+)$", pty)
                if m_flag:
                    params.append({
                        "name": pname,
                        "ty": m_flag.group(1),
                        "optional": True,
                    })
                else:
                    params.append({
                        "name": pname,
                        "ty": pty,
                        "optional": False,
                    })

        entry = {
            "id": f"0x{hex_id.lower().zfill(8)}",
            "name": full_name,
            "ns": ns,
            "short": short,
            "snake": snake,
            "ret": ret_type.strip(),
            "params": params,
        }
        if in_functions:
            functions.append(entry)
        else:
            constructors.append(entry)

    return layer, constructors, functions


def format_method_sig(
    method_name: str,
    params: list[dict],
    ret_py: str,
    is_async: bool,
    doc: str,
) -> list[str]:
    safe_name = method_name
    if keyword.iskeyword(safe_name) or not safe_name.isidentifier():
        return []

    has_kw_conflict = any(keyword.iskeyword(p["name"]) or not p["name"].isidentifier() for p in params)
    seen: set[str] = set()
    arg_parts: list[str] = ["self"]

    if has_kw_conflict:
        arg_parts.append("**kwargs: Any")
    elif params:
        arg_parts.append("*")
        # Required parameters first (optional & random_id after)
        req = [p for p in params if not p["optional"] and not (p["name"] == "random_id" and p["ty"] == "long")]
        opt = [p for p in params if p["optional"] or (p["name"] == "random_id" and p["ty"] == "long")]
        for p in req + opt:
            pname = p["name"]
            if pname in seen:
                continue
            seen.add(pname)
            py_ty = map_tl_param_type(p["ty"])
            if p["optional"] and p["ty"] == "true":
                arg_parts.append(f"{pname}: bool = False")
            elif p["optional"] or (pname == "random_id" and p["ty"] == "long"):
                arg_parts.append(f"{pname}: {py_ty} | None = None")
            else:
                arg_parts.append(f"{pname}: {py_ty}")

    prefix = "async def" if is_async else "def"
    sig = f"    {prefix} {safe_name}({', '.join(arg_parts)}) -> {ret_py}:"
    return [sig, f'        """{doc}"""', "        ..."]


def generate_pyi() -> None:
    layer, constructors, functions = parse_tl()

    fn_by_ns: dict[str, list[dict]] = defaultdict(list)
    for f in functions:
        fn_by_ns[f["ns"]].append(f)

    ct_by_ns: dict[str, list[dict]] = defaultdict(list)
    for c in constructors:
        ct_by_ns[c["ns"]].append(c)

    lines: list[str] = [
        f'"""Auto-generated Layer {layer} type stubs for `Client.api` (`app.api.<namespace>.<method>`)."""',
        "",
        "from __future__ import annotations",
        "",
        "from typing import Any, TypeAlias",
        "",
        "TlLike: TypeAlias = TlObject | dict[str, Any]",
        "PeerLike: TypeAlias = int | str | TlObject | dict[str, Any]",
        "",
        "class TlObject:",
        '    """High-level Rust-backed Telegram TL object with attribute and dict access."""',
        "    @property",
        "    def _type(self) -> str: ...",
        "    @property",
        "    def _id(self) -> str: ...",
        "    def to_dict(self) -> dict[str, Any]: ...",
        "    def __getattr__(self, name: str) -> Any: ...",
        "    def __getitem__(self, key: str) -> Any: ...",
        "    def __dir__(self) -> list[str]: ...",
        "",
    ]

    # 1. Constructor namespace classes (`TlTypes_<ns>`)
    ct_ns_sorted = sorted(ct_by_ns.keys())
    for ns in ct_ns_sorted:
        if ns == "core":
            continue
        cls_name = f"Tl{to_pascal(ns)}Types"
        lines.append(f"class {cls_name}:")
        lines.append(f'    """Layer {layer} `{ns}.*` TL constructors."""')
        emitted: set[str] = set()
        for c in sorted(ct_by_ns[ns], key=lambda x: x["snake"]):
            if c["snake"] in emitted:
                continue
            emitted.add(c["snake"])
            doc = f"Layer {layer} `{c['name']}` ({c['id']}) = `{c['ret']}`."
            lines.extend(format_method_sig(c["snake"], c["params"], "TlObject", False, doc))
        lines.append("")

    # 2. Root `TlTypes` (`app.api.types`)
    lines.append("class TlTypes:")
    lines.append(f'    """All {len(constructors)} Layer {layer} TL constructors (`app.api.types.<name>`)."""')
    for ns in ct_ns_sorted:
        if ns == "core":
            continue
        if not keyword.iskeyword(ns):
            lines.append(f"    {ns}: Tl{to_pascal(ns)}Types")
    emitted_core_ct: set[str] = set()
    for c in sorted(ct_by_ns.get("core", []), key=lambda x: x["snake"]):
        if c["snake"] in emitted_core_ct:
            continue
        emitted_core_ct.add(c["snake"])
        doc = f"Layer {layer} `{c['name']}` ({c['id']}) = `{c['ret']}`."
        lines.extend(format_method_sig(c["snake"], c["params"], "TlObject", False, doc))
    lines.append("    def __getattr__(self, name: str) -> Any: ...")
    lines.append("")

    # 3. Function namespace classes (`AccountApi`, `MessagesApi`, ...)
    fn_ns_sorted = sorted(fn_by_ns.keys())
    for ns in fn_ns_sorted:
        cls_name = f"{to_pascal(ns)}Api"
        lines.append(f"class {cls_name}:")
        lines.append(f'    """Layer {layer} `{ns}.*` RPC methods ({len(fn_by_ns[ns])} methods)."""')
        emitted_fn: set[str] = set()
        for f in sorted(fn_by_ns[ns], key=lambda x: x["snake"]):
            if f["snake"] in emitted_fn:
                continue
            emitted_fn.add(f["snake"])
            ret_py = map_tl_return_type(f["ret"])
            doc = f"Layer {layer} `{f['name']}` ({f['id']}) -> `{f['ret']}`."
            lines.extend(format_method_sig(f["snake"], f["params"], ret_py, True, doc))
        lines.append("    def __getattr__(self, name: str) -> Any: ...")
        lines.append("")

    # 4. Root `ApiRoot` (`app.api`)
    lines.append("class ApiRoot:")
    lines.append(f'    """Full Layer {layer} Rust-native API root ({len(functions)} RPC functions, {len(constructors)} constructors)."""')
    lines.append("    @property")
    lines.append("    def layer(self) -> int: ...")
    lines.append("    @property")
    lines.append("    def types(self) -> TlTypes: ...")
    for ns in fn_ns_sorted:
        if not keyword.iskeyword(ns):
            lines.append(f"    {ns}: {to_pascal(ns)}Api")
    emitted_root_fn: set[str] = set()
    for f in sorted(fn_by_ns.get("core", []), key=lambda x: x["snake"]):
        if f["snake"] in emitted_root_fn:
            continue
        emitted_root_fn.add(f["snake"])
        ret_py = map_tl_return_type(f["ret"])
        doc = f"Layer {layer} `{f['name']}` ({f['id']}) -> `{f['ret']}`."
        lines.extend(format_method_sig(f["snake"], f["params"], ret_py, True, doc))
    lines.append("    def __getattr__(self, name: str) -> Any: ...")
    lines.append("")

    content = "\n".join(lines)
    # Validate syntax strictly with Python's AST parser
    ast.parse(content)
    OUT_PYI.write_text(content, encoding="utf-8")
    print(
        f"Generated {OUT_PYI.relative_to(ROOT)} ({len(lines)} lines) | "
        f"{len(functions)} RPC functions across {len(fn_ns_sorted)} namespaces + "
        f"{len(constructors)} TL constructors | AST valid!"
    )


if __name__ == "__main__":
    generate_pyi()
