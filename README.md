<div align="center">

<img src="assets/logo.png" alt="GramRs" width="112" height="112" />

# GramRs

**High-speed Telegram MTProto 2.0 client built from scratch in Rust with a Pyrogram drop-in Python async API.**

<p> <a href="https://github.com/valhalla803/gramrs/blob/main/LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-0288D1?style=for-the-badge" alt="License: GPL-3.0" /></a> <img src="https://img.shields.io/badge/Rust-Native-F74C00?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Native" /> <img src="https://img.shields.io/badge/Python-3.10+-3776AB?style=for-the-badge&logo=python&logoColor=white" alt="Python 3.10+" /> <img src="https://img.shields.io/badge/Telegram-Layer%20222-26A5E4?style=for-the-badge&logo=telegram&logoColor=white" alt="Telegram Layer 222" /> <img src="https://img.shields.io/badge/PyO3-0.29-29B6F6?style=for-the-badge" alt="PyO3 0.29" /> </p>

<p> <a href="#highlights">Highlights</a> &nbsp;•&nbsp; <a href="#feature-coverage">Features</a> &nbsp;•&nbsp; <a href="#architecture">Architecture</a> &nbsp;•&nbsp; <a href="#quick-start">Quick Start</a> &nbsp;•&nbsp; <a href="#building-from-source">Build</a> </p>

</div>

---

## Why GramRs?

Pure-Python Telegram clients spend heavy CPU time on TL serialization, AES-256-IGE encryption, update filtering, and HTML/Markdown parsing inside the GIL. **GramRs** moves the entire **MTProto 2.0** engine, cryptography, media pipeline, and dispatcher into native **Rust (`tokio` + `PyO3`)** — with zero dependency on `TDLib` or `grammers-client` — while keeping a razor-thin **Pyrogram drop-in** Python interface.

## Highlights

<table> <tr> <td width="50%" valign="top"> <h3>From-Scratch Rust MTProto 2.0</h3> Full custom Tokio transport, multi-DC connection pooling, automatic flood-wait &amp; gap recovery (<code>recover_gaps</code>), and complete <strong>Telegram Layer 222</strong> TL codegen. </td> <td width="50%" valign="top"> <h3>Turbo Crypto &amp; Native Parsers</h3> Custom <code>gramrs-crypto</code> AES-256-IGE with runtime <code>AES-NI</code> / <code>ARMv8 Crypto</code> detection, SRP 2FA, plus Rust-side HTML/Markdown parsing and filter evaluation. </td> </tr> <tr> <td width="50%" valign="top"> <h3>Pyrogram Drop-In API</h3> <strong>316</strong> <code>Client</code> methods &amp; properties, 22 handler decorators, multi-group dispatching, <code>on_connect</code> / <code>on_disconnect</code> hooks, <code>idle()</code>, <code>compose()</code>, and <code>Conversation</code>. </td> <td width="50%" valign="top"> <h3>Media Engine, Proxies &amp; Typing</h3> Concurrent chunked transfers, <code>stream_media()</code>, <code>AtomicBool</code>-backed <code>StopTransmission</code>, SOCKS5/HTTP proxies, Pyrogram/Telethon session migration, and full <code>gramrs.pyi</code> stubs. </td> </tr> </table>

## Feature Coverage

| Area | Status | Key Capabilities |
| :--- | :---: | :--- |
| **Core MTProto 2.0** | ✓ | Custom `gramrs-crypto`, DC pools, auto-reconnect, `recover_gaps()`, SOCKS5 / HTTP proxy |
| **Handlers & Filters** | ✓ | 22 handler decorators/classes, multi-group execution, native Rust `filters`, `on_connect` / `on_disconnect` |
| **Media & Streaming** | ✓ | Concurrent upload/download, `stream_media()`, `StopTransmission`, DC migration & file-ref refresh |
| **Telegram Layer 222** | ✓ | Checklists, Paid Media, Star Gifts & Collections, Stories & Albums, Boosts, Business Accounts, Invoices |
| **Session Migration** | ✓ | Built-in `import_pyrogram_session()` and `import_telethon_session()` |
| **IDE & Type Safety** | ✓ | Full `gramrs.pyi` stubs + `py.typed` marker for Pylance, Pyright, and MyPy (`Python 3.10–3.14`) |

