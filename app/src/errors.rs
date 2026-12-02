//! Maps `dasauto-core`/`dasauto-net` error types to the pt-BR strings shown in
//! the UI (D12 — user-facing text lives in `i18n`; the error types stay in
//! `core` and never leak into UI modules).

use dasauto_core::api::{AuthError, RepoError};
use dasauto_core::parts::PartsError;

use crate::i18n;

/// Maps an `AuthError` to a pt-BR user-facing string (T1-3).
pub fn auth_error_text(e: &AuthError) -> String {
    match e {
        AuthError::BadCredentials => i18n::ERR_BAD_CREDS.to_string(),
        AuthError::EmailAlreadyExists => i18n::ERR_EMAIL_EXISTS.to_string(),
        AuthError::NoSession => i18n::ERR_SESSION.to_string(),
        AuthError::Network => i18n::ERR_OFFLINE.to_string(),
        AuthError::Unconfigured => i18n::ERR_UNCONFIGURED.to_string(),
        AuthError::Server { status, message } => {
            format!("{} {}: {}", i18n::ERR_SERVER, status, message)
        }
    }
}

/// Maps a `RepoError` to a pt-BR user-facing string (T1-3).
pub fn repo_error_text(e: &RepoError) -> String {
    match e {
        RepoError::NoSession => i18n::ERR_SESSION.to_string(),
        RepoError::Network => i18n::ERR_OFFLINE.to_string(),
        RepoError::Unconfigured => i18n::ERR_UNCONFIGURED.to_string(),
        RepoError::Server { status, message } => {
            format!("{} {} · {}", i18n::ERR_SERVER, status, message)
        }
    }
}

/// Shown when an action needs a signed-in user but the session is gone.
pub fn session_gone_text() -> &'static str {
    i18n::ERR_SESSION
}

/// Maps a [`PartsError`] to a pt-BR user-facing string (T2-4).
pub fn parts_error_text(e: &PartsError) -> String {
    match e {
        PartsError::Upstream => i18n::PARTS_ERR_SERVER.to_string(),
        PartsError::Empty(q) => format!("{} \"{}\"", i18n::PARTS_NO_RESULTS, q),
        PartsError::Server(msg) => format!("{}: {}", i18n::PARTS_ERR_SERVER, msg),
    }
}
