<div align="center">

<img src="https://raw.githubusercontent.com/valhalla803/gramrs/main/assets/logo.png" alt="GramRs" width="112" height="112" />

# GramRs

**High-speed Telegram MTProto 2.0 client built from scratch in Rust with a Pyrogram drop-in Python async API, embedded `redb` database, and `rustls` HTTP/2 client.**

<p> <a href="https://valhalla803.github.io/gramrs/"><img src="https://img.shields.io/badge/Docs-Live%20Site-0EA5E9?style=for-the-badge&logo=readthedocs&logoColor=white" alt="Documentation" /></a> <a href="https://pypi.org/project/gramrs/"><img src="https://img.shields.io/pypi/v/gramrs?style=for-the-badge&color=3776AB&logo=pypi&logoColor=white" alt="PyPI" /></a> <a href="https://github.com/valhalla803/gramrs/blob/main/LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-0288D1?style=for-the-badge" alt="License: GPL-3.0" /></a> <img src="https://img.shields.io/badge/Rust-Native-F74C00?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Native" /> <img src="https://img.shields.io/badge/Telegram-Layer%20222-26A5E4?style=for-the-badge&logo=telegram&logoColor=white" alt="Telegram Layer 222" /> <img src="https://img.shields.io/badge/PyO3-0.29-29B6F6?style=for-the-badge" alt="PyO3 0.29" /> </p>

<p> <a href="https://valhalla803.github.io/gramrs/"><strong>Documentation</strong></a> &nbsp;•&nbsp; <a href="#installation">Install</a> &nbsp;•&nbsp; <a href="#highlights">Highlights</a> &nbsp;•&nbsp; <a href="#benchmarks">Benchmarks</a> &nbsp;•&nbsp; <a href="#feature-coverage">Features</a> &nbsp;•&nbsp; <a href="#quick-start">Quick Start</a> &nbsp;•&nbsp; <a href="#building-from-source">Build</a> </p>

</div>

---

## Why GramRs?

Pure-Python Telegram clients spend heavy CPU time on TL serialization, AES-256-IGE encryption, update filtering, and HTML/Markdown parsing inside the GIL. **GramRs** moves the entire **MTProto 2.0** engine, cryptography, media pipeline, dispatcher, embedded database (`gramrs.db`), and async HTTP/2 client (`gramrs.http`) into native **Rust (`tokio` + `PyO3`)** — with zero dependency on `TDLib`, `grammers-client`, or `OpenSSL` — while keeping a razor-thin **Pyrogram drop-in** Python interface.

