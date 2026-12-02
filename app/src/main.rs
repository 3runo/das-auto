//! Das Auto app crate (UI + glue, rules.md §4).
//!
//! Module map (the split that keeps the plan's next tasks localizable):
//! - `state`  — app-level state: `AppBackend`, stage/tab enums, form objects.
//! - `actions`— business logic: every non-view behavior (auth, wizard,
//!              expenses, sync, stylesheet injection).
//! - `screen` — Dioxus components (pure view; no I/O, no validation).
//! - `i18n`   — the only place user-facing pt-BR strings live (D12).
//!
//! `core` (domain) and `net` (I/O) are separate workspace crates; this crate
//! never talks to HTTP or storage directly.

mod actions;
mod errors;
mod i18n;
mod screen;
mod state;

use screen::app::App;

pub fn main() {
    dioxus::launch(App);
}
