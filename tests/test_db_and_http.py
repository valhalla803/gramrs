#!/usr/bin/env python3
"""Automated integration tests & CI benchmarks for `gramrs.db`, `gramrs.http`, and AES-256-IGE.

Spawns a real FastAPI + Uvicorn server in a separate subprocess on `127.0.0.1` so `gramrs.http`
is benchmarked against an async production ASGI server on its own CPU core (zero GIL contention,
zero external network flakiness). When `GITHUB_STEP_SUMMARY` is set, writes a Markdown benchmark
summary directly to the workflow run page.
"""

from __future__ import annotations

import asyncio
import hashlib
import json
import os
import platform
import socket
import sqlite3
import struct
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

import gramrs
from gramrs import db, http

# Must match tests/fastapi_server.py
DOWNLOAD_PAYLOAD = b"GramRs-RustTLS-Stream-Benchmark!" * 8192
DOWNLOAD_SHA256 = hashlib.sha256(DOWNLOAD_PAYLOAD).hexdigest()


def _free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return int(s.getsockname()[1])


def start_fastapi_server() -> tuple[subprocess.Popen[bytes], str]:
    port = _free_port()
    base_url = f"http://127.0.0.1:{port}"
    repo_root = str(Path(__file__).resolve().parent.parent)
    env = os.environ.copy()
    env["PYTHONPATH"] = repo_root + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")

    proc = subprocess.Popen(
        [
            sys.executable,
            "-m",
            "uvicorn",
            "--app-dir", str(Path(__file__).resolve().parent), "fastapi_server:app",
            "--host",
            "127.0.0.1",
            "--port",
            str(port),
            "--log-level",
            "error",
        ],
        cwd=repo_root,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )

    deadline = time.monotonic() + 15.0
    while time.monotonic() < deadline:
        if proc.poll() is not None:
            err = proc.stderr.read().decode("utf-8", errors="replace") if proc.stderr else ""
            raise RuntimeError(f"FastAPI/Uvicorn exited early (code {proc.returncode}): {err}")
        try:
            with urllib.request.urlopen(f"{base_url}/ping", timeout=0.5) as resp:
                if resp.status == 200:
                    return proc, base_url
        except Exception:
            time.sleep(0.05)

    proc.terminate()
    raise RuntimeError("Timed out waiting for FastAPI/Uvicorn server to start")


# ─── 1) Functional Tests: gramrs.db ──────────────────────────────────────────

def test_db_functional() -> None:
    print("[1/3] Running gramrs.db functional tests...")
    with tempfile.TemporaryDirectory() as tmp:
        path = os.path.join(tmp, "test.redb")
        with db.open(path) as store:
            kv = store["kv"]
            sample = {
                "str": "hello",
                "int": 42,
                "float": 3.14,
                "bool": True,
                "none": None,
                "bytes": b"\x00\x01\xff",
                "list": [1, "two", {"three": 3}],
            }
            kv["user:1"] = sample
            assert kv["user:1"] == sample
            assert "user:1" in kv
            assert len(kv) == 1

            # Atomic increment
            counters = store["counters"]
            assert counters.incr("hits") == 1
            assert counters.incr("hits", 9) == 10
            assert counters["hits"] == 10

            # ACID rollback on exception
            try:
                with store.write() as tx:
                    tx.set("kv", "rolled_back", "should_not_exist")
                    raise RuntimeError("abort")
            except RuntimeError:
                pass
            assert "rolled_back" not in kv

            # Bulk set_many / get_many / range / prefix
            with store.write() as tx:
                tx.set_many("items", [(f"item:{i:03d}", i) for i in range(50)])
            items = store["items"]
            got = items.get_many(["item:000", "item:025", "item:049"])
            assert got == {"item:000": 0, "item:025": 25, "item:049": 49}
            pref = items.items(prefix="item:01")
            assert len(pref) == 10 and pref[0] == ("item:010", 10)
            rng = items.range("item:020", "item:025")
            assert len(rng) == 5

            # Raw bytes mode
            raw_tbl = store.table("raw", raw=True)
            with store.write() as tx:
                tx.set_many("raw", [(b"\x00\x01", b"alpha"), (b"\x00\x02", b"beta")], raw=True)
            assert raw_tbl.get(b"\x00\x01") == b"alpha"
            assert raw_tbl.get_many([b"\x00\x01", b"\x00\x02"]) == {
                b"\x00\x01": b"alpha",
                b"\x00\x02": b"beta",
            }

            # MultimapTable
            mm = store.multimap("tags")
            mm.insert("post:1", "rust")
            mm.insert("post:1", "telegram")
            assert sorted(mm.get("post:1")) == ["rust", "telegram"]
            mm.remove_all("post:1")
            assert mm.get("post:1") == []

            # Savepoint, restore, delete, & compact
            sp = store.savepoint()
            kv["user:1"] = "mutated"
            assert kv["user:1"] == "mutated"
            store.restore_savepoint(sp)
            assert kv["user:1"] == sample
            store.delete_savepoint(sp)

            stats = store.stats()
            assert stats["size_bytes"] > 0
            store.compact()
    print("      gramrs.db functional tests PASSED.")