* **Full Interactive Documentation & Layer 222 TL Explorer:** [https://valhalla803.github.io/gramrs/](https://www.google.com/search?q=https%3A%2F%2Fvalhalla803.github.io%2Fgramrs%2F)

## Highlights

<table> <tr> <td width="50%" valign="top"> <h3>From-Scratch Rust MTProto 2.0</h3> Full custom Tokio transport, multi-DC connection pooling, automatic flood-wait &amp; gap recovery (<code>recover_gaps</code>), and complete <strong>Telegram Layer 222</strong> TL codegen (754 RPC functions &amp; 1,541 constructors). </td> <td width="50%" valign="top"> <h3>Turbo Crypto &amp; Native Parsers</h3> Custom <code>gramrs-crypto</code> AES-256-IGE with runtime <code>AES-NI</code> / <code>ARMv8 Crypto</code> detection (&gt;500 MB/s), SRP 2FA, plus Rust-side HTML/Markdown parsing and filter evaluation. </td> </tr> <tr> <td width="50%" valign="top"> <h3>Embedded Rust DB &amp; Async HTTP/2</h3> Built-in <code>gramrs.db</code> (<code>redb</code> ACID B+Tree store) and <code>gramrs.http</code> (<code>reqwest</code> + <code>rustls-tls</code>, zero OpenSSL) with connection pooling, streaming downloads, multipart uploads, and a pure-Rust JSON codec. </td> <td width="50%" valign="top"> <h3>Pre-built Wheels Everywhere (Including Termux)</h3> Zero-config <code>pip install gramrs</code> wheels for Linux (<code>x86_64</code>/<code>aarch64</code>), <code>musllinux</code>, Windows (<code>x64</code>/<code>ARM64</code>), macOS (Intel &amp; Apple Silicon), and <strong>Android ARM64 (Termux)</strong>. </td> </tr> </table>

## Benchmarks

Verified on **GitHub Actions** (`ubuntu-latest`, `Linux x86_64`, Python `3.13.18`) against the published **`gramrs 0.4.0`** release wheel — [view live CI run](https://github.com/valhalla803/gramrs/actions/runs/50361087600/job/155363079957) (reproducible locally via `python tests/test_db_and_http.py`).

### 1. `gramrs.db` (`redb`) vs `sqlite3`

| Benchmark | `gramrs.db` | `sqlite3` | Speedup |
| :--- | ---: | ---: | ---: |
| Single-Key ACID Write (`dict`) | **128.0 µs** | 855.2 µs | **6.7x faster** |
| Single-Key Read (`dict`) | **1.9 µs** | 25.9 µs | **13.4x faster** |
| 10,000 Point Reads (`get_many`) | **3.58 ms** | 87.87 ms | **24.6x faster** |
| 10,000 Range Scan | **2.27 ms** | 5.60 ms | **2.5x faster** |
| 10,000 Bulk Write (no `fsync`) | 12.52 ms | 9.25 ms | 0.74x |

### 2. `gramrs.http` (`reqwest` + `rustls`) vs Python Clients

*300 concurrent JSON requests against a separate FastAPI + Uvicorn subprocess.*

| Client | Total Time | Throughput | Comparison |
| :--- | ---: | ---: | :--- |
| **`gramrs.http.Session`** (Rust async pool) | **78.2 ms** | **3,835 req/s** | **Baseline (fastest)** |
| `httpx.AsyncClient` (Python) | 400.5 ms | 749 req/s | 5.12x slower than GramRs |
| `urllib.request` (stdlib) | 131.3 ms | 2,285 req/s | 1.68x slower than GramRs |

### 3. Turbo AES-256-IGE (16 MB payload)

* **Encrypt:** `510.3 MB/s`
* **Decrypt:** `505.4 MB/s`

## Feature Coverage

| Area | Status | Key Capabilities |
| :--- | :---: | :--- |
| **Core MTProto 2.0** | ✓ | Custom `gramrs-crypto`, DC pools, auto-reconnect, `recover_gaps()`, SOCKS5 / HTTP proxy |
| **Handlers & Filters** | ✓ | 23 handler decorators/classes, multi-group execution, native Rust `filters`, `on_connect` / `on_disconnect` |
| **Media & Streaming** | ✓ | Concurrent upload/download, `stream_media()`, `StopTransmission`, DC migration & file-ref refresh |
| **Telegram Layer 222** | ✓ | Full `app.api.<ns>.<method>` raw engine, Checklists, Paid Media, Star Gifts, Stories, Boosts, Business Accounts |
| **Embedded DB (`gramrs.db`)** | ✓ | Pure-Rust `redb` ACID transactions, MVCC reads, `set_many`/`get_many`, B+Tree range/prefix scans, `MultimapTable`, savepoints |
| **HTTP Client (`gramrs.http`)** | ✓ | Pure-Rust `reqwest` + `rustls-tls` (zero OpenSSL), HTTP/2, connection pooling, cookies, proxies, multipart, streaming `download()` |
| **Session Migration** | ✓ | Built-in `import_pyrogram_session()` and `import_telethon_session()` |
| **IDE & Type Safety** | ✓ | Complete `gramrs.pyi`, `db.pyi`, `http.pyi` stubs + `py.typed` marker (`Python 3.10–3.14`) |

## Architecture

```text
gramrs/
├── assets/
│   └── logo.png                       # GramRs project logo
├── crates/
│   ├── gramrs-crypto/src/             # AES-256-IGE (AES-NI / ARMv8), SHA-1/256, RSA, DH, KDF
│   ├── gramrs-tl-gen/src/             # Build-time TL parser & Rust code generator
│   ├── gramrs-tl/                     # Telegram Layer 222 schema (tl/api.tl) & generated RPC types
│   ├── gramrs-mtproto/src/            # Tokio MTProto 2.0 client, transport, DC pools, SRP 2FA
│   └── gramrs-py/src/                 # PyO3 0.29 bindings (client, tl_api, db, http, filters, types)
├── python/gramrs/
│   ├── __init__.py                    # Thin Python async facade (Client, idle, compose, Conversation)
│   ├── db.py & db.pyi                 # Pure-Rust redb ACID database wrapper & stubs
│   ├── http.py & http.pyi             # Pure-Rust reqwest + rustls HTTP/2 client & stubs
│   ├── gramrs.pyi & py.typed          # Complete IDE type stubs for all Client methods & types
│   └── types.py, handlers.py, filters.py, enums.py, errors.py
├── tests/
│   ├── test_db_and_http.py            # Automated functional tests & live CI benchmarks
│   └── fastapi_server.py              # Local FastAPI + Uvicorn server for HTTP benchmarking
├── docs-site/                         # React + TypeScript interactive documentation site
└── .github/workflows/
    ├── CI.yml                         # Pre-built wheels (Linux, musl, Windows, macOS, Android) → PyPI
    ├── benchmark.yml                  # Zero-compile PyPI release benchmark workflow
    └── docs.yml                       # GitHub Pages docs deployment
```

## Quick Start

Install from PyPI (no Rust toolchain required):

```bash
pip install gramrs
```

```python
from gramrs import Client, db, filters, http
from gramrs.types import InlineKeyboardButton, InlineKeyboardMarkup

app = Client(
    "my_bot",
    api_id=123456,
    api_hash="your_api_hash",
    bot_token="your_bot_token",
)
store = db.open("bot_data.redb")
api = http.Session(base_url="https://api.coingecko.com/api/v3", timeout=15.0)


@app.on_connect()
async def on_ready(client: Client):
    me = await client.get_me()
    print(f"Connected as @{me.username} ({me.id})")


@app.on_message(filters.command("start"))
async def start_handler(client: Client, message):
    hits = store["stats"].incr("starts")
    markup = InlineKeyboardMarkup([
        [InlineKeyboardButton("Ping", callback_data="ping")]
    ])
    await message.reply(f"Hello from **GramRs**! (Total starts: {hits})", reply_markup=markup)


@app.on_message(filters.command("price"))
async def price_handler(client: Client, message):
    r = await api.get("/simple/price", params={"ids": "toncoin", "vs_currencies": "usd"})
    usd = r.json()["toncoin"]["usd"]
    await message.reply(f"TON: ${usd}")


@app.on_callback_query(filters.regex("^ping$"))
async def ping_callback(client: Client, query):
    await query.answer("Pong!")


app.run()
```

<details> <summary><strong>More Examples (StopTransmission, Conversations, compose &amp; Session Migration)</strong></summary>

```python
from gramrs import (
    Client,
    compose,
    filters,
    import_pyrogram_session,
    import_telethon_session,
)

# 1. Migrate existing Pyrogram or Telethon session strings
gramrs_session = import_pyrogram_session("old_pyrogram_session_string")
gramrs_session2 = import_telethon_session("old_telethon_session_string")

# 2. Instant transfer cancellation via Rust AtomicBool
async def progress(current: int, total: int, client: Client):
    if current > 5 * 1024 * 1024:
        client.stop_transmission()

# 3. Telethon-style Conversation with timeout
@app.on_message(filters.command("ask"))
async def ask_name(client: Client, message):
    async with client.conversation(message.chat.id, timeout=30) as conv:
        reply = await conv.ask("What is your name?")
        await conv.send_message(f"Nice to meet you, {reply.text}!")

# 4. Run multiple clients concurrently
async def run_all():
    await compose([bot1, bot2])
```

</details>

## Installation

Install the pre-built wheel directly from **[PyPI](https://pypi.org/project/gramrs/)** (no Rust compiler or OpenSSL needed — works out of the box on Linux `x86_64`/`aarch64`, `musllinux`, Windows `x64`/`ARM64`, macOS Intel/Apple Silicon, and **Android ARM64 / Termux**):

```bash
pip install gramrs
```

Upgrade to the latest release (or install with `uv`):

```bash
pip install --upgrade gramrs
# or
uv add gramrs
```

> **Documentation:** Explore the full interactive API reference, `gramrs.db` & `gramrs.http` guides, and complete Telegram Layer 222 TL explorer at **[https://valhalla803.github.io/gramrs/](https://www.google.com/search?q=https%3A%2F%2Fvalhalla803.github.io%2Fgramrs%2F)**.

## Building from Source

> **Prerequisites:** Rust (stable), Python `>= 3.10`, and [maturin](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2FPyO3%2Fmaturin).

```bash
# 1. Clone the repository
git clone https://github.com/valhalla803/gramrs.git
cd gramrs

# 2. Create a virtual environment and install maturin
python3 -m venv .venv
source .venv/bin/activate
pip install maturin

# 3. Build and install in optimized release mode
maturin develop --release

# 4. Verify with the test & benchmark suite
pip install fastapi uvicorn httpx
python tests/test_db_and_http.py
```

<details> <summary><strong>Fast Local Release Build &amp; Rust Tests (Optional)</strong></summary>

For faster local `--release` builds with lower RAM usage:

```bash
RUSTFLAGS="-C target-cpu=native" \
CARGO_PROFILE_RELEASE_LTO=thin \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
CARGO_PROFILE_RELEASE_STRIP=symbols \
maturin develop --release
```

Run the Rust test suite:

```bash
cargo test --workspace --exclude gramrs-py
```

</details>

## License

GramRs is free and open-source software licensed under the **[GNU General Public License v3.0](https://www.google.com/search?q=LICENSE)** (`GPL-3.0-only`).