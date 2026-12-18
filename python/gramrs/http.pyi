"""Type stubs for `gramrs.http` — Pure-Rust async HTTP client (`reqwest` + `rustls-tls`)."""

from __future__ import annotations

from typing import Any, Awaitable, Iterable, Mapping, TypedDict

HeadersLike = Mapping[str, Any] | Iterable[tuple[str, Any]]
ParamsLike = Mapping[str, Any] | Iterable[tuple[str, Any]]
FilesLike = Mapping[str, bytes | str | tuple[str, bytes | str]]


class DownloadResult(TypedDict):
    path: str
    bytes: int
    status: int
    url: str
    elapsed: float


class HttpError(RuntimeError):
    """Raised when an HTTP request, TLS handshake, timeout, or status check fails."""


class Response:
    """HTTP response returned by `gramrs.http`."""

    @property
    def status(self) -> int: ...
    @property
    def status_code(self) -> int: ...
    @property
    def ok(self) -> bool: ...
    @property
    def url(self) -> str: ...
    @property
    def version(self) -> str: ...
    @property
    def headers(self) -> dict[str, str]: ...
    @property
    def content(self) -> bytes: ...
    @property
    def text(self) -> str: ...
    @property
    def elapsed(self) -> float: ...
    @property
    def content_length(self) -> int: ...

    def header(self, name: str, default: str | None = None) -> str | None: ...
    def json(self) -> Any: ...
    def raise_for_status(self) -> Response: ...


class Session:
    """Reusable async HTTP client with connection pooling, cookies, base URL, and proxy support."""

    def __init__(
        self,
        *,
        base_url: str | None = None,
        headers: HeadersLike | None = None,
        timeout: float | None = 30.0,
        cookies: bool = True,
        proxy: str | None = None,
        user_agent: str | None = None,
        verify: bool = True,
        follow_redirects: bool = True,
        max_redirects: int = 10,
        pool_max_idle_per_host: int = 32,
    ) -> None: ...

    @property
    def base_url(self) -> str | None: ...
    @property
    def is_closed(self) -> bool: ...

    def close(self) -> None: ...

    def request(
        self,
        method: str,
        url: str,
        *,
        params: ParamsLike | None = None,
        headers: HeadersLike | None = None,
        json: Any = None,
        data: bytes | str | ParamsLike | None = None,
        body: bytes | str | None = None,
        files: FilesLike | None = None,
        auth: tuple[str, str] | None = None,
        bearer: str | None = None,
        timeout: float | None = None,
    ) -> Awaitable[Response]: ...

    def get(
        self,
        url: str,
        *,
        params: ParamsLike | None = None,
        headers: HeadersLike | None = None,
        auth: tuple[str, str] | None = None,
        bearer: str | None = None,
        timeout: float | None = None,
    ) -> Awaitable[Response]: ...

    def post(
        self,
        url: str,
        *,
        params: ParamsLike | None = None,
        headers: HeadersLike | None = None,
        json: Any = None,
        data: bytes | str | ParamsLike | None = None,
        body: bytes | str | None = None,
        files: FilesLike | None = None,
        auth: tuple[str, str] | None = None,
        bearer: str | None = None,
        timeout: float | None = None,
    ) -> Awaitable[Response]: ...

    def put(
        self,
        url: str,
        *,
        params: ParamsLike | None = None,
        headers: HeadersLike | None = None,
        json: Any = None,
        data: bytes | str | ParamsLike | None = None,
        body: bytes | str | None = None,
        files: FilesLike | None = None,
        auth: tuple[str, str] | None = None,
        bearer: str | None = None,
        timeout: float | None = None,
    ) -> Awaitable[Response]: ...

    def patch(
        self,
        url: str,
        *,
        params: ParamsLike | None = None,
        headers: HeadersLike | None = None,
        json: Any = None,
        data: bytes | str | ParamsLike | None = None,
        body: bytes | str | None = None,
        files: FilesLike | None = None,
        auth: tuple[str, str] | None = None,
        bearer: str | None = None,
        timeout: float | None = None,
    ) -> Awaitable[Response]: ...

    def delete(
        self,
        url: str,
        *,
        params: ParamsLike | None = None,
        headers: HeadersLike | None = None,
        json: Any = None,
        data: bytes | str | ParamsLike | None = None,
        body: bytes | str | None = None,
        auth: tuple[str, str] | None = None,
        bearer: str | None = None,
        timeout: float | None = None,
    ) -> Awaitable[Response]: ...

    def head(
        self,
        url: str,
        *,
        params: ParamsLike | None = None,
        headers: HeadersLike | None = None,
        auth: tuple[str, str] | None = None,
        bearer: str | None = None,
        timeout: float | None = None,
    ) -> Awaitable[Response]: ...

    def download(
        self,
        url: str,
        path: str,
        *,
        params: ParamsLike | None = None,
        headers: HeadersLike | None = None,
        auth: tuple[str, str] | None = None,
        bearer: str | None = None,
        timeout: float | None = None,
    ) -> Awaitable[DownloadResult]: ...

    def __aenter__(self) -> Awaitable[Session]: ...
    def __aexit__(self, exc_type: Any = None, exc_val: Any = None, exc_tb: Any = None) -> Awaitable[bool]: ...


