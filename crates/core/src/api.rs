//! Platform-agnostic service contracts (rules.md §4: core never depends on
//! net/UI).
//!
//! The app depends only on these traits; `dasauto-net` implements them over
//! Supabase REST (GoTrue for auth, PostgREST for data). No HTTP types leak
//! into this module — the contracts speak domain types only.
//!
//! Signatures are async (they describe I/O boundaries), but this crate
//! stays pure: the implementations decide where the I/O happens.

use std::future::Future;

use crate::entities::{Deadline, Document, Expense, SavedPartsSearch, Vehicle};
use crate::session::{Profile, Session};

/// A boxed future — lets the trait stay object-safe (`Arc<dyn …>`).
///
/// `Send + Sync` are required on native targets: the Dioxus mobile/desktop
/// runtime is multi-threaded and `spawn`s `Send` tasks. On wasm32 the runtime
/// is single-threaded and reqwest's fetch backend yields `!Send` futures
/// (`js_sys::JsFuture` = `Rc<RefCell<…>>`), so the bounds are dropped there
/// (D17, rules.md §4 — no HTTP client leaks `Send` into the contracts).
#[cfg(target_arch = "wasm32")]
pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn Future<Output = T> + 'a>>;
#[cfg(not(target_arch = "wasm32"))]
pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn Future<Output = T> + Send + Sync + 'a>>;

/// Errors from the auth service. Message text is never embedded here: the UI
/// maps each variant to a pt-BR string (rules.md §6, D12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    /// Wrong credentials (GoTrue `invalid_credentials`).
    BadCredentials,
    /// The email is already registered (GoTrue `email_exists`).
    EmailAlreadyExists,
    /// No usable session (expired refresh token, logged out, …).
    NoSession,
    /// Network failure (offline, DNS, TLS).
    Network,
    /// The client was built without a backend URL/key (build misconfig).
    Unconfigured,
    /// Anything else the server rejected.
    Server { status: u16, message: String },
}

/// Outcome of email sign-up: Supabase may auto-confirm (session returned) or
/// require email confirmation first (no session in the response).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignUpOutcome {
    /// A session was returned; the user is signed in.
    Authenticated(Session),
    /// A confirmation email was sent; the user must sign in after confirming.
    ConfirmationSent,
}

/// Authentication (GoTrue via `dasauto-net`).
///
/// `restore_session`/`stored_session` are the two session sources the app
/// checks at startup; the impl persists the session in `LocalStore`
/// (`dasauto:session`) and auto-refreshes tokens near expiry (D17).
pub trait AuthService: Send + Sync {
    /// Email/password sign-up.
    fn sign_up_email<'a>(
        &'a self,
        email: &'a str,
        password: &'a str,
    ) -> BoxFuture<'a, Result<SignUpOutcome, AuthError>>;

    /// Email/password sign-in.
    fn sign_in_email<'a>(
        &'a self,
        email: &'a str,
        password: &'a str,
    ) -> BoxFuture<'a, Result<Session, AuthError>>;

    /// Restore the persisted session (refreshing if near expiry). `Ok(None)`
    /// means "no stored session".
    fn restore_session(&self) -> BoxFuture<'_, Result<Option<Session>, AuthError>>;

    /// Restore the persisted session *synchronously* (offline-first, no network
    /// I/O). The boot effect calls this instead of `restore_session` on first
    /// paint: the 0.8-alpha runtime drops a spawned task before its first
    /// await, so an async restore would leave the app on the splash forever.
    /// This reads the stored session and returns it without touching the
    /// network — a fresh token never needs a refresh here. `Ok(None)` means
    /// "no stored session" (go straight to the login screen).
    fn restore_session_sync(&self) -> Option<Session>;

    /// Clear the session locally (and best-effort revoke remotely).
    fn sign_out(&self) -> BoxFuture<'_, Result<(), AuthError>>;

    /// Exchange a PKCE `code` (Google OAuth callback) for a session.
    fn exchange_pkce(
        &self,
        code: &str,
        verifier: &str,
    ) -> BoxFuture<'_, Result<Session, AuthError>>;

    /// The currently stored session, if any (restored or in-memory).
    fn stored_session(&self) -> Option<Session>;

    /// Convenience wrapper over `stored_session`.
    fn current_profile(&self) -> Option<Profile>;
}

/// Errors from the vehicle service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepoError {
    /// No usable session — the UI prompts a re-login (rules.md §7 offline).
    NoSession,
    Network,
    Unconfigured,
    Server {
        status: u16,
        message: String,
    },
}

impl From<AuthError> for RepoError {
    fn from(e: AuthError) -> Self {
        match e {
            AuthError::Network => RepoError::Network,
            AuthError::Unconfigured => RepoError::Unconfigured,
            // A dead session surfaces as "log in again", not as a server error.
            AuthError::NoSession | AuthError::BadCredentials => RepoError::NoSession,
            AuthError::EmailAlreadyExists => RepoError::Server {
                status: 400,
                message: "email already exists".into(),
            },
            AuthError::Server { status, message } => RepoError::Server { status, message },
        }
    }
}

