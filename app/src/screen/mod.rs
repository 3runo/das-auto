//! Screen components (pure view layer).
//!
//! - `app` — the root `App` component: state wiring + boot.
//! - `auth` — login / signup screen.
//! - `wizard` — two-step "add vehicle" wizard.
//! - `home` — dashboard + bottom tab bar shell.
//! - `home_tab` — Home tab component.
//! - `next_deadline_card` — "Next deadline" card component.
//! - `spending_card` — "Spending this month" card component.
//! - `vehicle_card` — Vehicle card component.
//! - `profile_tab` — Profile tab component.
//! - `tab_button` — Tab button component.
//! - `expenses_tab` — Expenses tab component.
//! - `expense_form_card` — Expense form card component.
//! - `expense_row` — Expense row component.
//! - `category_icon` — Expense category labels and icons.
//! - `documents` — document vault screen (T2-2).
//! - `alerts` — deadlines & alert center screen (T2-2).
//! - `parts` — parts search screen (T2-4).

pub mod alerts;
pub mod app;
pub mod auth;
pub mod category_icon;
pub mod documents;
pub mod expense_form_card;
pub mod expense_row;
pub mod expenses_tab;
pub mod home;
pub mod home_tab;
pub mod next_deadline_card;
pub mod parts;
pub mod profile_tab;
pub mod spending_card;
pub mod tab_button;
pub mod vehicle_card;
pub mod wizard;