def request(
    method: str,
    url: str,
    *,
    params: ParamsLike | None = None,
    headers: HeadersLike | None = None,
    json: Any = None,
    data: bytes | str | ParamsLike | None = None,
    body: bytes | str | None = None,
    files: FilesLike | None = None,
    auth: tuple[str, str] | None = None,
    bearer: str | None = None,
    timeout: float | None = None,
) -> Awaitable[Response]: ...


def get(
    url: str,
    *,
    params: ParamsLike | None = None,
    headers: HeadersLike | None = None,
    auth: tuple[str, str] | None = None,
    bearer: str | None = None,
    timeout: float | None = None,
) -> Awaitable[Response]: ...


def post(
    url: str,
    *,
    params: ParamsLike | None = None,
    headers: HeadersLike | None = None,
    json: Any = None,
    data: bytes | str | ParamsLike | None = None,
    body: bytes | str | None = None,
    files: FilesLike | None = None,
    auth: tuple[str, str] | None = None,
    bearer: str | None = None,
    timeout: float | None = None,
) -> Awaitable[Response]: ...


def put(
    url: str,
    *,
    params: ParamsLike | None = None,
    headers: HeadersLike | None = None,
    json: Any = None,
    data: bytes | str | ParamsLike | None = None,
    body: bytes | str | None = None,
    files: FilesLike | None = None,
    auth: tuple[str, str] | None = None,
    bearer: str | None = None,
    timeout: float | None = None,
) -> Awaitable[Response]: ...


def patch(
    url: str,
    *,
    params: ParamsLike | None = None,
    headers: HeadersLike | None = None,
    json: Any = None,
    data: bytes | str | ParamsLike | None = None,
    body: bytes | str | None = None,
    files: FilesLike | None = None,
    auth: tuple[str, str] | None = None,
    bearer: str | None = None,
    timeout: float | None = None,
) -> Awaitable[Response]: ...


def delete(
    url: str,
    *,
    params: ParamsLike | None = None,
    headers: HeadersLike | None = None,
    json: Any = None,
    data: bytes | str | ParamsLike | None = None,
    body: bytes | str | None = None,
    auth: tuple[str, str] | None = None,
    bearer: str | None = None,
    timeout: float | None = None,
) -> Awaitable[Response]: ...


def head(
    url: str,
    *,
    params: ParamsLike | None = None,
    headers: HeadersLike | None = None,
    auth: tuple[str, str] | None = None,
    bearer: str | None = None,
    timeout: float | None = None,
) -> Awaitable[Response]: ...


def download(
    url: str,
    path: str,
    *,
    params: ParamsLike | None = None,
    headers: HeadersLike | None = None,
    auth: tuple[str, str] | None = None,
    bearer: str | None = None,
    timeout: float | None = None,
) -> Awaitable[DownloadResult]: ...


__all__ = [
    "DownloadResult",
    "HttpError",
    "Response",
    "Session",
    "delete",
    "download",
    "get",
    "head",
    "patch",
    "post",
    "put",
    "request",
]
