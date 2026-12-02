//! App-level state: the concrete backend, the top-level stage/tab enums, and
//! the form state objects (wizard, expense form) shared between screens and
//! actions (rules.md §4 — the UI binds these by name; all I/O services come
//! from `AppBackend`).
//!
//! `AppBackend::make` reads the compile-time env vars via `option_env!`, so
//! an app built without Supabase env vars still runs and shows the
//! unconfigured banner (plan.md §5.1).

use std::sync::Arc;

use dioxus::prelude::*;

use dasauto_core::entities::{ExpenseCategory, FuelType};
#[cfg(not(target_arch = "wasm32"))]
use dasauto_core::store::MemoryStore;
use dasauto_core::store::{keys, LocalStore};
use dasauto_core::vehicle_cache::VehicleCache;
use dasauto_core::Local;
use dasauto_net::SupabaseClient;

/// Re-exported for the screens and actions that render session/vehicle data.
pub use dasauto_core::session::Profile;

/// The Supabase project URL baked in at compile time (`option_env!`); empty
/// when the app was built without `SUPABASE_URL` (unconfigured build, plan
/// §5.1).
pub fn supabase_url() -> &'static str {
    option_env!("SUPABASE_URL").unwrap_or_default()
}

/// Concrete backend: real Supabase client + on-device stores.
///
/// `auth`, `vehicles` and `expenses` are the same client (GoTrue + PostgREST
/// share the session); they are separate fields so the UI binds each
/// service by name.
pub struct AppBackend {
    pub store: Arc<dyn LocalStore>,
    pub auth: Arc<SupabaseClient>,
    pub vehicles: Arc<SupabaseClient>,
    pub expenses: Arc<SupabaseClient>,
    pub cache: Arc<VehicleCache>,
    pub configured: bool,
    /// Whether the on-device store already holds a persisted session
    /// (checked synchronously in `make`). The first paint uses this to
    /// pick the initial stage without waiting on an async task: only a
    /// persisted session needs the splash → restore → home path.
    pub has_saved_session: bool,
    pub base_url: String,
    pub publishable_key: String,
}

impl AppBackend {
    /// Builds the backend from compile-time env vars (`option_env!`).
    pub fn make() -> Self {
        let store = make_store();
        let base_url = supabase_url().to_string();
        let publishable_key = option_env!("SUPABASE_PUBLISHABLE_KEY")
            .unwrap_or_default()
            .to_string();
        let configured = !base_url.is_empty() && !publishable_key.is_empty();
        let auth = if configured {
            Arc::new(SupabaseClient::new(
                Some(base_url.clone()),
                Some(publishable_key.clone()),
                store.clone(),
            ))
        } else {
            Arc::new(SupabaseClient::new(None, None, store.clone()))
        };
        let cache = Arc::new(VehicleCache::new(store.clone()));
        // Synchronous: the first paint must not wait on an async task
        // (the 0.8-alpha mobile runtime can leave spawned tasks pending,
        // which froze the app on the splash). Only a persisted session
        // needs the async restore path.
        let has_saved_session = matches!(store.get_raw(keys::SESSION), Ok(Some(_)));
        Self {
            store,
            auth: auth.clone(),
            vehicles: auth.clone(),
            expenses: auth,
            cache,
            configured,
            has_saved_session,
            base_url,
            publishable_key,
        }
    }
}

impl Clone for AppBackend {
    fn clone(&self) -> Self {
        Self {
            store: self.store.clone(),
            auth: self.auth.clone(),
            vehicles: self.vehicles.clone(),
            expenses: self.expenses.clone(),
            cache: self.cache.clone(),
            configured: self.configured,
            has_saved_session: self.has_saved_session,
            base_url: self.base_url.clone(),
            publishable_key: self.publishable_key.clone(),
        }
    }
}

impl PartialEq for AppBackend {
    fn eq(&self, other: &Self) -> bool {
        self.configured == other.configured
            && self.has_saved_session == other.has_saved_session
            && self.base_url == other.base_url
            && Arc::ptr_eq(&self.store, &other.store)
            && Arc::ptr_eq(&self.auth, &other.auth)
            && Arc::ptr_eq(&self.vehicles, &other.vehicles)
            && Arc::ptr_eq(&self.expenses, &other.expenses)
            && Arc::ptr_eq(&self.cache, &other.cache)
            && self.publishable_key == other.publishable_key
    }
}

/// `localStorage` on the web target, in-memory elsewhere (T1-2/T1-3).
#[cfg(target_arch = "wasm32")]
fn make_store() -> Arc<dyn LocalStore> {
    Arc::new(dasauto_net::store::GlooStore)
}

#[cfg(not(target_arch = "wasm32"))]
fn make_store() -> Arc<dyn LocalStore> {
    Arc::new(MemoryStore::default())
}

