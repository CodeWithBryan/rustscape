//! AccountRegister's storage side: the name check (opcode 186) and account
//! creation (opcode 36) against the configured authenticator. Framing, the
//! RSA block and the name/password rules are `rs09_protocol::registry`.
use super::{Authenticator, Clock, account::UserAccountInfo, storage::lock};
use rs09_protocol::{
    login::RsaKey,
    registry::{self, Request, Response},
};

/// One framed request as `AccountRegister.read` handles it: the reply byte
/// to write, or `None` where the original's read throws and sends nothing.
pub fn handle(
    auth: &Authenticator,
    request: Request,
    key: &RsaKey,
    clock: &Clock,
) -> Option<Response> {
    match request {
        Request::Details { .. } => Some(Response::Success),
        Request::Name(raw) => Some(check_name(auth, &raw, clock)),
        Request::Create(frame) => {
            let created = create(auth, &frame, key, clock);
            if let Created::Created { stored } = created {
                eprintln!(
                    "[accounts] new account {}",
                    if stored {
                        "stored"
                    } else {
                        "NOT stored (storage failed)"
                    }
                );
            }
            created.reply()
        }
    }
}

/// Opcode 186: the name rules, then `canCreateAccountWith`. A storage
/// error answers NotAvailableUser, as the original's provider failure would
/// leave the name unusable; it is a Rust-side choice (the original throws).
pub fn check_name(auth: &Authenticator, raw: &[u8], clock: &Clock) -> Response {
    let name = match registry::check_name(raw) {
        Ok(name) => name,
        Err(reply) => return reply,
    };
    let info = UserAccountInfo::create_default(clock()).shared();
    lock(&info).username = name;
    match auth.can_create_account(&info) {
        Ok(true) => Response::Success,
        Ok(false) | Err(_) => Response::NotAvailableUser,
    }
}

/// What opcode 36 did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Created {
    /// The reply byte to write.
    Reply(Response),
    /// The account was stored (or the store was attempted, as the original
    /// answers Success without looking at `createAccountWith`'s result);
    /// `stored` is that result.
    Created { stored: bool },
    /// The block ended early: the original's read throws and sends nothing.
    Malformed,
}
impl Created {
    pub fn reply(self) -> Option<Response> {
        match self {
            Self::Reply(reply) => Some(reply),
            Self::Created { .. } => Some(Response::Success),
            Self::Malformed => None,
        }
    }
}

/// Opcode 36. `frame` is the bytes after the outer size byte.
pub fn create(auth: &Authenticator, frame: &[u8], key: &RsaKey, clock: &Clock) -> Created {
    let request = match registry::decode_create(frame, key) {
        Ok(Ok(request)) => request,
        Ok(Err(reply)) => return Created::Reply(reply),
        Err(_) => return Created::Malformed,
    };
    let info = UserAccountInfo::create_default(clock()).shared();
    {
        let mut fields = lock(&info);
        fields.username = request.name;
        fields.password = request.password;
    }
    // The check and the store under one lock: a second create of the same
    // name waits, then finds it taken, instead of replacing the first.
    let _registering = auth.registration_lock();
    match auth.can_create_account(&info) {
        Ok(true) => {}
        Ok(false) | Err(_) => return Created::Reply(Response::CannotCreate),
    }
    Created::Created {
        stored: auth
            .create_account_with_clock(&info, clock)
            .unwrap_or(false),
    }
}