/// Vehicle CRUD (PostgREST via `dasauto-net`).
///
/// `user_id` scoping is enforced by Postgres RLS server-side; these methods
/// take no user argument and never filter client-side (rules.md §8).
pub trait VehicleService: Send + Sync {
    /// All vehicles for the session user.
    fn list(&self) -> BoxFuture<'_, Result<Vec<Vehicle>, RepoError>>;

    /// Create a vehicle. The client pre-generates `id` (offline-ready);
    /// `user_id` and timestamps are set server-side by trigger/RLS and
    /// echoed back in the returned row.
    fn create(&self, vehicle: Vehicle) -> BoxFuture<'_, Result<Vehicle, RepoError>>;

    /// Delete a vehicle by id.
    fn remove(&self, id: uuid::Uuid) -> BoxFuture<'_, Result<(), RepoError>>;
}

/// Expense CRUD (PostgREST via `dasauto-net`) — plan.md §7, T2-1.
///
/// Same RLS story as `VehicleService`: user scoping is server-side,
/// methods take no user argument (rules.md §8). `remove` is a soft
/// delete (D3) — the row keeps its history and disappears from `list`.
pub trait ExpenseService: Send + Sync {
    /// All non-deleted expenses for the session user, newest date first.
    fn list(&self) -> BoxFuture<'_, Result<Vec<Expense>, RepoError>>;

    /// Create an expense. The client pre-generates `id` (offline-ready).
    fn create(&self, expense: Expense) -> BoxFuture<'_, Result<Expense, RepoError>>;

    /// Update an expense's metadata (title, amount, date, category,
    /// notes, odometer, location) — plan §5.2 "edit". Last-write-wins by
    /// `updated_at` (D15).
    fn update(&self, expense: Expense) -> BoxFuture<'_, Result<Expense, RepoError>>;

    /// Delete an expense by id.
    fn remove(&self, id: uuid::Uuid) -> BoxFuture<'_, Result<(), RepoError>>;
}

/// Document metadata CRUD (PostgREST via `dasauto-net`) — plan.md §7, T2-2.
///
/// The file bytes themselves travel through Supabase Storage (a separate
/// endpoint); this service only manages the `documents` rows that reference
/// `storage_path`. Same RLS story as `VehicleService` (rules.md §8);
/// `remove` is a soft delete (D3).
pub trait DocumentService: Send + Sync {
    /// All non-deleted documents for the session user, newest first.
    fn list(&self) -> BoxFuture<'_, Result<Vec<Document>, RepoError>>;

    /// Create a document row (the file must already be uploaded —
    /// `storage_path` is required by validation).
    fn create(&self, document: Document) -> BoxFuture<'_, Result<Document, RepoError>>;

    /// Update a document's metadata (name, validity window) — plan §5.3
    /// "edit metadata". Last-write-wins by `updated_at` (D15).
    fn update(&self, document: Document) -> BoxFuture<'_, Result<Document, RepoError>>;

    /// Delete a document by id (soft delete, D3).
    fn remove(&self, id: uuid::Uuid) -> BoxFuture<'_, Result<(), RepoError>>;
}

/// Deadline CRUD (PostgREST via `dasauto-net`) — plan.md §7, T2-2.
///
/// `update` exists so the "Pagar/Pago" toggle can flip `paid` (which
/// silences the alert — §5.3) and "Reabrir" can reactivate it. Same RLS
/// story as `VehicleService` (rules.md §8); `remove` is a soft delete (D3).
pub trait DeadlineService: Send + Sync {
    /// All non-deleted deadlines for the session user, soonest due first.
    fn list(&self) -> BoxFuture<'_, Result<Vec<Deadline>, RepoError>>;

    /// Create a deadline. The client pre-generates `id` (offline-ready).
    fn create(&self, deadline: Deadline) -> BoxFuture<'_, Result<Deadline, RepoError>>;

    /// Update a deadline (e.g. toggle `paid`). Last-write-wins by
    /// `updated_at` (D15).
    fn update(&self, deadline: Deadline) -> BoxFuture<'_, Result<Deadline, RepoError>>;

    /// Delete a deadline by id (soft delete, D3).
    fn remove(&self, id: uuid::Uuid) -> BoxFuture<'_, Result<(), RepoError>>;
}

/// Saved comparison snapshots (plan.md §5.4, T2-4). One row per snapshot
/// of a Mercado Livre search — the client writes the row (offline-ready);
/// the MVP path reads/writes it via the local store (D5 revision).
pub trait SavedPartsSearchService: Send + Sync {
    /// All saved comparisons, newest first.
    fn list(&self) -> BoxFuture<'_, Result<Vec<SavedPartsSearch>, RepoError>>;

    /// Save a snapshot (upsert by id — last-write-wins, D15).
    fn save(&self, search: SavedPartsSearch) -> BoxFuture<'_, Result<SavedPartsSearch, RepoError>>;
}
