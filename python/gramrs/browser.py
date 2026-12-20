"""Focused Pure-Rust Headless Chrome / Chromium CDP wrapper (`chromiumoxide`).

Supports:
- One-line launch: `async with await browser.launch() as b:`
- Automatic detection of Chrome, Chromium, Brave, and Edge across Linux/macOS/Windows
- Automatic environment-aware browser download (Chrome for Testing / chrome-headless-shell)
  via `gramrs.http` when no local browser is installed
- Seamless cookie + User-Agent handoff to `gramrs.http.Session`
"""

from __future__ import annotations

import os
import platform
import shutil
import stat
import sys
import zipfile
from pathlib import Path
from typing import Any

from . import gramrs as _ext
from . import http as _http

_browser = _ext.browser

BrowserError = _browser.BrowserError
Browser = _browser.Browser
Page = _browser.Page
Element = _browser.Element

_CFT_MANIFEST_URL = (
    "https://googlechromelabs.github.io/chrome-for-testing/"
    "last-known-good-versions-with-downloads.json"
)


def _cache_root() -> Path:
    if sys.platform == "win32":
        base = os.environ.get("LOCALAPPDATA")
        if base:
            return Path(base) / "gramrs" / "browsers"
    xdg = os.environ.get("XDG_CACHE_HOME")
    if xdg:
        return Path(xdg) / "gramrs" / "browsers"
    return Path.home() / ".cache" / "gramrs" / "browsers"


def _cft_platform() -> str | None:
    machine = platform.machine().lower()
    if sys.platform.startswith("linux"):
        if machine in ("x86_64", "amd64"):
            return "linux64"
        return None
    if sys.platform == "darwin":
        if machine in ("arm64", "aarch64"):
            return "mac-arm64"
        if machine in ("x86_64", "amd64"):
            return "mac-x64"
        return None
    if sys.platform == "win32":
        if machine in ("x86_64", "amd64"):
            return "win64"
        if machine in ("i386", "i686", "x86"):
            return "win32"
        return None
    return None


def _binary_candidates_in_dir(root: Path, kind: str) -> list[Path]:
    if sys.platform == "win32":
        names = ["chrome-headless-shell.exe", "chrome.exe"] if kind == "chrome-headless-shell" else ["chrome.exe"]
    elif sys.platform == "darwin":
        names = (
            ["chrome-headless-shell"]
            if kind == "chrome-headless-shell"
            else ["Google Chrome for Testing", "Chromium", "chrome"]
        )
    else:
        names = ["chrome-headless-shell", "chrome"] if kind == "chrome-headless-shell" else ["chrome"]

    found: list[Path] = []
    if not root.exists():
        return found
    for name in names:
        for p in root.rglob(name):
            if p.is_file():
                found.append(p)
    return found


def _find_cached_browser(kind: str | None = None) -> str | None:
    cache = _cache_root()
    if not cache.exists():
        return None
    kinds = [kind] if kind else ["chrome-headless-shell", "chrome"]
    for k in kinds:
        dirs = sorted(
            (d for d in cache.iterdir() if d.is_dir() and d.name.startswith(f"{k}-")),
            reverse=True,
        )
        for d in dirs:
            bins = _binary_candidates_in_dir(d, k)
            if bins:
                return str(bins[0])
    return None


