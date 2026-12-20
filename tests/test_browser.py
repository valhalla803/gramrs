"""End-to-end test suite for `gramrs.browser` (Pure-Rust chromiumoxide wrapper)."""

import asyncio
import http.server
import json
import os
import socketserver
import threading

from gramrs import browser

HTML_PAGE = """<!DOCTYPE html>
<html>
<head><title>GramRs JS Test</title></head>
<body>
  <h1 id="heading">Loading...</h1>
  <input id="name-input" type="text" value="" />
  <button id="submit-btn">Submit</button>
  <div id="result"></div>
  <ul id="items"></ul>
  <script>
    document.cookie = "js_token=gramrs_ok_123; path=/";
    window.localStorage.setItem("theme", "dark");
    setTimeout(() => {
      document.getElementById("heading").textContent = "JS Rendered!";
      const ul = document.getElementById("items");
      ["alpha", "beta", "gamma"].forEach((txt) => {
        const li = document.createElement("li");
        li.className = "item";
        li.setAttribute("data-val", txt);
        li.textContent = txt.toUpperCase();
        ul.appendChild(li);
      });
      window.__APP_READY__ = true;
    }, 150);

    document.getElementById("submit-btn").addEventListener("click", () => {
      const val = document.getElementById("name-input").value;
      document.getElementById("result").textContent = "Hello " + val;
    });
  </script>
</body>
</html>
"""


class _TestHandler(http.server.BaseHTTPRequestHandler):
    def log_message(self, format, *args):
        pass

    def do_GET(self):
        if self.path == "/echo":
            payload = {
                "cookie": self.headers.get("Cookie", ""),
                "user_agent": self.headers.get("User-Agent", ""),
                "x_custom": self.headers.get("X-Custom", ""),
            }
            body = json.dumps(payload).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        else:
            body = HTML_PAGE.encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)


def _start_server():
    httpd = socketserver.TCPServer(("127.0.0.1", 0), _TestHandler)
    port = httpd.server_address[1]
    t = threading.Thread(target=httpd.serve_forever, daemon=True)
    t.start()
    return httpd, f"http://127.0.0.1:{port}"


async def main():
    httpd, base_url = _start_server()
    try:
        ws_url = os.environ.get("BROWSER_URL")
        if ws_url:
            ctx = await browser.connect(ws_url)
        else:
            detected = browser.find_browser()
            print(f"[INFO] Auto-detected browser: {detected or '(will auto-download)'}")
            ctx = await browser.launch(headless=True, stealth=True, no_sandbox=True)

        async with ctx as b:
            ver = await b.version()
            assert "product" in ver and ver["product"]
            print(f"[OK] Launched browser: {ver['product']}")

            page = await b.new_page()
            await page.set_extra_headers({"X-Custom": "gramrs-cdp"})
            await page.goto(base_url)

            # 1. Wait for dynamic JS rendering
            ready = await page.wait_for_function("window.__APP_READY__ === true", timeout=10.0)
            assert ready is True
            h1 = await page.wait_for_selector("#heading", timeout=5.0)
            assert await h1.text() == "JS Rendered!"
            assert await page.title() == "GramRs JS Test"
            print("[OK] Dynamic JS wait_for_function & wait_for_selector")

            # 2. Query & DOM extraction
            items = await page.query_all("li.item")
            assert len(items) == 3
            vals = [await el.attr("data-val") for el in items]
            assert vals == ["alpha", "beta", "gamma"]
            assert await page.query("#does-not-exist") is None
            print("[OK] DOM query / query_all / attr / text")

            # 3. Form interaction (fill + click)
            await page.fill("#name-input", "Ahmed")
            await page.click("#submit-btn")
            res_el = await page.query("#result")
            assert res_el is not None and await res_el.text() == "Hello Ahmed"
            print("[OK] DOM fill + click interaction")

            # 4. JS evaluate & evaluate_function (including async Promise)
            total = await page.evaluate("10 + 32")
            assert total == 42
            async_res = await page.evaluate_function(
                "async (x, y) => ({ sum: x + y, items: document.querySelectorAll('.item').length })",
                [7, 8],
            )
            assert async_res == {"sum": 15, "items": 3}
            print("[OK] JS evaluate & async evaluate_function")

            # 5. Cookies, localStorage & gramrs.http Session bridge
            cookies = await page.cookies_dict()
            assert cookies.get("js_token") == "gramrs_ok_123"
            ls = await page.local_storage()
            assert ls.get("theme") == "dark"
            await page.set_local_storage("lang", "ar")
            assert (await page.local_storage()).get("lang") == "ar"

            session = await browser.to_http_session(page, headers={"X-Custom": "from-http"})
            resp = await session.get(f"{base_url}/echo")
            echo = resp.json()
            assert "js_token=gramrs_ok_123" in echo["cookie"]
            assert echo["x_custom"] == "from-http"
            print("[OK] Cookies, localStorage & gramrs.http Session bridge")

            # 6. Screenshot & PDF bytes
            png = await page.screenshot(full_page=True, format="png")
            assert png[:8] == b"\x89PNG\r\n\x1a\n"
            pdf = await page.pdf(print_background=True)
            assert pdf[:4] == b"%PDF"
            print(f"[OK] Capture: PNG={len(png)}B, PDF={len(pdf)}B")

        print("\nALL gramrs.browser TESTS PASSED!")
    finally:
        httpd.shutdown()


if __name__ == "__main__":
    asyncio.run(main())
