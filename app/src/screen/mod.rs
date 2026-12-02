//! Screen components (pure view layer).
//!
//! - `app` — the root `App` component: state wiring + boot.
//! - `auth` — login / signup screen.
//! - `wizard` — two-step "add vehicle" wizard.
//! - `home` — dashboard, expenses tab, tab bar.
//! - `documents` — document vault screen (T2-2).
//! - `alerts` — deadlines & alert center screen (T2-2).

pub mod alerts;
pub mod app;
pub mod auth;
pub mod documents;
pub mod home;
pub mod wizard;

pub use alerts::alerts_screen;
pub use documents::documents_screen;
