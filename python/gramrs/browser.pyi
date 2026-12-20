"""Type stubs for `gramrs.browser` — Pure-Rust Headless Chrome / Chromium CDP wrapper."""

from __future__ import annotations

from typing import Any, Sequence
from . import http

class BrowserError(RuntimeError):
    """Raised when a browser launch, CDP command, wait, or download fails."""
    ...

class Element:
    """Lightweight handle to a DOM element inside a `Page`."""
    async def text(self) -> str | None:
        """Returns the element's `innerText`."""
        ...
    async def html(self) -> str | None:
        """Returns the element's `innerHTML`."""
        ...
    async def outer_html(self) -> str | None:
        """Returns the element's `outerHTML`."""
        ...
    async def attr(self, name: str) -> str | None:
        """Returns the value of the given HTML attribute, or `None` if absent."""
        ...
    async def prop(self, name: str) -> Any:
        """Returns a JavaScript property on the DOM element (e.g. `'value'`, `'checked'`)."""
        ...
    async def click(self) -> Element:
        """Scrolls into view and clicks the element."""
        ...
    async def hover(self) -> Element:
        """Scrolls into view and hovers the mouse over the element."""
        ...
    async def focus(self) -> Element:
        """Focuses the element."""
        ...
    async def scroll_into_view(self) -> Element:
        """Scrolls the element into the visible viewport."""
        ...
    async def type_text(self, text: str) -> Element:
        """Types text keystroke-by-keystroke into the element."""
        ...
    async def press_key(self, key: str) -> Element:
        """Presses a keyboard key (e.g. `'Enter'`, `'Escape'`, `'Tab'`)."""
        ...
    async def fill(self, value: str) -> Element:
        """Sets an input/textarea value and dispatches `input` & `change` events (React/Vue/vanilla compatible)."""
        ...
    async def query(self, selector: str) -> Element | None:
        """Finds the first descendant matching the CSS selector, or `None`."""
        ...
    async def query_all(self, selector: str) -> list[Element]:
        """Finds all descendants matching the CSS selector."""
        ...
    async def screenshot(self, *, format: str = "png") -> bytes:
        """Captures a screenshot of this element and returns raw image bytes."""
        ...

class Page:
    """A single browser tab/page controlled over Chrome DevTools Protocol (CDP)."""
    async def goto(self, url: str) -> Page:
        """Navigates to `url` and waits until the page load event completes."""
        ...
    async def reload(self) -> Page:
        """Reloads the current page."""
        ...
    async def set_content(self, html: str) -> Page:
        """Replaces the page's HTML content directly."""
        ...
    async def content(self) -> str:
        """Returns the full rendered HTML content of the page (after JS execution)."""
        ...
    async def title(self) -> str | None:
        """Returns the current document title, or `None`."""
        ...
    async def url(self) -> str | None:
        """Returns the current page URL, or `None`."""
        ...
    async def user_agent(self) -> str:
        """Returns the active User-Agent string of this page."""
        ...
    async def set_user_agent(self, user_agent: str) -> Page:
        """Overrides the User-Agent string for this page."""
        ...
    async def enable_stealth(self, user_agent: str | None = None) -> Page:
        """Enables stealth patches (`navigator.webdriver`, plugins, permissions, `window.chrome`)."""
        ...
    async def add_init_script(self, script: str) -> str:
        """Injects a JS snippet to run on every new document before page scripts execute."""
        ...
    async def set_extra_headers(self, headers: dict[str, str]) -> Page:
        """Sets extra HTTP headers sent on every request from this page."""
        ...
    async def wait_for_navigation(self) -> Page:
        """Waits for an in-flight navigation triggered by a click or script to finish."""
        ...
    async def wait_for_selector(
        self,
        selector: str,
        *,
        timeout: float = 30.0,
        poll_interval: float = 0.1,
    ) -> Element:
        """Polls until a DOM element matching `selector` appears or `timeout` seconds elapse."""
        ...
    async def wait_for_function(
        self,
        expression: str,
        *,
        timeout: float = 30.0,
        poll_interval: float = 0.1,
    ) -> Any:
        """Polls until a JavaScript expression or function evaluates to a truthy value."""
        ...
    async def evaluate(self, script: str) -> Any:
        """Evaluates a JavaScript expression or function (sync or async Promise) in the page context."""
        ...
    async def evaluate_function(
        self,
        function_declaration: str,
        args: Sequence[Any] | None = None,
    ) -> Any:
        """Calls a JS function declaration with JSON-serialized Python arguments and awaits Promises."""
        ...
    async def query(self, selector: str) -> Element | None:
        """Returns the first DOM element matching `selector`, or `None`."""
        ...
    async def query_all(self, selector: str) -> list[Element]:
        """Returns all DOM elements matching `selector`."""
        ...
    async def xpath(self, expression: str) -> Element | None:
        """Returns the first DOM element matching an XPath expression, or `None`."""
        ...
    async def xpath_all(self, expression: str) -> list[Element]:
        """Returns all DOM elements matching an XPath expression."""
        ...
    async def click(self, selector: str) -> Page:
        """Finds `selector` and clicks it."""
        ...
    async def fill(self, selector: str, value: str) -> Page:
        """Finds `selector` and fills its value (React/Vue/vanilla compatible)."""
        ...
    async def type_text(self, selector: str, text: str) -> Page:
        """Finds `selector`, clicks it, and types `text`."""
        ...
    async def cookies(self) -> list[dict[str, Any]]:
        """Returns all cookies matching the page's current URL as a list of dicts."""
        ...
    async def cookies_dict(self) -> dict[str, str]:
        """Returns cookies as a flat `{name: value}` dict."""
        ...
    async def cookie_header(self) -> str:
        """Returns a formatted HTTP `Cookie` header string (`'k1=v1; k2=v2'`)."""
        ...
    async def set_cookie(
        self,
        name: str,
        value: str,
        *,
        domain: str | None = None,
        path: str | None = None,
        url: str | None = None,
        secure: bool | None = None,
        http_only: bool | None = None,
    ) -> Page:
        """Sets a single cookie on the page."""
        ...
    async def set_cookies(self, cookies: list[dict[str, Any]]) -> Page:
        """Sets multiple cookies from a list of dicts."""
        ...
    async def clear_cookies(self) -> Page:
        """Deletes all cookies matching the page's current URL."""
        ...
    async def local_storage(self) -> dict[str, str]:
        """Returns all entries in `window.localStorage` as a `{key: value}` dict."""
        ...
    async def set_local_storage(self, key: str, value: str) -> Page:
        """Sets a key/value pair in `window.localStorage`."""
        ...
    async def session_storage(self) -> dict[str, str]:
        """Returns all entries in `window.sessionStorage` as a `{key: value}` dict."""
        ...
    async def screenshot(
        self,
        *,
        full_page: bool = False,
        format: str = "png",
        quality: int | None = None,
        omit_background: bool = False,
        path: str | None = None,
    ) -> bytes:
        """Captures a screenshot of the page and returns image bytes (optionally saving to `path`)."""
        ...
    async def pdf(
        self,
        *,
        landscape: bool = False,
        print_background: bool = True,
        scale: float = 1.0,
        paper_width: float | None = None,
        paper_height: float | None = None,
        path: str | None = None,
    ) -> bytes:
        """Prints the page to PDF (headless) and returns PDF bytes (optionally saving to `path`)."""
        ...
    async def bring_to_front(self) -> Page:
        """Brings this tab to the front."""
        ...
    async def close(self) -> None:
        """Closes this page/tab."""
        ...
    async def __aenter__(self) -> Page: ...
    async def __aexit__(self, exc_type: Any = None, exc_val: Any = None, exc_tb: Any = None) -> bool: ...