/// Top-level app stage (T1-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// First render: checking for a saved session (splash).
    Booting,
    /// No session: login / signup screen.
    NoAuth,
    /// Logged in: tabbed home screen.
    Home,
    /// Add-vehicle wizard overlay.
    AddVehicle,
}

/// Bottom tab bar (T1-3; T3/T4 add content).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Expenses,
    Documents,
    Parts,
    Profile,
}

impl Tab {
    pub const ALL: [Tab; 5] = [
        Tab::Home,
        Tab::Expenses,
        Tab::Documents,
        Tab::Parts,
        Tab::Profile,
    ];
}

/// Non-blocking status bar (T1-3).
#[derive(Debug, Clone)]
pub enum Banner {
    /// Built without Supabase env vars — all network actions are disabled.
    /// Shown at boot when `!backend.configured` (wired in T1-3); pending.
    #[allow(dead_code)]
    Unconfigured,
    /// Background refresh failed; stale cache data stays on screen (D11).
    SyncFailed(String),
}

/// Login vs. signup mode of the auth screen (T1-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthMode {
    SignIn,
    SignUp,
}

/// Add-vehicle wizard state (T1-3). Signals are created once per app
/// lifetime via `use_hook` (the dioxus 0.8 pattern for custom state).
#[derive(Debug, Clone, Copy)]
pub struct Wizard {
    pub step: Signal<u8>,
    pub make: Signal<String>,
    pub model: Signal<String>,
    pub version: Signal<String>,
    pub year: Signal<String>,
    pub fuel: Signal<FuelType>,
    pub plate: Signal<String>,
    pub uf: Signal<String>,
    pub renavam: Signal<String>,
    pub error: Signal<Option<String>>,
    pub busy: Signal<bool>,
}

impl Wizard {
    pub(crate) fn new() -> Self {
        Self {
            step: Signal::new(1),
            make: Signal::new(String::new()),
            model: Signal::new(String::new()),
            version: Signal::new(String::new()),
            year: Signal::new(String::new()),
            fuel: Signal::new(FuelType::Flex),
            plate: Signal::new(String::new()),
            uf: Signal::new(String::new()),
            renavam: Signal::new(String::new()),
            error: Signal::new(None),
            busy: Signal::new(false),
        }
    }

    /// Clears every wizard field back to the first step.
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// Stable wizard state for the app lifetime.
pub fn use_wizard() -> Wizard {
    use_hook(Wizard::new)
}

/// Today as `AAAA-MM-DD` — the expense form's default date (plan §5.2).
pub fn today_input() -> String {
    Local::now().date_naive().to_string()
}

/// Expense form state (T2-1). Fields are text until saved; validation happens
/// in the actions module so the entity's rules stay in `dasauto-core`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpenseForm {
    pub category: Signal<ExpenseCategory>,
    pub title: Signal<String>,
    pub amount: Signal<String>,
    pub date: Signal<String>,
    pub odometer: Signal<String>,
    pub location: Signal<String>,
    pub error: Signal<Option<String>>,
    pub busy: Signal<bool>,
}

impl ExpenseForm {
    pub(crate) fn new() -> Self {
        Self {
            category: Signal::new(ExpenseCategory::Fuel),
            title: Signal::new(String::new()),
            amount: Signal::new(String::new()),
            date: Signal::new(today_input()),
            odometer: Signal::new(String::new()),
            location: Signal::new(String::new()),
            error: Signal::new(None),
            busy: Signal::new(false),
        }
    }

    /// Clears the fields but keeps the category; the date goes back to today.
    pub fn reset(&mut self) {
        self.title.set(String::new());
        self.amount.set(String::new());
        self.date.set(today_input());
        self.odometer.set(String::new());
        self.location.set(String::new());
        self.error.set(None);
        self.busy.set(false);
    }
}

/// Stable expense-form state for the app lifetime.
pub fn use_expense_form() -> ExpenseForm {
    use_hook(ExpenseForm::new)
}

/// Display name for a vehicle: `Make Model Version` (version optional).
pub fn vehicle_name(v: &dasauto_core::entities::Vehicle) -> String {
    let version = v.version.as_deref().unwrap_or("");
    if version.is_empty() {
        format!("{} {}", v.make, v.model)
    } else {
        format!("{} {} {}", v.make, v.model, version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_str_formats_brl_with_thousands_separator() {
        use crate::i18n;
        assert_eq!(i18n::money_str(123_456), "R$ 1.234,56");
        assert_eq!(i18n::money_str(0), "R$ 0,00");
        assert_eq!(i18n::money_str(-99), "-R$ 0,99");
        assert_eq!(i18n::money_str(1_000_000), "R$ 10.000,00");
    }
}
