"""GramRs — High-speed Rust-native Telegram MTProto 2.0 client with Pyrogram Drop-In syntax."""

from __future__ import annotations

import asyncio
import getpass
import importlib
import inspect
import signal
from pathlib import Path
from typing import Any, AsyncIterator, Awaitable

def _ensure_android_libpython() -> None:
    """Ensure Android/Termux dynamic linker finds `libpython3.so` beside `gramrs.abi3.so`."""
    import os
    import sys
    import sysconfig

    is_termux = bool(os.environ.get("TERMUX_VERSION")) or "com.termux" in os.environ.get("PREFIX", "")
    is_android = sys.platform == "android" or is_termux or hasattr(sys, "getandroidapilevel")
    if not is_android:
        return

    ldlibrary = sysconfig.get_config_var("LDLIBRARY")
    libdir = sysconfig.get_config_var("LIBDIR")
    prefix = os.environ.get("PREFIX", "")

    candidates: list[str] = []
    if ldlibrary:
        if libdir:
            candidates.append(os.path.join(libdir, ldlibrary))
        if prefix:
            candidates.append(os.path.join(prefix, "lib", ldlibrary))
    ver = f"libpython{sys.version_info.major}.{sys.version_info.minor}.so"
    if prefix:
        candidates.append(os.path.join(prefix, "lib", ver))
    if libdir:
        candidates.append(os.path.join(libdir, ver))

    target = next((p for p in candidates if os.path.isfile(p)), None)
    if not target:
        return

    pkg_link = os.path.join(os.path.dirname(os.path.abspath(__file__)), "libpython3.so")
    try:
        if os.path.islink(pkg_link):
            if os.readlink(pkg_link) != target:
                os.unlink(pkg_link)
                os.symlink(target, pkg_link)
        elif not os.path.exists(pkg_link):
            os.symlink(target, pkg_link)
    except OSError:
        pass


_ensure_android_libpython()

from . import browser, crypto, db, enums, errors, filters, handlers, http, types
from .gramrs import (
    BotCommand,
    Button,
    CallbackQuery,
    Chat,
    ChatJoinRequest,
    ChatMember,
    ChatMemberUpdated,
    ChatPermissions,
    ChatPrivileges,
    Client as _RustClient,
    DeletedMessages,
    StoppedMessageGeneration,
    Dialog,
    ForceReply,
    ForumTopic,
    InlineKeyboard,
    InlineKeyboardButton,
    InlineKeyboardMarkup,
    InlineQuery,
    InlineQueryResultArticle,
    InputMedia,
    InviteLink,
    KeyboardButton,
    Media,
    Message,
    MessageReaction,
    Poll,
    PollOption,
    QrLogin,
    ReplyKeyboardMarkup,
    ReplyKeyboardRemove,
    SentCode,
    User,
    aes_ige_decrypt,
    aes_ige_encrypt,
    parse_html,
    parse_markdown,
    import_pyrogram_session,
    import_telethon_session,
    AdminLogEvent,
    Authorization,
    AvailableEffect,
    Birthday,
    Boost,
    BoostsStatus,
    BotInfo,
    BusinessChatLink,
    BusinessConnection,
    EmojiStatus,
    Folder,
    FolderInvite,
    FoundContacts,
    GiftCode,
    InlineBotResult,
    InlineBotResults,
    MessageViews,
    MyBoost,
    Photo,
    QuickReply,
    ReadParticipant,
    SavedStarGift,
    StarGift,
    StarsBalance,
    StarsTransaction,
    StickerSet,
    Story,
    StoryAlbum,
    TranscribedAudio,
    ChatBoost,
    ChatInviteImporter,
    ChosenInlineResult,
    DeletedBusinessMessages,
    GlobalPrivacySettings,
    PaymentForm,
    PreCheckoutQuery,
    PrivacyRule,
    ShippingQuery,
    StarGiftCollection,
    StoryView,
    UploadedFileInfo,
)


class _AsyncList:
    """Dual-mode helper supporting BOTH `await app.get_dialogs()` and `async for d in app.get_dialogs():`."""

    def __init__(self, coro: Awaitable[list[Any]]):
        self._coro = coro
        self._items: list[Any] | None = None
        self._idx = 0

    def __await__(self):
        return self._coro.__await__()

    def __aiter__(self) -> _AsyncList:
        return self

    async def __anext__(self) -> Any:
        if self._items is None:
            self._items = await self._coro
        if self._idx >= len(self._items):
            raise StopAsyncIteration
        item = self._items[self._idx]
        self._idx += 1
        return item