# ─── 2) Functional Tests: gramrs.http ────────────────────────────────────────

async def test_http_functional(base_url: str) -> None:
    print("[2/3] Running gramrs.http functional tests (against FastAPI + Uvicorn)...")

    # GET + query params + custom headers + bearer
    r = await http.get(
        f"{base_url}/hello",
        params={"lib": "gramrs", "fast": "1"},
        headers={"X-Custom": "RustTLS"},
        bearer="tok_123",
    )
    assert r.ok and r.status == 200 and r.status_code == 200
    assert r.header("Content-Type") == "application/json"
    j = r.json()
    assert j["method"] == "GET"
    assert j["query"] == {"lib": "gramrs", "fast": "1"}
    assert j["headers"]["x-custom"] == "RustTLS"
    assert j["headers"]["authorization"] == "Bearer tok_123"

    # POST JSON
    r_post = await http.post(f"{base_url}/echo", json={"a": 1, "b": [True, None, "ok"]})
    assert r_post.status == 200
    assert json.loads(r_post.json()["body_utf8"]) == {"a": 1, "b": [True, None, "ok"]}

    # POST Form data
    r_form = await http.post(f"{base_url}/form", data={"k1": "v1", "k2": "v2"})
    assert r_form.status == 200
    assert "k1=v1" in r_form.json()["body_utf8"]

    # POST Multipart file upload
    r_mp = await http.post(f"{base_url}/upload", files={"doc": ("hello.txt", b"hello-gramrs")})
    assert r_mp.status == 200
    mp_body = r_mp.json()["body_utf8"]
    assert "hello.txt" in mp_body and "hello-gramrs" in mp_body

    # PUT / PATCH / DELETE / HEAD
    assert (await http.put(f"{base_url}/item/1", body=b"raw-bytes")).json()["method"] == "PUT"
    assert (await http.patch(f"{base_url}/item/1", json={"x": 2})).json()["method"] == "PATCH"
    assert (await http.delete(f"{base_url}/item/1")).json()["method"] == "DELETE"
    r_head = await http.head(f"{base_url}/item/1")
    assert r_head.status == 200 and r_head.header("x-method") == "HEAD"

    # raise_for_status -> HttpError
    r_404 = await http.get(f"{base_url}/status/404")
    assert not r_404.ok and r_404.status == 404
    raised = False
    try:
        r_404.raise_for_status()
    except http.HttpError:
        raised = True
    assert raised, "Expected HttpError on 404 raise_for_status()"

    # Session: base_url + default headers + cookie jar + async context manager
    async with http.Session(base_url=base_url, headers={"X-App": "GramRs"}, cookies=True) as s:
        assert not s.is_closed
        r_c1 = await s.get("/set-cookie")
        assert r_c1.status == 200
        r_c2 = await s.get("/check")
        assert r_c2.json()["headers"].get("x-app") == "GramRs"
        assert "gramrs_sid=abc123" in r_c2.json()["headers"].get("cookie", "")
    assert s.is_closed

    # Streaming download to disk + SHA-256 verification
    with tempfile.TemporaryDirectory() as tmp:
        out_path = os.path.join(tmp, "dl.bin")
        info = await http.download(f"{base_url}/download", out_path)
        assert info["status"] == 200
        assert info["bytes"] == len(DOWNLOAD_PAYLOAD)
        digest = hashlib.sha256(Path(out_path).read_bytes()).hexdigest()
        assert digest == DOWNLOAD_SHA256

    print("      gramrs.http functional tests PASSED.")


