use gramrs_mtproto::GramError as CoreGramError;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;

pyo3::create_exception!(gramrs.errors, GramError, PyException);
pyo3::create_exception!(gramrs.errors, RpcError, GramError);
pyo3::create_exception!(gramrs.errors, FloodWait, RpcError);
pyo3::create_exception!(gramrs.errors, BadRequest, RpcError);
pyo3::create_exception!(gramrs.errors, PeerIdInvalid, BadRequest);
pyo3::create_exception!(gramrs.errors, FileReferenceExpired, BadRequest);
pyo3::create_exception!(gramrs.errors, MessageNotModified, BadRequest);
pyo3::create_exception!(gramrs.errors, MessageIdInvalid, BadRequest);
pyo3::create_exception!(gramrs.errors, UserNotParticipant, BadRequest);
pyo3::create_exception!(gramrs.errors, ChannelPrivate, BadRequest);
pyo3::create_exception!(gramrs.errors, UsernameNotOccupied, BadRequest);
pyo3::create_exception!(gramrs.errors, UsernameInvalid, BadRequest);
pyo3::create_exception!(gramrs.errors, PhoneCodeInvalid, BadRequest);
pyo3::create_exception!(gramrs.errors, PhoneCodeExpired, BadRequest);
pyo3::create_exception!(gramrs.errors, Unauthorized, RpcError);
pyo3::create_exception!(gramrs.errors, SessionPasswordNeeded, Unauthorized);
pyo3::create_exception!(gramrs.errors, AuthKeyUnregistered, Unauthorized);
pyo3::create_exception!(gramrs.errors, SessionRevoked, Unauthorized);
pyo3::create_exception!(gramrs.errors, Forbidden, RpcError);
pyo3::create_exception!(gramrs.errors, ChatAdminRequired, Forbidden);
pyo3::create_exception!(gramrs.errors, UserAdminInvalid, Forbidden);
pyo3::create_exception!(gramrs.errors, MessageDeleteForbidden, Forbidden);
pyo3::create_exception!(gramrs.errors, UserIsBlocked, Forbidden);
pyo3::create_exception!(gramrs.errors, ChatWriteForbidden, Forbidden);
pyo3::create_exception!(gramrs.errors, NotFound, RpcError);
pyo3::create_exception!(gramrs.errors, MigrateError, RpcError);
pyo3::create_exception!(gramrs.errors, ServerError, RpcError);
pyo3::create_exception!(gramrs.errors, SessionLockedError, GramError);
pyo3::create_exception!(gramrs.errors, ConnectionError, GramError);
pyo3::create_exception!(gramrs.errors, TimeoutError, GramError);
pyo3::create_exception!(gramrs.errors, StopPropagation, PyException);
pyo3::create_exception!(gramrs.errors, ContinuePropagation, PyException);
pyo3::create_exception!(gramrs.errors, StopTransmission, PyException);

/// Converts a Rust `gramrs_mtproto::GramError` into the matching typed Python exception,
/// attaching structured attributes (`code`, `rpc_message`, `value`, `seconds`, `dc_id`).
pub fn to_py_err(err: CoreGramError) -> PyErr {
    Python::attach(|py| {
        let msg = err.to_string();
        match err {
            CoreGramError::FloodWait { seconds, method } => {
                let py_err = FloodWait::new_err(msg);
                let val = py_err.value(py);
                let _ = val.setattr("code", 420i32);
                let _ = val.setattr("rpc_message", format!("FLOOD_WAIT_{seconds}"));
                let _ = val.setattr("method", method);
                // Expose BOTH Pyrogram (.value) and Telethon (.seconds) attributes!
                let _ = val.setattr("value", seconds);
                let _ = val.setattr("seconds", seconds);
                py_err
            }
            CoreGramError::Migrate { dc_id, .. } => {
                let py_err = MigrateError::new_err(msg);
                let val = py_err.value(py);
                let _ = val.setattr("code", 303i32);
                let _ = val.setattr("dc_id", dc_id);
                let _ = val.setattr("value", dc_id);
                py_err
            }
            CoreGramError::PeerIdInvalid(_) => {
                let py_err = PeerIdInvalid::new_err(msg);
                let _ = py_err.value(py).setattr("code", 400i32);
                py_err
            }
            CoreGramError::FileReferenceExpired => {
                let py_err = FileReferenceExpired::new_err(msg);
                let _ = py_err.value(py).setattr("code", 400i32);
                py_err
            }
            CoreGramError::MessageNotModified => {
                let py_err = MessageNotModified::new_err(msg);
                let _ = py_err.value(py).setattr("code", 400i32);
                py_err
            }
            CoreGramError::ChatAdminRequired(_) => {
                let py_err = ChatAdminRequired::new_err(msg);
                let _ = py_err.value(py).setattr("code", 403i32);
                py_err
            }
            CoreGramError::UserAdminInvalid(_) => {
                let py_err = UserAdminInvalid::new_err(msg);
                let _ = py_err.value(py).setattr("code", 400i32);
                py_err
            }
            CoreGramError::SessionPasswordNeeded => {
                let py_err = SessionPasswordNeeded::new_err(msg);
                let _ = py_err.value(py).setattr("code", 401i32);
                py_err
            }
            CoreGramError::PhoneCodeInvalid => {
                let py_err = PhoneCodeInvalid::new_err(msg);
                let _ = py_err.value(py).setattr("code", 400i32);
                py_err
            }
            CoreGramError::PhoneCodeExpired => {
                let py_err = PhoneCodeExpired::new_err(msg);
                let _ = py_err.value(py).setattr("code", 400i32);
                py_err
            }
            CoreGramError::SessionLocked { path, pid } => {
                let py_err = SessionLockedError::new_err(msg);
                let val = py_err.value(py);
                let _ = val.setattr("path", path);
                let _ = val.setattr("pid", pid);
                py_err
            }
            CoreGramError::Timeout(_) => TimeoutError::new_err(msg),
            CoreGramError::Connection(_) => ConnectionError::new_err(msg),
            CoreGramError::Rpc(rpc) => {
                let py_err = match rpc.message.as_str() {
                    "MESSAGE_NOT_MODIFIED" => MessageNotModified::new_err(msg),
                    "MESSAGE_ID_INVALID" => MessageIdInvalid::new_err(msg),
                    "USER_NOT_PARTICIPANT" => UserNotParticipant::new_err(msg),
                    "CHANNEL_PRIVATE" => ChannelPrivate::new_err(msg),
                    "USERNAME_NOT_OCCUPIED" => UsernameNotOccupied::new_err(msg),
                    "USERNAME_INVALID" => UsernameInvalid::new_err(msg),
                    "CHAT_ADMIN_REQUIRED" => ChatAdminRequired::new_err(msg),
                    "USER_ADMIN_INVALID" => UserAdminInvalid::new_err(msg),
                    "MESSAGE_DELETE_FORBIDDEN" => MessageDeleteForbidden::new_err(msg),
                    "USER_IS_BLOCKED" | "INPUT_USER_DEACTIVATED" => UserIsBlocked::new_err(msg),
                    "CHAT_WRITE_FORBIDDEN" => ChatWriteForbidden::new_err(msg),
                    "AUTH_KEY_UNREGISTERED" => AuthKeyUnregistered::new_err(msg),
                    "SESSION_REVOKED" => SessionRevoked::new_err(msg),
                    _ => match rpc.code {
                        400 => BadRequest::new_err(msg),
                        401 => Unauthorized::new_err(msg),
                        403 => Forbidden::new_err(msg),
                        404 => NotFound::new_err(msg),
                        500..=599 => ServerError::new_err(msg),
                        _ => RpcError::new_err(msg),
                    },
                };
                let val = py_err.value(py);
                let _ = val.setattr("code", rpc.code);
                let _ = val.setattr("rpc_message", rpc.message);
                let _ = val.setattr("value", rpc.value);
                py_err
            }
            CoreGramError::TransmissionStopped => StopTransmission::new_err(msg),
            CoreGramError::Protocol(_) | CoreGramError::InvalidArgument(_) => {
                GramError::new_err(msg)
            }
        }
    })
}

