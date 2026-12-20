export interface GuideSection {
  id: string;
  title: string;
  summary: string;
  blocks: Array<
    | { type: 'paragraph'; text: string }
    | { type: 'heading'; text: string }
    | { type: 'code'; lang: string; title?: string; code: string }
    | { type: 'callout'; tone: 'info' | 'tip' | 'warn'; title: string; text: string }
    | { type: 'list'; items: string[] }
  >;
}

export const GUIDES: GuideSection[] = [
  {
    id: 'quick-start',
    title: 'Quick Start',
    summary: 'Install GramRs from PyPI and send your first MTProto request in under a minute.',
    blocks: [
      {
        type: 'paragraph',
        text: 'GramRs ships prebuilt abi3 wheels for Linux (x86_64, ARM64, musllinux), macOS (Apple Silicon & Intel), Windows (x64 & ARM64), and Android ARM64. No Rust toolchain is needed to install.',
      },
      {
        type: 'code',
        lang: 'bash',
        title: 'Install from PyPI',
        code: 'pip install gramrs',
      },
      {
        type: 'heading',
        text: 'Bot or Userbot in 15 Lines',
      },
      {
        type: 'paragraph',
        text: 'Create a Client with your Telegram api_id and api_hash from my.telegram.org. GramRs uses Pyrogram-compatible async decorators and context managers backed by a multi-threaded Tokio MTProto 2.0 core.',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'bot.py',
        code: `import asyncio
from gramrs import Client, filters

app = Client(
    "my_session",
    api_id=123456,
    api_hash="your_api_hash",
    bot_token="123456:ABC-DEF",  # omit for userbot login
)

@app.on_message(filters.command("start") & filters.private)
async def start_handler(client, message):
    await message.reply("Hello from GramRs (Rust + MTProto Layer 237)!")

@app.on_message(filters.text & filters.private)
async def echo(client, message):
    await client.send_message(message.chat.id, f"Echo: {message.text}")

app.run()`,
      },
      {
        type: 'heading',
        text: 'Resolving Chats and Inspecting Attributes',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'get_chat.py',
        code: `import asyncio
from gramrs import Client

async def main():
    async with Client("my_session", api_id=123456, api_hash="your_api_hash") as app:
        chat = await app.get_chat("telegram")
        print(chat.id, chat.title, chat.type)

asyncio.run(main())`,
      },
      {
        type: 'callout',
        tone: 'tip',
        title: 'Chat.type vs Chat.kind',
        text: 'On Python Chat objects, the chat kind is exposed as chat.type (for example "private", "group", "supergroup", or "channel"), matching Pyrogram conventions.',
      },
    ],
  },
  {
    id: 'rich-messages',
    title: 'Rich Messages (Layer 237)',
    summary: 'Send structured rich documents up to 32,768 chars with tables, math, maps, media slideshows, AI streaming drafts, ephemeral messages, and styled buttons.',
    blocks: [
      {
        type: 'paragraph',
        text: 'GramRs supports Telegram MTProto Layer 237 Rich Messages natively in Rust. A single Rich Message can hold up to 32,768 characters and render native tables, collapsible details sections, LaTeX math equations, interactive maps, task checklists, localized timestamps, embedded photo/document slideshows and collages, live AI streaming drafts, and colored inline buttons.',
      },
      {
        type: 'callout',
        tone: 'info',
        title: 'Bot vs. User Account Availability',
        text: 'Telegram allows bots to send Rich Messages for free in private chats, groups, and channels. User accounts (userbots) require an active Telegram Premium subscription (otherwise Telegram returns 400 RICH_MESSAGE_UNSUPPORTED).',
      },
      {
        type: 'heading',
        text: 'Sending & Replying with Markdown or HTML',
      },
      {
        type: 'paragraph',
        text: 'Use client.send_rich_message(...), message.reply_rich(...), or client.edit_rich_message(...) with either markdown= or html=. Set rtl=True for Arabic/Hebrew right-to-left layout and noautolink=True to disable automatic link/entity detection.',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'rich_showcase.py',
        code: `import time
from gramrs import Client, InlineKeyboardButton, InlineKeyboardMarkup, filters

@app.on_message(filters.command("rich"))
async def rich_showcase(client, message):
    now_unix = int(time.time())
    md = f'''# 🚀 Rich Messages Showcase

Regular text with ==yellow highlight==, ||spoiler||, 2<sup>10</sup>, H<sub>2</sub>O,
and localized time: <tg-time unix="{now_unix}" format="wDT">now</tg-time>.

## Math (LaTeX)
$$E = mc^2 \\quad \\sum_{{i=1}}^{{n}} i = \\frac{{n(n+1)}}{{2}}$$

## Checklist
- [x] MTProto Layer 237
- [x] Rich Messages & Styled Buttons
- [ ] Deploy v0.6.0

<table bordered striped compact>
  <caption>Performance Comparison</caption>
  <tr><th>Feature</th><th>Standard</th><th>Rich Messages</th></tr>
  <tr><td>Max Length</td><td>4,096 chars</td><td><b>32,768 chars</b></td></tr>
  <tr><td>Tables & Maps</td><td>No</td><td>Native</td></tr>
</table>

<details>
<summary>Expandable Details Section</summary>

Supports full **Markdown** and fenced code blocks inside collapsible panels.
</details>

<blockquote expandable>Long expandable blockquote for logs or transcripts.</blockquote>

<tg-map lat="30.5085" long="47.7804" zoom="13"/>

---
<footer>Sent via GramRs • Pure Rust MTProto Layer 237</footer>
'''
    kb = InlineKeyboardMarkup([[
        InlineKeyboardButton("Confirm", callback_data="ok", style="success"),
        InlineKeyboardButton("Copy ID", copy_text=str(message.chat.id), style="primary"),
        InlineKeyboardButton("Delete", callback_data="del", style="danger"),
    ]])
    await message.reply_rich(markdown=md, rtl=False, buttons=kb)`,
      },
      {
        type: 'heading',
        text: 'Embedding Photos & Files (Slideshow, Collage, Figure)',
      },
      {
        type: 'paragraph',
        text: 'Pass a files={key: source} dictionary to attach Telegram media directly inside <tg-slideshow>, <tg-collage>, or <figure> tags. Each source value can be either an existing Telegram file_id OR a local file path on disk (GramRs automatically uploads local photos and documents via messages.uploadMedia).',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'rich_media_gallery.py',
        code: `@app.on_message(filters.command("id"))
async def profile_card(client, message):
    photos = await client.get_chat_photos(message.from_user.id, limit=6)
    files = {}
    imgs = []
    for i, p in enumerate(photos):
        if p.file_id:
            files[f"p{i}"] = p.file_id
            imgs.append(f'<img src="tg://photo?id=p{i}"/>')

    # Local files on disk also work seamlessly:
    # files["local0"] = "chart.png"
    html = f'''
<h2>Profile Card</h2>
<tg-slideshow>{''.join(imgs)}<figcaption>Account Photos</figcaption></tg-slideshow>
<footer>User ID: {message.from_user.id}</footer>
'''
    await message.reply_rich(html=html, files=files or None)`,
      },
      {
        type: 'heading',
        text: 'Live AI Streaming Drafts & Stop Handling',
      },
      {
        type: 'paragraph',
        text: 'In private chats, stream incremental AI responses with send_rich_message_draft(...) using the same random_id across updates. Wrap reasoning text in <tg-thinking>...</tg-thinking> (supported in drafts only), enable can_stop=True to show Telegram\'s Stop button, and listen for @app.on_stopped_message_generation() to abort generation immediately. Always finalize with send_rich_message(...) so the completed reply persists.',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'ai_streaming_draft.py',
        code: `import asyncio, random

stopped_drafts = set()

@app.on_stopped_message_generation()
async def on_stop(client, ev):
    # ev.user_id, ev.chat_id, ev.draft_id, ev.top_msg_id
    stopped_drafts.add(ev.draft_id)

@app.on_message(filters.command("ask") & filters.private)
async def ask_ai(client, message):
    draft_id = random.randint(1, 2**62)
    await client.send_rich_message_draft(
        message.chat.id,
        draft_id,
        html="<tg-thinking>Analyzing your request...</tg-thinking>",
        can_stop=True,
        keep_on_stop=True,
    )

    chunks = ["## Answer\\n", "Step 1: Connect via MTProto.\\n", "Step 2: Stream tokens live."]
    acc = ""
    for chunk in chunks:
        await asyncio.sleep(0.6)
        if draft_id in stopped_drafts:
            stopped_drafts.discard(draft_id)
            break
        acc += chunk
        await client.send_rich_message_draft(
            message.chat.id, draft_id, markdown=acc, can_stop=True
        )

    await message.reply_rich(markdown=acc or "Generation stopped.")`,
      },
      {
        type: 'heading',
        text: 'Programmatic Blocks & Reading Incoming Rich Messages',
      },
      {
        type: 'paragraph',
        text: 'When generating structured reports dynamically without escaping HTML/Markdown, pass blocks=[...] directly. On incoming messages, message.has_rich_message indicates a Rich Message, message.text automatically contains a flattened plain-text representation, and message.rich_message returns the full parsed dictionary (rtl, part, blocks).',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'programmatic_blocks.py',
        code: `await message.reply_rich(
    blocks=[
        {"type": "heading1", "text": "System Status"},
        {
            "type": "table",
            "title": "Nodes",
            "bordered": True,
            "striped": True,
            "compact": True,
            "rows": [["Node", "Latency"], ["DC2", "18ms"], ["DC4", "22ms"]],
        },
        {
            "type": "task_list",
            "items": [
                {"text": "MTProto Layer 237", "checked": True},
                {"text": "Rich Blocks API", "checked": True},
            ],
        },
        {"type": "divider"},
        {"type": "footer", "text": "Generated programmatically"},
    ]
)

# Inspect incoming Rich Messages:
@app.on_message()
async def inspect_rich(client, message):
    if message.has_rich_message and message.rich_message:
        for block in message.rich_message["blocks"]:
            print(block["type"], block.get("text"))`,
      },
      {
        type: 'heading',
        text: 'Ephemeral Messages & Inline Query Rich Results',
      },
      {
        type: 'paragraph',
        text: 'Send group messages visible only to a single user with send_ephemeral_message(...) and edit_ephemeral_message(...) (supporting both plain text and Rich Messages). For inline bots (@bot query), pass rich_markdown, rich_html, or rich_blocks to InlineQueryResultArticle and update sent inline messages with edit_inline_rich_message(...).',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'ephemeral_and_inline_rich.py',
        code: `from gramrs import InlineQueryResultArticle

# Ephemeral Rich Message visible only to message.from_user.id inside a group
await client.send_ephemeral_message(
    chat_id=message.chat.id,
    user_id=message.from_user.id,
    markdown="**Private group hint:** Only you can see this message.",
)

# Return a Rich Message from an Inline Query
@app.on_inline_query()
async def inline_handler(client, iq):
    await iq.answer([
        InlineQueryResultArticle(
            id="report_1",
            title="Send Rich Report",
            description="Native table + summary",
            rich_markdown="## Live Report\\n| Metric | Value |\\n|---|---|\\n| Layer | 237 |",
        )
    ])`,
      },
      {
        type: 'heading',
        text: 'Supported HTML / Markdown Elements & Button Styles',
      },
      {
        type: 'list',
        items: [
          'Media blocks: <tg-slideshow>, <tg-collage>, <figure><img src="tg://photo?id=..." tg-spoiler/><figcaption>...<cite>Credit</cite></figcaption></figure>.',
          'Layout & tables: <table bordered striped compact> (up to 20 columns with <caption>), <details><summary>...</summary>...</details>, <blockquote expandable>, <footer>, and task lists (- [x] / - [ ]).',
          'Rich inline syntax: ==highlight==, ||spoiler||, <sup> / <sub>, LaTeX math ($...$ and $$...$$), <tg-time unix="..." format="wDT">, <tg-map lat="..." long="..." zoom="13"/>, and <tg-thinking> (drafts only).',
          'Styled buttons: InlineKeyboardButton(..., style="primary" | "danger" | "success", icon_custom_emoji_id=123456789).',
        ],
      },
    ],
  },
  {
    id: 'lifecycle',
    title: 'Lifecycle & Handlers',
    summary: 'Manage single or multiple clients with start/stop, idle(), compose(), and handler priority groups.',
    blocks: [
      {
        type: 'heading',
        text: 'Single Client with app.run() or async with',
      },
      {
        type: 'paragraph',
        text: 'For bots that listen for updates indefinitely, call app.run() at the top level. For scripts that execute a sequence of RPC calls and exit cleanly, use async with Client(...):.',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'Running Multiple Clients Together',
        code: `import asyncio
from gramrs import Client, compose

bot_a = Client("bot_a", api_id=123456, api_hash="hash", bot_token="TOKEN_A")
bot_b = Client("bot_b", api_id=123456, api_hash="hash", bot_token="TOKEN_B")

async def main():
    await compose([bot_a, bot_b])

asyncio.run(main())`,
      },
      {
        type: 'heading',
        text: 'Handler Groups & Propagation Control',
      },
      {
        type: 'paragraph',
        text: 'Handlers are dispatched by integer group order (lower numbers run first, default is 0). Raise StopPropagation to prevent handlers in higher-numbered groups from firing, or ContinuePropagation to allow another handler in the same group to run.',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'Priority Groups',
        code: `from gramrs import filters
from gramrs.errors import StopPropagation

@app.on_message(filters.private, group=-1)
async def audit_logger(client, message):
    print(f"[AUDIT] {message.from_user.id}: {message.text}")
    # Do not raise StopPropagation so group 0 still runs

@app.on_message(filters.command("admin"), group=0)
async def admin_guard(client, message):
    if message.from_user.id not in ADMIN_IDS:
        await message.reply("Unauthorized.")
        raise StopPropagation`,
      },
    ],
  },
  {
    id: 'media',
    title: 'Media & Transfers',
    summary: 'Stream uploads and downloads at native Rust speed with progress callbacks and StopTransmission.',
    blocks: [
      {
        type: 'paragraph',
        text: 'Media encryption (AES-256-IGE with hardware AES-NI / ARMv8 Crypto extensions) and chunked DC transfers run completely inside the Rust Tokio runtime without holding the Python GIL.',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'Downloading with Progress and Cancellation',
        code: `from gramrs.errors import StopTransmission

async def on_progress(current: int, total: int):
    pct = (current / total) * 100 if total else 0
    print(f"Downloaded {pct:.1f}% ({current}/{total} bytes)")
    if current > 50 * 1024 * 1024:
        # Abort transfers larger than 50 MB cleanly
        raise StopTransmission()

path = await app.download_media(message, file_name="downloads/", progress=on_progress)`,
      },
      {
        type: 'heading',
        text: 'Streaming Media Chunks',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'Async Chunk Iterator',
        code: `async for chunk in app.stream_media(message):
    # Process raw bytes as they arrive from Telegram DC
    hasher.update(chunk)`,
      },
    ],
  },
  {
    id: 'conversations',
    title: 'Conversations & Filters',
    summary: 'Compose bitwise filters and build interactive multi-step prompts with ask() and wait_for_message().',
    blocks: [
      {
        type: 'heading',
        text: 'Composable Filters',
      },
      {
        type: 'paragraph',
        text: 'Combine built-in filters using & (AND), | (OR), and ~ (NOT), or wrap custom async predicates with filters.create().',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'Custom & Bitwise Filters',
        code: `from gramrs import filters

is_vip = filters.create(lambda _, __, m: m.from_user and m.from_user.id in VIP_IDS)

@app.on_message(filters.private & (filters.text | filters.photo) & ~filters.bot & is_vip)
async def vip_handler(client, message):
    await message.reply("VIP message received.")`,
      },
      {
        type: 'heading',
        text: 'Interactive Prompts',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'Multi-Step Conversation',
        code: `@app.on_message(filters.command("register") & filters.private)
async def register(client, message):
    reply = await client.ask(
        message.chat.id,
        "Send your display name (30s timeout):",
        timeout=30,
    )
    await message.reply(f"Registered as {reply.text}!")`,
      },
    ],
  },
  {
    id: 'sessions',
    title: 'Sessions, Migration & Proxies',
    summary: 'SQLite WAL sessions, string sessions, automatic Pyrogram/Telethon session import, and SOCKS5/MTProxy support.',
    blocks: [
      {
        type: 'heading',
        text: 'Exporting and Using String Sessions',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'Stateless String Session',
        code: `async with Client("my_session", api_id=123456, api_hash="hash") as app:
    session_str = await app.export_session_string()

# Later, run without a local .session file:
stateless = Client(
    "memory_client",
    api_id=123456,
    api_hash="hash",
    session_string=session_str,
    in_memory=True,
)`,
      },
      {
        type: 'heading',
        text: 'Proxy Configuration',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'SOCKS5 / HTTP / MTProxy',
        code: `app = Client(
    "proxied_session",
    api_id=123456,
    api_hash="hash",
    proxy={
        "scheme": "socks5",
        "hostname": "127.0.0.1",
        "port": 1080,
        "username": "optional",
        "password": "optional",
    },
)`,
      },
      {
        type: 'callout',
        tone: 'info',
        title: 'Zero Unsafe Memory & WAL Locking',
        text: 'GramRs stores sessions in SQLite with WAL mode enabled and raises SessionLockedError immediately if two processes open the same session file concurrently.',
      },
    ],
  },
  {
    id: 'errors-guide',
    title: 'Error Handling',
    summary: 'Catch typed Rust-native MTProto exceptions including FloodWait, BadRequest, and Forbidden.',
    blocks: [
      {
        type: 'paragraph',
        text: 'Every Telegram RPC error is mapped in Rust to a typed Python exception under gramrs.errors. FloodWait errors below your configured sleep_threshold are waited out automatically by the runtime.',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'Handling FloodWait and Permissions',
        code: `import asyncio
from gramrs.errors import FloodWait, ChatWriteForbidden, RPCError

try:
    await app.send_message(chat_id, "Broadcast update")
except FloodWait as e:
    wait_seconds = getattr(e, "value", 10)
    await asyncio.sleep(wait_seconds)
    await app.send_message(chat_id, "Broadcast update")
except ChatWriteForbidden:
    print("Missing permission to post in this chat.")
except RPCError as e:
    print(f"Telegram RPC error: {e}")`,
      },
    ],
  },
  {
    id: 'database',
    title: 'Embedded Database (redb)',
    summary: 'Pure-Rust ACID key-value & multimap storage built directly into GramRs via `from gramrs import db`.',
    blocks: [
      {
        type: 'paragraph',
        text: 'GramRs ships with a complete pure-Rust wrapper around redb: copy-on-write B+Trees, MVCC concurrent readers, crash-safe ACID transactions, native Rust binary serialization for Python objects, and persistent savepoints — with zero external server or C dependencies.',
      },
      {
        type: 'code',
        lang: 'python',
        title: 'Quick Start: Tables, Prefix Scans & Atomic Counters',
        code: `from gramrs import db

with db.open("bot_data.redb") as store:
    users = store["users"]
    users[1001] = {"name": "Alice", "role": "admin", "score": 99.5}
    users.set_many({"cfg:lang": "en", "cfg:theme": "dark"})

    print(users[1001])                     # {'name': 'Alice', ...}
    print(users.items(prefix="cfg:"))      # [('cfg:lang', 'en'), ('cfg:theme', 'dark')]
    print(users.incr("visits", delta=1))   # atomic counter`,
      },
      {
        type: 'code',
        lang: 'python',
        title: 'ACID Transactions, Multimap & Savepoints',
        code: `from gramrs import db

with db.open("bot_data.redb") as store:
    # Multi-table atomic write transaction (auto-commits or rolls back on error)
    with store.write() as tx:
        tx.set("balances", 1001, 500)
        tx.set("balances", 1002, 250)
        tx.incr("stats", "transfers")

    # 1-to-many multimap table (e.g. tags, chat roles, secondary indexes)
    tags = store.multimap("tags")
    tags.insert("post:1", "rust")
    tags.insert("post:1", "telegram")
    print(tags.get("post:1"))  # ['rust', 'telegram']

    # Persistent snapshot & rollback
    sp = store.savepoint()
    store["balances"][1001] = 0
    store.restore_savepoint(sp)`,
      },
      {
        type: 'callout',
        tone: 'tip',
        title: 'Maximum Throughput Mode',
        text: 'For bulk ingestion or raw binary caches, pass cache_size=256*1024*1024, raw=True, and store.write(durability="none") to reach >1.5M ops/sec scans and >250K ops/sec writes directly from Python.',
      },
    ],
  },
  {
    id: 'http-client',
    title: 'HTTP Client (reqwest + rustls)',
    summary: 'Built-in pure-Rust async HTTP/2 client with zero OpenSSL dependencies',
    blocks: [
      {
        type: 'paragraph',
        text: 'GramRs bundles a high-speed async HTTP client exposed as gramrs.http, powered by reqwest + rustls-tls (zero OpenSSL, 100% compatible with Linux, macOS, Windows, musllinux, and Android/Termux). It provides connection pooling (Keep-Alive), HTTP/2 multiplexing, automatic gzip/brotli/deflate decompression, cookies, HTTP/SOCKS5 proxies, multipart uploads, streaming downloads directly to disk in Rust, and a built-in pure-Rust JSON codec.',
      },
      {
        type: 'heading',
        text: 'Bot Example: Calling External APIs',
      },
      {
        type: 'code',
        title: 'bot_api.py',
        lang: 'python',
        code: `from gramrs import Client, filters, http

app = Client("api_bot", api_id=123456, api_hash="...", bot_token="...")

# Reuse a pooled HTTP/2 Session for maximum speed across bot requests
api = http.Session(
    base_url="https://api.coingecko.com/api/v3",
    headers={"Accept": "application/json"},
    timeout=15.0,
)

@app.on_message(filters.command("price"))
async def price_cmd(client, message):
    coin = message.text.split(maxsplit=1)[1] if len(message.text.split()) > 1 else "toncoin"
    r = await api.get("/simple/price", params={"ids": coin, "vs_currencies": "usd"})
    r.raise_for_status()
    price = r.json().get(coin, {}).get("usd")
    await message.reply(f"{coin.upper()}: \${price}" if price else "Coin not found.")

app.run()`,
      },
      {
        type: 'heading',
        text: 'Streaming Remote Files Directly to Disk',
      },
      {
        type: 'code',
        title: 'bot_download.py',
        lang: 'python',
        code: `import os, tempfile
from gramrs import http

@app.on_message(filters.command("fetch"))
async def fetch_file(client, message):
    url = message.text.split(maxsplit=1)[1].strip()
    out = os.path.join(tempfile.gettempdir(), "remote_file.bin")
    info = await http.download(url, out, timeout=120.0)
    await client.send_document(
        message.chat.id,
        out,
        caption=f"Downloaded {info['bytes']:,} bytes in {info['elapsed']:.2f}s",
    )
    os.remove(out)`,
      },
      {
        type: 'callout',
        tone: 'tip',
        title: 'Automated CI Verification & Benchmarks',
        text: 'Every push to GitHub runs tests/test_db_and_http.py against the freshly built release wheel — verifying gramrs.db, gramrs.http (GET/POST/JSON/multipart/cookies/streaming download), and publishing live benchmark tables directly in the GitHub Actions Step Summary.',
      },
    ],
  },
  {
    id: 'crypto',
    title: 'Cryptography (Pure Rust)',
    summary: 'Full AEAD, Fernet, RSA, ECC, X.509, JWT, Passwords & Telegram Auth — zero OpenSSL.',
    blocks: [
      {
        type: 'paragraph',
        text: 'GramRs ships a complete, audited Pure-Rust cryptography suite exposed as `from gramrs import crypto`. It replaces heavy C/OpenSSL dependencies with native RustCrypto, dalek-cryptography, BLAKE3, and x509-parser wheels that install cleanly across all 10 platforms (including Android Termux and Windows ARM64) and release the Python GIL automatically on large payloads.',
      },
      {
        type: 'callout',
        tone: 'tip',
        title: '100% Wire-Compatible Fernet & Hardened Defaults',
        text: 'gramrs.crypto.Fernet is bidirectionally wire-compatible with cryptography.fernet.Fernet (Encrypt-then-MAC with 60s future clock-skew protection). Ed25519 uses strict verification (verify_strict), X25519 rejects low-order all-zero shared secrets, and JWT enforces strict algorithm pinning and canonical low-S ES256.',
      },
      {
        type: 'heading',
        text: 'Authenticated Encryption (AES-GCM, ChaCha20, Fernet, SecretBox)',
      },
      {
        type: 'code',
        title: 'symmetric_aead.py',
        lang: 'python',
        code: `from gramrs import crypto

# 1. AES-256-GCM (auto-nonce seal/open or explicit nonce + AAD)
aes = crypto.AesGcm(crypto.AesGcm.generate_key(256))
sealed = aes.seal(b"session payload", aad=b"user:42")
assert aes.open(sealed, aad=b"user:42") == b"session payload"

# 2. XChaCha20-Poly1305 & high-level SecretBox (TTL checked after AEAD verify)
box = crypto.SecretBox(crypto.SecretBox.generate_key())
token = box.encrypt(b"api-secret")
assert box.decrypt(token, ttl=300) == b"api-secret"

# 3. Standard Fernet (100% compatible with cryptography.fernet.Fernet)
fernet = crypto.Fernet(crypto.Fernet.generate_key())
ftok = fernet.encrypt(b"portable encrypted token")
assert fernet.decrypt(ftok, ttl=60) == b"portable encrypted token"`,
      },
      {
        type: 'heading',
        text: 'Asymmetric Keys (RSA, Ed25519, X25519, P-256, secp256k1)',
      },
      {
        type: 'code',
        title: 'asymmetric_keys.py',
        lang: 'python',
        code: `from gramrs import crypto

# RSA-2048 OAEP encryption + PSS signing + PEM/DER export
rsa_sk = crypto.RsaPrivateKey.generate(2048)
rsa_pk = crypto.RsaPublicKey.from_pem(rsa_sk.public_key().to_pem())
ct = rsa_pk.encrypt_oaep(b"secret key")
assert rsa_sk.decrypt_oaep(ct) == b"secret key"
sig = rsa_sk.sign_pss(b"payload")
assert rsa_pk.verify_pss(b"payload", sig)

# Ed25519 fast signing (strict verification) & X25519 ECDH
ed_sk = crypto.Ed25519PrivateKey.generate()
assert ed_sk.public_key().verify(b"msg", ed_sk.sign(b"msg"))

alice = crypto.X25519PrivateKey.generate()
bob = crypto.X25519PrivateKey.generate()
assert alice.diffie_hellman(bob.public_key()) == bob.diffie_hellman(alice.public_key())

# NIST P-256 & secp256k1 (ECDSA + ECDH + PKCS#8 PEM)
p256_sk = crypto.P256PrivateKey.generate()
assert p256_sk.public_key().verify(b"tx", p256_sk.sign(b"tx"))`,
      },
      {
        type: 'heading',
        text: 'Passwords, KDFs & Streaming Multi-GB Hashing',
      },
      {
        type: 'code',
        title: 'kdf_and_hashing.py',
        lang: 'python',
        code: `from gramrs import crypto

# Argon2id & bcrypt password hashing
phc = crypto.argon2_hash("correct-horse-battery-staple")
assert crypto.argon2_verify("correct-horse-battery-staple", phc)

bc = crypto.bcrypt_hash("legacy-password", cost=12)
assert crypto.bcrypt_verify("legacy-password", bc)

# Key derivation (HKDF, PBKDF2, scrypt)
subkey = crypto.hkdf_sha256(b"master-key", salt=b"salt", info=b"session-v1", length=32)

# Streaming Hasher (sha256, sha3_256, blake2b, blake3, etc.)
h = crypto.Hasher("blake3")
with open("large_file.bin", "rb") as f:
    for chunk in iter(lambda: f.read(65536), b""):
        h.update(chunk)
print("BLAKE3:", h.hexdigest())`,
      },
      {
        type: 'heading',
        text: 'JWT (HS256/HS512/EdDSA/RS256/ES256), X.509 & Telegram Auth',
      },
      {
        type: 'code',
        title: 'jwt_x509_telegram.py',
        lang: 'python',
        code: `from gramrs import crypto

# JWT with EdDSA (also supports HS256, HS512, RS256, ES256)
ed_sk = crypto.Ed25519PrivateKey.generate()
jwt_token = crypto.jwt_encode({"sub": "user_42", "role": "admin"}, ed_sk, alg="EdDSA", exp_seconds=3600)
claims = crypto.jwt_decode(jwt_token, ed_sk.public_key(), alg="EdDSA")

# Self-signed X.509 v3 Ed25519 cert + PEM/DER parser
cert = crypto.generate_self_signed_cert("api.example.com", san_dns=["api.example.com"], valid_days=365)
info = crypto.parse_x509_cert(cert["cert_pem"])
print(info["subject"], info["sha256_fingerprint"])

# Verify Telegram Mini App initData (constant-time HMAC + auth_date freshness)
verified = crypto.verify_webapp_init_data(init_data_str, bot_token="123456:ABC...", max_age=86400)
print("Telegram user:", verified["user"])`,
      },
    ],
  },
  {
    id: 'browser',
    title: 'Headless Browser (Pure Rust)',
    summary:
      'Drive JavaScript-rendered pages, SPAs, DOM actions, stealth mode, cookies, screenshots, and PDFs over Chrome DevTools Protocol (`chromiumoxide`) with one-line auto-install and `gramrs.http` handoff.',
    blocks: [
      {
        type: 'paragraph',
        text: 'GramRs includes a focused, Pure-Rust CDP browser module exposed as `from gramrs import browser` — built for dynamic JavaScript sites where raw HTTP is not enough. Calling `await browser.launch()` automatically detects Chrome, Chromium, Brave, or Edge on your system, and if none is installed, downloads Chrome for Testing (`chrome-headless-shell`) for your OS using `gramrs.http`.',
      },
      {
        type: 'heading',
        text: 'One-Line Launch, JS Waits & DOM Interaction',
      },
      {
        type: 'code',
        title: 'browser_quickstart.py',
        lang: 'python',
        code: `import asyncio
from gramrs import browser

async def main():
    # One-line launch: auto-detects Chrome/Chromium/Brave/Edge or downloads automatically
    async with await browser.launch(headless=True, stealth=True) as b:
        page = await b.new_page("https://example.com")

        # Wait for dynamic JS / SPA state
        await page.wait_for_selector("h1", timeout=10.0)
        title = await page.title()

        # Execute JS expressions or async functions with Python args
        data = await page.evaluate_function(
            "async (sel) => Array.from(document.querySelectorAll(sel), el => el.textContent)",
            ["a"],
        )
        print(title, data)

        # Capture PNG or PDF bytes (ready to send directly via Telegram!)
        png_bytes = await page.screenshot(full_page=True)
        pdf_bytes = await page.pdf(print_background=True)

asyncio.run(main())`,
      },
      {
        type: 'heading',
        text: 'Pass JS Challenges & Hand Off to gramrs.http',
      },
      {
        type: 'code',
        title: 'browser_to_http.py',
        lang: 'python',
        code: `from gramrs import browser

async def scrape_with_session(url: str, api_url: str):
    async with await browser.launch(stealth=True) as b:
        page = await b.new_page(url)
        await page.wait_for_function("document.cookie.includes('session')", timeout=15.0)

        # Transfer cookies + User-Agent directly into a Pure-Rust gramrs.http.Session
        session = await browser.to_http_session(page)
        resp = await session.get(api_url)
        return resp.json()`,
      },
      {
        type: 'heading',
        text: 'Connect to an Existing Browser (Remote Debugging)',
      },
      {
        type: 'code',
        title: 'browser_connect.py',
        lang: 'python',
        code: `from gramrs import browser

# Connect to Chrome/Brave started with --remote-debugging-port=9222
async with await browser.connect("http://127.0.0.1:9222") as b:
    page = await b.new_page("https://example.com")
    print(await page.title())`,
      },
    ],
  },
];