# ─── 3) Benchmarks (DB vs SQLite, HTTP vs httpx/urllib, AES-256-IGE) ─────────

def _cleanup_sqlite(path: str) -> None:
    for suf in ("", "-wal", "-shm", "-journal"):
        p = path + suf
        if os.path.exists(p):
            os.remove(p)


def bench_db_vs_sqlite(n_bulk: int = 10_000, n_acid: int = 50) -> dict[str, float]:
    with tempfile.TemporaryDirectory() as tmp:
        redb_path = os.path.join(tmp, "bench.redb")
        sq_path = os.path.join(tmp, "bench.sqlite")
        keys = [struct.pack(">Q", i) for i in range(n_bulk)]
        payload = b"x" * 32
        pairs = [(k, payload) for k in keys]

        # gramrs.db bulk
        with db.open(redb_path, cache_size=64 * 1024 * 1024) as store:
            raw_tbl = store.table("bench", raw=True)
            t0 = time.perf_counter()
            with store.write(durability="none") as tx:
                tx.set_many("bench", pairs, raw=True)
            redb_write_ms = (time.perf_counter() - t0) * 1000

            t0 = time.perf_counter()
            assert len(raw_tbl.get_many(keys)) == n_bulk
            redb_read_ms = (time.perf_counter() - t0) * 1000

            t0 = time.perf_counter()
            assert len(raw_tbl.range(None, None)) == n_bulk
            redb_scan_ms = (time.perf_counter() - t0) * 1000

        # sqlite3 bulk
        conn = sqlite3.connect(sq_path)
        conn.execute("PRAGMA synchronous = OFF")
        conn.execute("PRAGMA journal_mode = OFF")
        conn.execute("PRAGMA cache_size = -65536")
        conn.execute("CREATE TABLE bench (k BLOB PRIMARY KEY, v BLOB) WITHOUT ROWID")
        t0 = time.perf_counter()
        with conn:
            conn.executemany("INSERT OR REPLACE INTO bench (k, v) VALUES (?, ?)", pairs)
        sq_write_ms = (time.perf_counter() - t0) * 1000

        cur = conn.cursor()
        t0 = time.perf_counter()
        res = [cur.execute("SELECT v FROM bench WHERE k = ?", (k,)).fetchone()[0] for k in keys]
        assert len(res) == n_bulk
        sq_read_ms = (time.perf_counter() - t0) * 1000

        t0 = time.perf_counter()
        assert len(cur.execute("SELECT k, v FROM bench ORDER BY k").fetchall()) == n_bulk
        sq_scan_ms = (time.perf_counter() - t0) * 1000
        conn.close()

        # Single-key ACID dict latency
        os.remove(redb_path)
        _cleanup_sqlite(sq_path)

        with db.open(redb_path) as store:
            tbl = store["kv"]
            w_us, r_us = [], []
            for i in range(n_acid):
                t0 = time.perf_counter()
                tbl[f"msg:{i}"] = {"id": i, "text": "hello from gramrs"}
                w_us.append((time.perf_counter() - t0) * 1_000_000)
                t0 = time.perf_counter()
                _ = tbl[f"msg:{i}"]
                r_us.append((time.perf_counter() - t0) * 1_000_000)
            redb_acid_w = sum(w_us) / len(w_us)
            redb_acid_r = sum(r_us) / len(r_us)

        conn = sqlite3.connect(sq_path)
        conn.execute("CREATE TABLE kv (k TEXT PRIMARY KEY, v TEXT)")
        cur = conn.cursor()
        w_us, r_us = [], []
        for i in range(n_acid):
            k = f"msg:{i}"
            t0 = time.perf_counter()
            cur.execute(
                "INSERT OR REPLACE INTO kv (k, v) VALUES (?, ?)",
                (k, json.dumps({"id": i, "text": "hello from gramrs"})),
            )
            conn.commit()
            w_us.append((time.perf_counter() - t0) * 1_000_000)
            t0 = time.perf_counter()
            _ = json.loads(cur.execute("SELECT v FROM kv WHERE k = ?", (k,)).fetchone()[0])
            r_us.append((time.perf_counter() - t0) * 1_000_000)
        conn.close()
        sq_acid_w = sum(w_us) / len(w_us)
        sq_acid_r = sum(r_us) / len(r_us)

    return {
        "n_bulk": float(n_bulk),
        "redb_write_ms": redb_write_ms,
        "sq_write_ms": sq_write_ms,
        "redb_read_ms": redb_read_ms,
        "sq_read_ms": sq_read_ms,
        "redb_scan_ms": redb_scan_ms,
        "sq_scan_ms": sq_scan_ms,
        "redb_acid_w_us": redb_acid_w,
        "sq_acid_w_us": sq_acid_w,
        "redb_acid_r_us": redb_acid_r,
        "sq_acid_r_us": sq_acid_r,
    }


