//! Screen components (pure view layer).
//!
//! - `app` — the root `App` component: state wiring + boot.
//! - `auth` — login / signup screen.
//! - `wizard` — two-step "add vehicle" wizard.
//! - `home` — dashboard, expenses tab, tab bar.
//! - `documents` — document vault screen (T2-2).
//! - `alerts` — deadlines & alert center screen (T2-2).
//! - `parts` — parts search screen (T2-4).

pub mod alerts;
pub mod app;
pub mod auth;
pub mod documents;
pub mod home;
pub mod parts;
pub mod wizard;

pub use alerts::alerts_screen;
pub use documents::documents_screen;
pub use parts::parts_screen;