class Browser:
    """High-level async Chrome / Chromium controller backed by Pure-Rust `chromiumoxide`."""
    @staticmethod
    async def launch(
        *,
        headless: bool = True,
        new_headless: bool = True,
        executable_path: str | None = None,
        user_data_dir: str | None = None,
        proxy: str | None = None,
        user_agent: str | None = None,
        viewport: tuple[int, int] | None = (1280, 720),
        window_size: tuple[int, int] | None = None,
        no_sandbox: bool = False,
        incognito: bool = False,
        stealth: bool = False,
        args: list[str] | None = None,
        launch_timeout: float = 20.0,
        request_timeout: float = 30.0,
    ) -> Browser:
        """Launches a local Chrome/Chromium/Brave/Edge process over CDP."""
        ...
    @staticmethod
    async def connect(url: str) -> Browser:
        """Connects to an already-running browser (`ws://...` or `http://127.0.0.1:9222`)."""
        ...
    async def new_page(
        self,
        url: str = "about:blank",
        *,
        stealth: bool = False,
        user_agent: str | None = None,
    ) -> Page:
        """Opens a new tab/page and optionally navigates to `url` and applies stealth/User-Agent."""
        ...
    async def pages(self) -> list[Page]:
        """Returns all currently open pages/tabs in this browser."""
        ...
    async def version(self) -> dict[str, str]:
        """Returns browser version metadata (`product`, `protocol_version`, `js_version`, `user_agent`, `revision`)."""
        ...
    async def user_agent(self) -> str:
        """Returns the browser's default User-Agent string."""
        ...
    async def close(self) -> None:
        """Gracefully closes the browser and reaps the child process."""
        ...
    async def __aenter__(self) -> Browser: ...
    async def __aexit__(self, exc_type: Any = None, exc_val: Any = None, exc_tb: Any = None) -> bool: ...

def find_browser(*, prefer_cached: bool = False) -> str | None:
    """Auto-detects installed Chrome, Chromium, Brave, Edge, or cached GramRs browser binary."""
    ...

async def install(*, kind: str = "chrome-headless-shell", force: bool = False) -> str:
    """Downloads and caches Chrome for Testing for the current OS using `gramrs.http`."""
    ...

async def launch(
    *,
    auto_install: bool = True,
    headless: bool = True,
    new_headless: bool = True,
    executable_path: str | None = None,
    user_data_dir: str | None = None,
    proxy: str | None = None,
    user_agent: str | None = None,
    viewport: tuple[int, int] | None = (1280, 720),
    window_size: tuple[int, int] | None = None,
    no_sandbox: bool = False,
    incognito: bool = False,
    stealth: bool = False,
    args: list[str] | None = None,
    launch_timeout: float = 20.0,
    request_timeout: float = 30.0,
) -> Browser:
    """One-line browser launcher: auto-detects local browser or auto-downloads Chrome for Testing."""
    ...

async def connect(url: str) -> Browser:
    """Connects to an already-running browser (`ws://...` or `http://127.0.0.1:9222`)."""
    ...

async def to_http_session(
    page: Page,
    *,
    headers: dict[str, str] | None = None,
    **session_kwargs: Any,
) -> http.Session:
    """Creates a `gramrs.http.Session` pre-populated with the page's cookies and User-Agent."""
    ...