async def idle() -> None:
    """Pyrogram-compatible `await idle()` — blocks until SIGINT or SIGTERM is received."""
    loop = asyncio.get_running_loop()
    stop_event = asyncio.Event()
    for sig in (signal.SIGINT, signal.SIGTERM):
        try:
            loop.add_signal_handler(sig, stop_event.set)
        except (NotImplementedError, RuntimeError):
            pass
    try:
        await stop_event.wait()
    except (KeyboardInterrupt, asyncio.CancelledError):
        pass


class Conversation:
    """Telethon-style async conversation context manager backed by Rust's WaiterRegistry."""

    def __init__(self, client: Client, chat: Any, timeout: int = 60, user_id: int | None = None):
        self._client = client
        self._chat = chat
        self._timeout = timeout
        self._user_id = user_id

    async def __aenter__(self) -> Conversation:
        return self

    async def __aexit__(self, exc_type: Any, exc: Any, tb: Any) -> bool:
        return False

    async def send_message(self, text: str, **kwargs: Any) -> Message:
        return await self._client.send_message(self._chat, text, **kwargs)

    async def get_response(
        self,
        *,
        timeout: int | None = None,
        filters: Any = None,
        kind: str = "message_or_callback",
    ) -> Any:
        return await self._client.wait_for(
            chat=self._chat,
            user_id=self._user_id,
            filters=filters,
            timeout=self._timeout if timeout is None else timeout,
            kind=kind,
        )

    async def ask(
        self,
        text: str,
        *,
        timeout: int | None = None,
        filters: Any = None,
        reply_markup: Any = None,
        buttons: Any = None,
        parse_mode: str | None = None,
    ) -> Any:
        return await self._client.ask(
            self._chat,
            text,
            timeout=self._timeout if timeout is None else timeout,
            filters=filters,
            user_id=self._user_id,
            reply_markup=reply_markup,
            buttons=buttons,
            parse_mode=parse_mode,
        )


