"""Pure-Rust Telegram Group Voice Chats (`str0m` + `symphonia` + `opus-rs`, zero OpenSSL, zero FFmpeg)."""

from . import gramrs as _ext

_calls = _ext.calls

CallInfo = _calls.CallInfo
CallManager = _calls.CallManager

__all__ = [
    "CallInfo",
    "CallManager",
]
