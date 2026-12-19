"""Type stubs for `gramrs.calls` — Pure-Rust Telegram Group Voice Chat Engine."""

from __future__ import annotations

from typing import Optional, Union

ChatTarget = Union[int, str]


class CallInfo:
    """Snapshot of an active Telegram group voice chat session."""

    @property
    def chat_id(self) -> int: ...
    @property
    def call_id(self) -> int: ...
    @property
    def ssrc(self) -> int: ...
    @property
    def state(self) -> str:
        """One of: `'connecting'`, `'idle'`, `'playing'`, `'paused'`."""
        ...
    @property
    def current_file(self) -> Optional[str]: ...
    @property
    def bitrate(self) -> int: ...
    @property
    def is_connected(self) -> bool: ...


class CallManager:
    """Pure-Rust Group Voice Chat manager exposed as `app.calls`.

    Powered by `str0m` (`rust-crypto` — zero OpenSSL), `symphonia` (MP3/WAV/OGG/FLAC/AAC),
    and `opus-rs` (48 kHz stereo Opus), with a 2-second Rust ring buffer and exact 20 ms RTP pacer.
    """

    async def create(
        self,
        chat_id: ChatTarget,
        *,
        title: Optional[str] = None,
    ) -> int:
        """Create a new group voice chat in `chat_id` and return its call ID."""
        ...

    async def join(
        self,
        chat_id: ChatTarget,
        *,
        muted: bool = False,
        invite_hash: Optional[str] = None,
        auto_create: bool = True,
        title: Optional[str] = None,
    ) -> CallInfo:
        """Join (or automatically create) the group voice chat in `chat_id`."""
        ...

    async def play(
        self,
        chat_id: ChatTarget,
        path: str,
        *,
        bitrate: int = 64000,
        invite_hash: Optional[str] = None,
        auto_create: bool = True,
        title: Optional[str] = None,
    ) -> CallInfo:
        """Play a local audio file (MP3, WAV, OGG, FLAC, AAC/M4A) in `chat_id`'s voice chat.

        Automatically joins the voice chat if not already connected, or seamlessly
        switches tracks if already in the call. Zero external FFmpeg required.
        """
        ...

    async def pause(self, chat_id: ChatTarget) -> None:
        """Pause playback while staying connected to the voice chat."""
        ...

    async def resume(self, chat_id: ChatTarget) -> None:
        """Resume paused playback."""
        ...

    async def stop(self, chat_id: ChatTarget) -> None:
        """Stop playback while staying connected to the voice chat."""
        ...

    async def leave(self, chat_id: ChatTarget) -> None:
        """Leave the voice chat and release all WebRTC/audio resources."""
        ...

    def active_calls(self) -> list[CallInfo]:
        """Return a snapshot list of all active voice chats."""
        ...

    def get_call(self, chat_id: int) -> Optional[CallInfo]:
        """Return the active `CallInfo` for `chat_id`, or `None`."""
        ...


__all__ = [
    "CallInfo",
    "CallManager",
]