class Client(_RustClient):
    """Rust-powered Telegram MTProto 2.0 client with Pyrogram Drop-In syntax."""

    _plugins_loaded: bool = False
    _dispatch_task: asyncio.Task[None] | None = None

    def _load_plugins(self) -> None:
        if self._plugins_loaded or not self.plugins:
            return
        self._plugins_loaded = True
        cfg = self.plugins
        if not isinstance(cfg, dict) or "root" not in cfg:
            return
        root_pkg = str(cfg["root"])
        include = set(cfg.get("include") or [])
        exclude = set(cfg.get("exclude") or [])
        root_path = Path(*root_pkg.split("."))
        if not root_path.exists():
            return
        for py_file in sorted(root_path.rglob("*.py")):
            if py_file.name.startswith("_"):
                continue
            rel = py_file.relative_to(root_path).with_suffix("")
            mod_rel = ".".join(rel.parts)
            if include and mod_rel not in include:
                continue
            if mod_rel in exclude:
                continue
            mod = importlib.import_module(f"{root_pkg}.{mod_rel}")
            for _, obj in inspect.getmembers(mod):
                h_list = getattr(obj, "handlers", None)
                if h_list:
                    for handler, group in h_list:
                        self.add_handler(handler, group=group)

    def add_handler(self, handler: handlers.Handler, group: int = 0) -> tuple[handlers.Handler, int]:
        """Pyrogram-compatible `app.add_handler(MessageHandler(fn, filters), group=0)`."""
        self._register_handler(handler._kind, handler.callback, handler.filters, group)
        return (handler, group)

    def remove_handler(self, handler: Any, group: int = 0) -> bool:
        cb = handler.callback if isinstance(handler, handlers.Handler) else handler
        return super().remove_handler(cb, group)

    async def _fire_lifecycle(self, kind: str) -> None:
        """Invokes all registered `@app.on_connect()` or `@app.on_disconnect()` callbacks."""
        for cb, _ in self._lifecycle_handlers(kind):
            try:
                sig = inspect.signature(cb)
                params = list(sig.parameters.values())
                takes_arg = any(
                    p.kind
                    in (
                        inspect.Parameter.POSITIONAL_ONLY,
                        inspect.Parameter.POSITIONAL_OR_KEYWORD,
                        inspect.Parameter.VAR_POSITIONAL,
                    )
                    for p in params
                )
                res = cb(self) if takes_arg else cb()
                if inspect.isawaitable(res):
                    await res
            except Exception as exc:
                print(f"[GramRs {kind} handler error] {exc!r}")

    async def start(self) -> Client:
        """Connects, signs in (bot token or interactive userbot phone+2FA), loads plugins, starts the background dispatcher, and returns self."""
        self._load_plugins()
        await self.connect()
        if self.bot_token:
            await self.sign_in_bot(self.bot_token)
        elif self.self_id == 0:
            phone = self.phone_number or input("Enter phone number (e.g. +9647XXXXXXXXX): ").strip()
            sent = await self.send_code(phone)
            code = input(f"Enter confirmation code ({sent.code_type}): ").strip()
            try:
                await self.sign_in(phone, sent.phone_code_hash, code)
            except errors.SessionPasswordNeeded:
                pwd = self.password or getpass.getpass("Enter 2FA cloud password: ")
                await self.check_password(pwd)
        if self._dispatch_task is None or self._dispatch_task.done():
            self._dispatch_task = asyncio.create_task(self._dispatch_loop())
        await self._fire_lifecycle("connect")
        return self

    async def stop(self) -> None:
        """Stops the background update dispatcher and disconnects cleanly."""
        if self._dispatch_task is not None and not self._dispatch_task.done():
            self._dispatch_task.cancel()
            try:
                await self._dispatch_task
            except (asyncio.CancelledError, Exception):
                pass
        self._dispatch_task = None
        await super().disconnect()
        await self._fire_lifecycle("disconnect")

    async def __aenter__(self) -> Client:
        return await self.start()

    async def __aexit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> bool:
        await self.stop()
        return False

    def conversation(
        self, chat: Any, timeout: int = 60, user_id: int | None = None
    ) -> Conversation:
        return Conversation(self, chat, timeout=timeout, user_id=user_id)

    def get_chat_history(
        self, chat_id: Any, limit: int = 20, offset_id: int = 0, offset_date: int = 0, max_id: int = 0, min_id: int = 0
    ) -> _AsyncList:
        return _AsyncList(super().get_chat_history(chat_id, limit, offset_id, offset_date, max_id, min_id))

    def get_dialogs(self, limit: int = 50, offset_date: int = 0, folder_id: int | None = None) -> _AsyncList:
        return _AsyncList(super().get_dialogs(limit, offset_date, folder_id))

    def get_chat_members(
        self, chat_id: Any, filter: str = "recent", query: str = "", limit: int = 100, offset: int = 0
    ) -> _AsyncList:
        return _AsyncList(super().get_chat_members(chat_id, filter, query, limit, offset))

    def search_messages(
        self, chat_id: Any, query: str, limit: int = 20, offset_id: int = 0, from_user: Any = None
    ) -> _AsyncList:
        return _AsyncList(super().search_messages(chat_id, query, limit, offset_id, from_user))

    def search_global(self, query: str, limit: int = 20) -> _AsyncList:
        return _AsyncList(super().search_global(query, limit))

    async def iter_messages(
        self, chat: Any, limit: int = 0, offset_id: int = 0
    ) -> AsyncIterator[Message]:
        fetched = 0
        cursor = offset_id
        while True:
            batch_size = 100 if limit <= 0 else min(100, limit - fetched)
            if batch_size <= 0:
                break
            batch = await super().get_chat_history(chat, limit=batch_size, offset_id=cursor)
            if not batch:
                break
            for msg in batch:
                yield msg
                fetched += 1
                cursor = msg.id
                if limit > 0 and fetched >= limit:
                    return

    async def iter_dialogs(
        self, limit: int = 0, folder_id: int | None = None
    ) -> AsyncIterator[Dialog]:
        dialogs = await super().get_dialogs(
            limit=100 if limit <= 0 else limit, folder_id=folder_id
        )
        for d in dialogs:
            yield d


    async def stream_media(
        self,
        message: Any,
        limit: int = 0,
        offset: int = 0,
    ) -> AsyncIterator[bytes]:
        """Pyrogram-compatible async chunk generator (`async for chunk in app.stream_media(msg):`)."""
        chunk_size = 524288  # 512 KB aligned with Telegram MTProto upload.getFile
        byte_offset = max(0, offset) * chunk_size
        yielded = 0
        while True:
            if limit > 0 and yielded >= limit:
                break
            chunk = await self.download_media_chunk(message, offset=byte_offset, limit=chunk_size)
            if not chunk:
                break
            yield chunk
            yielded += 1
            byte_offset += len(chunk)
            if len(chunk) < chunk_size:
                break

    async def _dispatch_loop(self) -> None:
        """Internal Rust-filtered update dispatch loop (supports multi-group handlers + StopPropagation)."""
        self._load_plugins()
        tasks: set[asyncio.Task[Any]] = set()

        async def _run_batch(batch: list[tuple[Any, Any, bool]]) -> None:
            for cb, event, takes_client in batch:
                try:
                    res = cb(self, event) if takes_client else cb(event)
                    if inspect.isawaitable(res):
                        await res
                except errors.StopPropagation:
                    break
                except errors.ContinuePropagation:
                    continue
                except Exception as exc:
                    print(f"[GramRs handler error] {exc!r}")

        try:
            while True:
                batch = await self.next_dispatch_batch()
                if not batch:
                    continue
                t = asyncio.create_task(_run_batch(batch))
                tasks.add(t)
                t.add_done_callback(tasks.discard)
        except (asyncio.CancelledError, KeyboardInterrupt):
            pass
        finally:
            for t in list(tasks):
                t.cancel()

    async def run_until_disconnected(self) -> None:
        """Waits for the update dispatcher until cancelled or disconnected."""
        if self._dispatch_task is None or self._dispatch_task.done():
            self._dispatch_task = asyncio.create_task(self._dispatch_loop())
        try:
            await self._dispatch_task
        except (asyncio.CancelledError, KeyboardInterrupt):
            pass
        finally:
            await self.stop()

    def run(self, coroutine: Awaitable[Any] | None = None) -> Any:
        """Pyrogram-compatible synchronous `app.run()` entry point."""
        async def _runner() -> Any:
            await self.start()
            try:
                if coroutine is not None:
                    return await coroutine
                await self.run_until_disconnected()
            finally:
                await self.disconnect()

        return asyncio.run(_runner())



