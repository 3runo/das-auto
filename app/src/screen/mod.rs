//! Screen components (pure view layer).
//!
//! - `app` — the root `App` component: state wiring + boot.
//! - `auth` — login / signup screen.
//! - `wizard` — two-step "add vehicle" wizard.
//! - `home` — dashboard, expenses tab, tab bar.

pub mod app;
pub mod auth;
pub mod home;
pub mod wizard;