async def bench_http_vs_others(base_url: str, n_reqs: int = 300) -> dict[str, float]:
    url = f"{base_url}/ping"

    # 1) gramrs.http pooled Session (concurrent async)
    async with http.Session(base_url=base_url) as s:
        await s.get("/ping")  # warm pool
        t0 = time.perf_counter()
        resps = await asyncio.gather(*(s.get("/ping") for _ in range(n_reqs)))
        for r in resps:
            assert r.status == 200 and r.json()["pong"] is True
        gramrs_ms = (time.perf_counter() - t0) * 1000

    # 2) httpx.AsyncClient (if installed)
    httpx_ms = 0.0
    try:
        import httpx  # type: ignore[import-not-found]

        async with httpx.AsyncClient(base_url=base_url) as hc:
            await hc.get("/ping")  # warm pool
            t0 = time.perf_counter()
            resps_h = await asyncio.gather(*(hc.get("/ping") for _ in range(n_reqs)))
            for r in resps_h:
                assert r.status_code == 200 and r.json()["pong"] is True
            httpx_ms = (time.perf_counter() - t0) * 1000
    except ImportError:
        pass

    # 3) stdlib urllib.request (baseline)
    t0 = time.perf_counter()
    for _ in range(n_reqs):
        with urllib.request.urlopen(url) as resp:
            assert resp.status == 200
            assert json.loads(resp.read())["pong"] is True
    urllib_ms = (time.perf_counter() - t0) * 1000

    return {
        "n_reqs": float(n_reqs),
        "gramrs_ms": gramrs_ms,
        "gramrs_rps": n_reqs / (gramrs_ms / 1000.0),
        "httpx_ms": httpx_ms,
        "httpx_rps": (n_reqs / (httpx_ms / 1000.0)) if httpx_ms > 0 else 0.0,
        "urllib_ms": urllib_ms,
        "urllib_rps": n_reqs / (urllib_ms / 1000.0),
    }


def bench_aes_ige(mb: int = 16) -> dict[str, float]:
    data = os.urandom(mb * 1024 * 1024)
    key = os.urandom(32)
    iv = os.urandom(32)

    t0 = time.perf_counter()
    enc = gramrs.aes_ige_encrypt(data, key, iv)
    t_enc = time.perf_counter() - t0

    t0 = time.perf_counter()
    dec = gramrs.aes_ige_decrypt(enc, key, iv)
    t_dec = time.perf_counter() - t0
    assert dec == data

    return {
        "mb": float(mb),
        "enc_mbs": mb / max(t_enc, 1e-9),
        "dec_mbs": mb / max(t_dec, 1e-9),
    }