async def compose(clients: list[Client], sequential: bool = False) -> None:
    """Pyrogram-compatible multi-client runner.

    Starts all clients, runs their update dispatch loops concurrently until
    interrupted (SIGINT/SIGTERM), and disconnects them cleanly.
    """
    if sequential:
        for c in clients:
            await c.start()
    else:
        await asyncio.gather(*(c.start() for c in clients))

    try:
        await idle()
    finally:
        if sequential:
            for c in clients:
                await c.stop()
        else:
            await asyncio.gather(*(c.stop() for c in clients), return_exceptions=True)


__all__ = [
    "BotCommand",
    "Button",
    "CallbackQuery",
    "Chat",
    "ChatJoinRequest",
    "ChatMember",
    "ChatMemberUpdated",
    "ChatPermissions",
    "ChatPrivileges",
    "Client",
    "Conversation",
    "DeletedMessages",
    "StoppedMessageGeneration",
    "Dialog",
    "ForceReply",
    "ForumTopic",
    "InlineKeyboard",
    "InlineKeyboardButton",
    "InlineKeyboardMarkup",
    "InlineQuery",
    "InlineQueryResultArticle",
    "InputMedia",
    "InviteLink",
    "KeyboardButton",
    "Media",
    "Message",
    "MessageReaction",
    "Poll",
    "PollOption",
    "QrLogin",
    "ReplyKeyboardMarkup",
    "ReplyKeyboardRemove",
    "SentCode",
    "User",
    "aes_ige_decrypt",
    "aes_ige_encrypt",
    "browser",
    "crypto",
    "db",
    "enums",
    "errors",
    "filters",
    "handlers",
    "http",
    "calls",
    "idle",
    "compose",
    "ChatBoost",
    "ChatInviteImporter",
    "ChosenInlineResult",
    "DeletedBusinessMessages",
    "GlobalPrivacySettings",
    "PaymentForm",
    "PreCheckoutQuery",
    "PrivacyRule",
    "ShippingQuery",
    "StarGiftCollection",
    "StoryView",
    "UploadedFileInfo",
    "parse_html",
    "parse_markdown",
    "types",
]
