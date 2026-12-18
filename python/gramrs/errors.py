"""Rust-native typed exception hierarchy (Pyrogram Drop-In compatible)."""

from . import gramrs as _ext

_errors = _ext.errors

AuthKeyUnregistered = _errors.AuthKeyUnregistered
BadRequest = _errors.BadRequest
ChannelPrivate = _errors.ChannelPrivate
ChatAdminRequired = _errors.ChatAdminRequired
ChatWriteForbidden = _errors.ChatWriteForbidden
ConnectionError = _errors.ConnectionError
ContinuePropagation = _errors.ContinuePropagation
FileReferenceExpired = _errors.FileReferenceExpired
FloodWait = _errors.FloodWait
Forbidden = _errors.Forbidden
GramError = _errors.GramError
MessageDeleteForbidden = _errors.MessageDeleteForbidden
MessageIdInvalid = _errors.MessageIdInvalid
MessageNotModified = _errors.MessageNotModified
MigrateError = _errors.MigrateError
NotFound = _errors.NotFound
PeerIdInvalid = _errors.PeerIdInvalid
PhoneCodeExpired = _errors.PhoneCodeExpired
PhoneCodeInvalid = _errors.PhoneCodeInvalid
RPCError = _errors.RPCError
RpcError = _errors.RpcError
ServerError = _errors.ServerError
SessionLockedError = _errors.SessionLockedError
SessionPasswordNeeded = _errors.SessionPasswordNeeded
SessionRevoked = _errors.SessionRevoked
StopPropagation = _errors.StopPropagation
StopTransmission = _errors.StopTransmission
TimeoutError = _errors.TimeoutError
Unauthorized = _errors.Unauthorized
UserAdminInvalid = _errors.UserAdminInvalid
UserIsBlocked = _errors.UserIsBlocked
UserNotParticipant = _errors.UserNotParticipant
UsernameInvalid = _errors.UsernameInvalid
UsernameNotOccupied = _errors.UsernameNotOccupied

__all__ = [
    "AuthKeyUnregistered",
    "BadRequest",
    "ChannelPrivate",
    "ChatAdminRequired",
    "ChatWriteForbidden",
    "ConnectionError",
    "ContinuePropagation",
    "FileReferenceExpired",
    "FloodWait",
    "Forbidden",
    "GramError",
    "MessageDeleteForbidden",
    "MessageIdInvalid",
    "MessageNotModified",
    "MigrateError",
    "NotFound",
    "PeerIdInvalid",
    "PhoneCodeExpired",
    "PhoneCodeInvalid",
    "RPCError",
    "RpcError",
    "ServerError",
    "SessionLockedError",
    "SessionPasswordNeeded",
    "SessionRevoked",
    "StopPropagation",
    "StopTransmission",
    "TimeoutError",
    "Unauthorized",
    "UserAdminInvalid",
    "UserIsBlocked",
    "UserNotParticipant",
    "UsernameInvalid",
    "UsernameNotOccupied",
]
