"""Lightweight FastAPI test & benchmark server spawned as a subprocess by `tests/test_db_and_http.py`."""

from __future__ import annotations

import hashlib
from fastapi import FastAPI, Request, Response
from fastapi.responses import JSONResponse

# Deterministic 256 KB binary payload so client & server share the exact SHA-256 without IPC
DOWNLOAD_PAYLOAD = (b"GramRs-RustTLS-Stream-Benchmark!" * 8192)  # 32 * 8192 = 262,144 bytes
DOWNLOAD_SHA256 = hashlib.sha256(DOWNLOAD_PAYLOAD).hexdigest()

app = FastAPI()


@app.get("/ping")
async def ping() -> dict[str, bool]:
    return {"pong": True}


@app.get("/status/404")
async def status_404() -> JSONResponse:
    return JSONResponse({"error": "not_found"}, status_code=404)


@app.get("/set-cookie")
async def set_cookie() -> JSONResponse:
    resp = JSONResponse({"ok": True})
    resp.set_cookie(key="gramrs_sid", value="abc123", path="/")
    return resp


@app.get("/download")
async def download() -> Response:
    return Response(content=DOWNLOAD_PAYLOAD, media_type="application/octet-stream")


@app.api_route("/{full_path:path}", methods=["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD"])
async def echo(full_path: str, request: Request) -> Response:
    if request.method == "HEAD":
        return Response(status_code=200, headers={"X-Method": "HEAD"})
    body = await request.body()
    return JSONResponse(
        {
            "method": request.method,
            "path": f"/{full_path}",
            "query": dict(request.query_params),
            "headers": {k.lower(): v for k, v in request.headers.items()},
            "body_utf8": body.decode("utf-8", errors="replace"),
            "body_len": len(body),
        }
    )