def find_browser(*, prefer_cached: bool = False) -> str | None:
    """Returns the path to an installed Chrome, Chromium, Brave, Edge, or cached browser binary."""
    if prefer_cached:
        cached = _find_cached_browser()
        if cached:
            return cached

    env_bin = os.environ.get("GRAMRS_BROWSER_PATH") or os.environ.get("CHROME_PATH")
    if env_bin and os.path.isfile(env_bin):
        return env_bin

    # 1. Check PATH (Linux / macOS / Termux / Windows)
    path_names = [
        "chromium",
        "chromium-browser",
        "google-chrome",
        "google-chrome-stable",
        "brave",
        "brave-browser",
        "microsoft-edge",
        "microsoft-edge-stable",
        "vivaldi",
        "vivaldi-stable",
        "chrome",
    ]
    for name in path_names:
        found = shutil.which(name)
        if found:
            return found

    # 2. Platform-specific standard install locations
    candidates: list[str] = []
    if sys.platform == "darwin":
        candidates = [
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
            "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        ]
    elif sys.platform == "win32":
        roots = [
            os.environ.get("PROGRAMFILES", r"C:\Program Files"),
            os.environ.get("PROGRAMFILES(X86)", r"C:\Program Files (x86)"),
            os.environ.get("LOCALAPPDATA", ""),
        ]
        rels = [
            r"Google\Chrome\Application\chrome.exe",
            r"BraveSoftware\Brave-Browser\Application\brave.exe",
            r"Microsoft\Edge\Application\msedge.exe",
            r"Chromium\Application\chrome.exe",
        ]
        for r in roots:
            if r:
                for rel in rels:
                    candidates.append(os.path.join(r, rel))

    for path in candidates:
        if os.path.isfile(path):
            return path

    # 3. Fallback to GramRs cached download
    return _find_cached_browser()


async def install(
    *,
    kind: str = "chrome-headless-shell",
    force: bool = False,
) -> str:
    """Downloads and caches Chrome for Testing (`chrome-headless-shell` or `chrome`) for the current OS.

    Uses `gramrs.http` (Pure Rust) with zero external dependencies and returns the executable path.
    """
    if kind not in ("chrome-headless-shell", "chrome"):
        raise ValueError("kind must be 'chrome-headless-shell' or 'chrome'")

    if not force:
        cached = _find_cached_browser(kind)
        if cached:
            return cached

    plat = _cft_platform()
    if not plat:
        is_termux = bool(os.environ.get("TERMUX_VERSION")) or "com.termux" in os.environ.get("PREFIX", "")
        hint = (
            "On Termux/Android, install Chromium via: pkg install x11-repo && pkg install chromium"
            if is_termux
            else "Install Chromium via your system package manager (e.g. apt/pacman install chromium) "
                 "or pass executable_path=..."
        )
        raise BrowserError(
            f"Automatic browser download is not available for {sys.platform}/{platform.machine()}. {hint}"
        )

    resp = await _http.get(_CFT_MANIFEST_URL, timeout=30.0)
    if resp.status != 200:
        raise BrowserError(f"Failed to fetch Chrome for Testing manifest (HTTP {resp.status})")
    data = resp.json()
    stable = data["channels"]["Stable"]
    version = stable["version"]
    downloads = stable.get("downloads", {}).get(kind, [])
    dl_url = next((item["url"] for item in downloads if item.get("platform") == plat), None)
    if not dl_url:
        raise BrowserError(f"No '{kind}' binary found for platform '{plat}' in Chrome for Testing manifest")

    cache = _cache_root()
    cache.mkdir(parents=True, exist_ok=True)
    target_dir = cache / f"{kind}-{version}"
    if force and target_dir.exists():
        shutil.rmtree(target_dir, ignore_errors=True)

    if not target_dir.exists():
        zip_path = cache / f"{kind}-{version}-{plat}.zip"
        try:
            await _http.download(dl_url, str(zip_path), timeout=300.0)
            tmp_dir = cache / f".tmp-{kind}-{version}"
            if tmp_dir.exists():
                shutil.rmtree(tmp_dir, ignore_errors=True)
            tmp_dir.mkdir(parents=True, exist_ok=True)

            resolved_root = tmp_dir.resolve()
            with zipfile.ZipFile(zip_path, "r") as zf:
                for info in zf.infolist():
                    dest = (tmp_dir / info.filename).resolve()
                    if not str(dest).startswith(str(resolved_root)):
                        raise BrowserError(f"Unsafe archive member path: {info.filename}")
                    zf.extract(info, tmp_dir)
                    # Preserve executable permissions on Unix
                    if sys.platform != "win32" and not info.is_dir():
                        unix_mode = (info.external_attr >> 16) & 0o777
                        if unix_mode & 0o111:
                            os.chmod(dest, unix_mode | 0o755)

            tmp_dir.rename(target_dir)
        finally:
            if zip_path.exists():
                try:
                    zip_path.unlink()
                except OSError:
                    pass

    bins = _binary_candidates_in_dir(target_dir, kind)
    if not bins:
        raise BrowserError(f"Downloaded '{kind}' ({version}) but could not locate executable inside {target_dir}")

    exe = bins[0]
    if sys.platform != "win32":
        st = os.stat(exe)
        os.chmod(exe, st.st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    return str(exe)


async def launch(
    *,
    auto_install: bool = True,
    executable_path: str | None = None,
    headless: bool = True,
    new_headless: bool = True,
    **kwargs: Any,
) -> Browser:
    """One-line browser launcher with automatic detection and optional auto-download.

    Resolution order when `executable_path` is not set:
    1. Auto-detect installed Chrome / Chromium / Brave / Edge (or cached download).
    2. If none is found and `auto_install=True`, download Chrome for Testing automatically.
    """
    exe = executable_path
    if exe is None:
        exe = find_browser()
        if exe is None and auto_install:
            kind = "chrome-headless-shell" if headless else "chrome"
            exe = await install(kind=kind)

    # chrome-headless-shell uses classic --headless flag instead of --headless=new
    if exe and "chrome-headless-shell" in os.path.basename(exe).lower():
        new_headless = False

    return await Browser.launch(
        headless=headless,
        new_headless=new_headless,
        executable_path=exe,
        **kwargs,
    )


async def connect(url: str) -> Browser:
    """Shortcut for ``await Browser.connect(url)`` (accepts `ws://...` or `http://127.0.0.1:9222`)."""
    return await Browser.connect(url)


async def to_http_session(
    page: Page,
    *,
    headers: dict[str, str] | None = None,
    **session_kwargs: Any,
) -> _http.Session:
    """Creates a `gramrs.http.Session` pre-populated with the page's cookies and User-Agent.

    Ideal for passing JavaScript challenges or logins in headless Chrome, then
    continuing with high-speed Pure-Rust HTTP requests.
    """
    merged_headers: dict[str, str] = {}
    ua = await page.user_agent()
    if ua:
        merged_headers["User-Agent"] = ua
    cookie_hdr = await page.cookie_header()
    if cookie_hdr:
        merged_headers["Cookie"] = cookie_hdr
    if headers:
        merged_headers.update(headers)
    return _http.Session(headers=merged_headers, **session_kwargs)


__all__ = [
    "Browser",
    "BrowserError",
    "Element",
    "Page",
    "connect",
    "find_browser",
    "install",
    "launch",
    "to_http_session",
]