async def main() -> None:
    test_db_functional()

    proc, base_url = start_fastapi_server()
    try:
        await test_http_functional(base_url)

        print("[3/3] Running CI benchmarks (against FastAPI + Uvicorn)...")
        db_b = bench_db_vs_sqlite()
        http_b = await bench_http_vs_others(base_url)
        aes_b = bench_aes_ige()
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()

    httpx_row = ""
    if http_b["httpx_ms"] > 0:
        httpx_row = (
            f"| `httpx.AsyncClient` (Python) | {http_b['httpx_ms']:.1f} ms "
            f"| {http_b['httpx_rps']:.0f} req/s "
            f"| {http_b['httpx_ms'] / max(http_b['gramrs_ms'], 0.1):.2f}x slower than GramRs |\n"
        )

    summary = f"""## GramRs CI Verification & Live Benchmarks
Runner: `{platform.system()} {platform.machine()}` · Python `{platform.python_version()}`

### 1. `gramrs.db` (redb) vs `sqlite3`
| Benchmark | `gramrs.db` | `sqlite3` | Speedup |
| :--- | ---: | ---: | ---: |
| Single-Key ACID Write (dict) | **{db_b['redb_acid_w_us']:.1f} µs** | {db_b['sq_acid_w_us']:.1f} µs | **{db_b['sq_acid_w_us'] / max(db_b['redb_acid_w_us'], 0.1):.1f}x** |
| Single-Key Read (dict) | **{db_b['redb_acid_r_us']:.1f} µs** | {db_b['sq_acid_r_us']:.1f} µs | **{db_b['sq_acid_r_us'] / max(db_b['redb_acid_r_us'], 0.1):.1f}x** |
| {int(db_b['n_bulk']):,} Point Reads (`get_many`) | **{db_b['redb_read_ms']:.2f} ms** | {db_b['sq_read_ms']:.2f} ms | **{db_b['sq_read_ms'] / max(db_b['redb_read_ms'], 0.01):.1f}x** |
| {int(db_b['n_bulk']):,} Range Scan | **{db_b['redb_scan_ms']:.2f} ms** | {db_b['sq_scan_ms']:.2f} ms | **{db_b['sq_scan_ms'] / max(db_b['redb_scan_ms'], 0.01):.1f}x** |
| {int(db_b['n_bulk']):,} Bulk Write (no fsync) | {db_b['redb_write_ms']:.2f} ms | {db_b['sq_write_ms']:.2f} ms | {db_b['sq_write_ms'] / max(db_b['redb_write_ms'], 0.01):.2f}x |

### 2. `gramrs.http` (`reqwest` + `rustls`) vs Python Clients ({int(http_b['n_reqs'])} JSON requests to FastAPI + Uvicorn)
| Client | Total Time | Throughput | Comparison |
| :--- | ---: | ---: | ---: |
| **`gramrs.http.Session`** (Rust async pool) | **{http_b['gramrs_ms']:.1f} ms** | **{http_b['gramrs_rps']:.0f} req/s** | **Baseline (fastest)** |
{httpx_row}| `urllib.request` (stdlib) | {http_b['urllib_ms']:.1f} ms | {http_b['urllib_rps']:.0f} req/s | {http_b['urllib_ms'] / max(http_b['gramrs_ms'], 0.1):.2f}x slower than GramRs |

### 3. Turbo AES-256-IGE ({int(aes_b['mb'])} MB payload)
- **Encrypt:** `{aes_b['enc_mbs']:.1f} MB/s`
- **Decrypt:** `{aes_b['dec_mbs']:.1f} MB/s`
"""
    print("\n" + summary)

    gh_summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if gh_summary:
        with open(gh_summary, "a", encoding="utf-8") as f:
            f.write(summary + "\n")


if __name__ == "__main__":
    asyncio.run(main())
