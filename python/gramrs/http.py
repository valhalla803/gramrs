"""Pure-Rust async HTTP client (`reqwest` + `rustls-tls`, zero OpenSSL)."""

from . import gramrs as _ext

_http = _ext.http

HttpError = _http.HttpError
Response = _http.Response
Session = _http.Session
delete = _http.delete
download = _http.download
get = _http.get
head = _http.head
patch = _http.patch
post = _http.post
put = _http.put
request = _http.request

__all__ = [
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