## Architecture

```text
gramrs/
├── assets/
│   └── logo.png                   # GramRs project logo
├── crates/
│   ├── gramrs-crypto/src/         # AES-256-IGE (AES-NI / ARMv8), SHA-1/256, RSA, DH, KDF
│   ├── gramrs-tl-gen/src/         # Build-time TL parser & Rust code generator
│   ├── gramrs-tl/                 # Telegram Layer 222 schema (tl/api.tl) & generated RPC types
│   ├── gramrs-mtproto/src/        # Tokio MTProto 2.0 client, transport, DC pools, SRP 2FA
│   │   ├── client.rs & v4_complete.rs   # 316+ high-level & Layer 222 API methods
│   │   ├── media.rs & file_id.rs        # Chunked transfers, streaming, StopTransmission
│   │   ├── updates.rs & waiter.rs       # Gap recovery, dispatcher feed, Conversation waiters
│   │   └── formatting.rs & filters.rs   # Native Rust HTML/Markdown parser & filter engine
│   └── gramrs-py/src/             # PyO3 0.29 bindings (client, dispatcher, types, keyboards, errors)
├── python/gramrs/
│   ├── __init__.py                # Thin Python async facade (Client, idle, compose, Conversation)
│   ├── gramrs.pyi & py.typed      # Complete IDE type stubs for all 316 methods & types
│   └── types.py, handlers.py, filters.py, enums.py, errors.py
└── .github/workflows/
    └── CI.yml                     # Pre-built wheels (Linux, musl, Windows, macOS) → GitHub Releases
```

## Quick Start

```python
from gramrs import Client, filters
from gramrs.types import InlineKeyboardButton, InlineKeyboardMarkup

app = Client(
    "my_bot",
    api_id=123456,
    api_hash="your_api_hash",
    bot_token="your_bot_token",
)


@app.on_connect()
async def on_ready(client: Client):
    me = await client.get_me()
    print(f"Connected as @{me.username} ({me.id})")


@app.on_message(filters.command("start"))
async def start_handler(client: Client, message):
    markup = InlineKeyboardMarkup([
        [InlineKeyboardButton("Ping", callback_data="ping")]
    ])
    await message.reply("Hello from **GramRs**!", reply_markup=markup)


@app.on_callback_query(filters.regex("^ping$"))
async def ping_callback(client: Client, query):
    await query.answer("Pong!")


app.run()
```

<details> <summary><strong>More Examples (StopTransmission, Conversations, compose &amp; Session Migration)</strong></summary>

```python
import asyncio
from gramrs import (
    Client,
    compose,
    filters,
    import_pyrogram_session,
    import_telethon_session,
)

# 1. Migrate existing Pyrogram or Telethon sessions
import_pyrogram_session("old_pyrogram.session", "migrated.gramrs")
import_telethon_session("old_telethon.session", "migrated.gramrs")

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

# 4. Verify the installation
python -c "import gramrs; c = gramrs.Client('test', in_memory=True); print('Methods:', len([m for m in dir(c) if not m.startswith('_')]))"
```

<details> <summary><strong>Pre-built Wheels &amp; Fast Local Release Build (Optional)</strong></summary>

Install a pre-built wheel directly from **GitHub Releases** (Linux `x86_64`/`aarch64`, `musllinux`, Windows `x64`/`arm64`, macOS Intel/Apple Silicon):

```bash
pip install "https://github.com/valhalla803/gramrs/releases/download/v0.1.0/<wheel_filename>.whl"
```

For faster local `--release` builds with lower RAM and disk usage:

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