pub fn register_errors_submodule(py: Python<'_>, parent: &Bound<'_, PyModule>) -> PyResult<()> {
    let sub = PyModule::new(py, "errors")?;
    sub.add("GramError", py.get_type::<GramError>())?;
    sub.add("RpcError", py.get_type::<RpcError>())?;
    sub.add("RPCError", py.get_type::<RpcError>())?;
    sub.add("FloodWait", py.get_type::<FloodWait>())?;
    sub.add("BadRequest", py.get_type::<BadRequest>())?;
    sub.add("PeerIdInvalid", py.get_type::<PeerIdInvalid>())?;
    sub.add("FileReferenceExpired", py.get_type::<FileReferenceExpired>())?;
    sub.add("MessageNotModified", py.get_type::<MessageNotModified>())?;
    sub.add("MessageIdInvalid", py.get_type::<MessageIdInvalid>())?;
    sub.add("UserNotParticipant", py.get_type::<UserNotParticipant>())?;
    sub.add("ChannelPrivate", py.get_type::<ChannelPrivate>())?;
    sub.add("UsernameNotOccupied", py.get_type::<UsernameNotOccupied>())?;
    sub.add("UsernameInvalid", py.get_type::<UsernameInvalid>())?;
    sub.add("PhoneCodeInvalid", py.get_type::<PhoneCodeInvalid>())?;
    sub.add("PhoneCodeExpired", py.get_type::<PhoneCodeExpired>())?;
    sub.add("Unauthorized", py.get_type::<Unauthorized>())?;
    sub.add("SessionPasswordNeeded", py.get_type::<SessionPasswordNeeded>())?;
    sub.add("AuthKeyUnregistered", py.get_type::<AuthKeyUnregistered>())?;
    sub.add("SessionRevoked", py.get_type::<SessionRevoked>())?;
    sub.add("Forbidden", py.get_type::<Forbidden>())?;
    sub.add("ChatAdminRequired", py.get_type::<ChatAdminRequired>())?;
    sub.add("UserAdminInvalid", py.get_type::<UserAdminInvalid>())?;
    sub.add("MessageDeleteForbidden", py.get_type::<MessageDeleteForbidden>())?;
    sub.add("UserIsBlocked", py.get_type::<UserIsBlocked>())?;
    sub.add("ChatWriteForbidden", py.get_type::<ChatWriteForbidden>())?;
    sub.add("NotFound", py.get_type::<NotFound>())?;
    sub.add("MigrateError", py.get_type::<MigrateError>())?;
    sub.add("ServerError", py.get_type::<ServerError>())?;
    sub.add("SessionLockedError", py.get_type::<SessionLockedError>())?;
    sub.add("ConnectionError", py.get_type::<ConnectionError>())?;
    sub.add("TimeoutError", py.get_type::<TimeoutError>())?;
    sub.add("StopPropagation", py.get_type::<StopPropagation>())?;
    sub.add("ContinuePropagation", py.get_type::<ContinuePropagation>())?;
    sub.add("StopTransmission", py.get_type::<StopTransmission>())?;
    parent.add_submodule(&sub)?;
    Ok(())
}
