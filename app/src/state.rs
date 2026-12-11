use dasauto_core::Uuid;
use dioxus::prelude::*;
use dioxus::prelude::{use_hook, Signal};
use std::sync::Arc;

use dasauto_core::api::{
    DeadlineService, DocumentService, ExpenseService, SavedPartsSearchService, VehicleService,
};
use dasauto_core::entities::ExpenseCategory;
#[cfg(not(target_arch = "wasm32"))]
use dasauto_core::store::MemoryStore;
use dasauto_core::store::{keys, LocalStore};
use dasauto_core::sync::SyncQueue;
use dasauto_core::vehicle_cache::VehicleCache;
use dasauto_core::Local;
use dasauto_net::{LocalServices, MLPartsClient, SupabaseClient};

/// Re-exported for the screens and actions that render session/vehicle data.
pub use dasauto_core::session::Profile;

/// The Supabase project URL baked in at compile time (`option_env!`); empty
/// when the app was built without `SUPABASE_URL` (unconfigured build, plan
/// #5.1).
pub fn supabase_url() -> &'static str {
    option_env!("SUPABASE_URL").unwrap_or_default()
}

/// Concrete backend: Supabase client (when configured) + local store.
///
/// When configured, `auth`/`vehicles`/`expenses`/`documents`/`deadlines`
/// are the same client (GoTrue + PostgREST share the session). When
/// unconfigured, the three data services point at [`LocalServices`] (the
/// MVP path — offline-first against the local store, D5 revision);
/// `vehicles` stays on the per-user `VehicleCache` (T1-3 design) — the
/// cache is the app's source of truth and the background refresh re-reads
/// it through the (inert) vehicle service.
pub struct AppBackend {
    pub store: Arc<dyn LocalStore>,
    pub auth: Arc<SupabaseClient>,
    pub vehicles: Arc<dyn VehicleService>,
    pub expenses: Arc<dyn ExpenseService>,
    pub documents: Arc<dyn DocumentService>,
    pub deadlines: Arc<dyn DeadlineService>,
    pub cache: Arc<VehicleCache>,
    pub configured: bool,
    /// Whether the on-device store already holds a persisted session
    /// (checked synchronously in `make`). The first paint uses this to
    /// pick the initial stage without waiting on an async task: only a
    /// *persisted* session needs the restore path.
    pub saved_session_val: dioxus::prelude::Signal<bool>,
    pub selected_vehicle_id: dioxus::prelude::Signal<Option<Uuid>>,
    pub base_url: String,
    pub publishable_key: String,
    pub sync_queue: Arc<dyn SyncQueue>,
    /// Mercado Livre parts proxy client (T2-4). `None` fn_url → every search
    /// returns `PartsError::Upstream` (mapped to a pt-BR banner by the UI).
    pub parts: Arc<MLPartsClient>,
    pub saved_parts_searches: Arc<dyn SavedPartsSearchService>,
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
        // Offline-first MVP path (D5 revision): with no Supabase config the
        // data services read/write the local store. The app never blocks on
        // the network in this mode — every write lands in the store first.
        let local = Arc::new(LocalServices::new(store.clone()));
        let vehicles: Arc<dyn VehicleService> = auth.clone();
        let expenses: Arc<dyn ExpenseService> = if configured {
            auth.clone()
        } else {
            local.clone()
        };
        let documents: Arc<dyn DocumentService> = if configured {
            auth.clone()
        } else {
            local.clone()
        };
        let deadlines: Arc<dyn DeadlineService> = if configured {
            auth.clone()
        } else {
            local.clone()
        };
        let cache = Arc::new(VehicleCache::new(store.clone()));
        let parts = Arc::new(MLPartsClient::new(if configured {
            Some(base_url.clone())
        } else {
            None
        }));
        let saved_parts_searches: Arc<dyn SavedPartsSearchService> = if configured {
            auth.clone()
        } else {
            local.clone()
        };
        // Synchronous: the first paint must not wait on an async task
        // (the 0.8-alpha runtime drops a spawned task before its first `await`,
        // which froze the app on the splash for every persisted session). Only a
        // persisted session needs the async restore path.
        let saved_session_val = matches!(store.get_raw(keys::SESSION), Ok(Some(_)));
        let selected_vehicle_id = Signal::new(store.get_selected_vehicle().unwrap_or(None));
        // Build sync_queue before the Self initializer: store.clone() must run
        // while store is still owned (the struct fields are evaluated in
        // declaration order, and `store` is the first field — cloning it later
        // would be a use-after-move).
        let sync_queue: Arc<dyn SyncQueue> =
            Arc::new(dasauto_core::sync::PersistentSyncQueue::new(store.clone()));
        Self {
            store,
            auth,
            vehicles,
            expenses,
            documents,
            deadlines,
            cache,
            parts,
            saved_parts_searches,
            configured,
            saved_session_val: Signal::new(saved_session_val),
            selected_vehicle_id,
            base_url,
            publishable_key,
            sync_queue,
        }
    }

    pub fn saved_session_signal(&self) -> &dioxus::prelude::Signal<bool> {
        &self.saved_session_val
    }
}

impl Clone for AppBackend {
    fn clone(&self) -> Self {
        Self {
            store: self.store.clone(),
            auth: self.auth.clone(),
            vehicles: self.vehicles.clone(),
            expenses: self.expenses.clone(),
            documents: self.documents.clone(),
            deadlines: self.deadlines.clone(),
            cache: self.cache.clone(),
            configured: self.configured,
            saved_session_val: self.saved_session_val,
            selected_vehicle_id: self.selected_vehicle_id,
            base_url: self.base_url.clone(),
            publishable_key: self.publishable_key.clone(),
            sync_queue: self.sync_queue.clone(),
            parts: self.parts.clone(),
            saved_parts_searches: self.saved_parts_searches.clone(),
        }
    }
}

impl PartialEq for AppBackend {
    fn eq(&self, other: &Self) -> bool {
        self.configured == other.configured
            && (self.saved_session_val)() == (other.saved_session_val)()
            && self.base_url == other.base_url
            && Arc::ptr_eq(&self.store, &other.store)
            && Arc::ptr_eq(&self.auth, &other.auth)
            && Arc::ptr_eq(&self.vehicles, &other.vehicles)
            && Arc::ptr_eq(&self.expenses, &other.expenses)
            && Arc::ptr_eq(&self.documents, &other.documents)
            && Arc::ptr_eq(&self.deadlines, &other.deadlines)
            && Arc::ptr_eq(&self.saved_parts_searches, &other.saved_parts_searches)
            && Arc::ptr_eq(&self.cache, &other.cache)
            && self.publishable_key == other.publishable_key
            && Arc::ptr_eq(&self.parts, &other.parts)
    }
}

/// EventHandler is a simple wrapper around a closure for UI event handling.
/// It is used to pass callbacks across components while keeping the component
/// functions pure and testable.
#[allow(dead_code)]
#[derive(Clone)]
pub struct AppEventHandler<T, Args> {
    pub callback: Arc<dyn Fn(Args) -> T + Send + Sync>,
}

#[allow(dead_code)]
impl<T, Args> AppEventHandler<T, Args> {
    pub fn new<F>(callback: F) -> Self
    where
        F: Fn(Args) -> T + Send + Sync + 'static,
    {
        Self {
            callback: Arc::new(callback),
        }
    }

    pub fn call(&self, args: Args) -> T {
        (self.callback)(args)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthMode {
    SignIn,
    SignUp,
}

#[derive(Debug, Clone)]
pub enum Banner {
    SyncFailed(String),
    /// A non-error confirmation (e.g. "Comparação salva").
    Info(String),
    #[allow(dead_code)]
    Unconfigured,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Booting,
    Home,
    NoAuth,
    AddVehicle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Expenses,
    Documents,
    Alerts,
    Parts,
    Profile,
}

impl Tab {
    pub const ALL: [Tab; 6] = [
        Tab::Home,
        Tab::Expenses,
        Tab::Documents,
        Tab::Alerts,
        Tab::Parts,
        Tab::Profile,
    ];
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
/// in the actions module so the entity's rules stay in `dasauto_core`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpenseForm {
    pub category: dioxus::prelude::Signal<ExpenseCategory>,
    pub title: dioxus::prelude::Signal<String>,
    pub amount: dioxus::prelude::Signal<String>,
    pub date: dioxus::prelude::Signal<String>,
    pub odometer: dioxus::prelude::Signal<String>,
    pub location: dioxus::prelude::Signal<String>,
    pub notes: dioxus::prelude::Signal<String>,
    /// When `Some`, the form is in edit mode for this expense id (the save
    /// action routes to `update` instead of `create`).
    pub editing_id: dioxus::prelude::Signal<Option<Uuid>>,
    pub error: dioxus::prelude::Signal<Option<String>>,
    pub busy: dioxus::prelude::Signal<bool>,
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
            notes: Signal::new(String::new()),
            editing_id: Signal::new(None),
            error: Signal::new(None),
            busy: Signal::new(false),
        }
    }

    /// Clears the fields but keeps the category; the date goes back to today.
    /// Also exits edit mode (the caller re-arms it when editing).
    pub fn reset(&mut self) {
        self.title.set(String::new());
        self.amount.set(String::new());
        self.date.set(today_input());
        self.odometer.set(String::new());
        self.location.set(String::new());
        self.notes.set(String::new());
        self.editing_id.set(None);
        self.error.set(None);
        self.busy.set(false);
    }

    /// Populates the form from an existing expense (edit mode).
    pub fn fill_from(&mut self, e: &dasauto_core::entities::Expense) {
        self.category.set(e.category);
        self.title.set(e.title.clone());
        self.amount.set(format!(
            "{},{:02}",
            e.amount_cents / 100,
            e.amount_cents % 100
        ));
        self.date.set(e.occurred_on.to_string());
        self.odometer
            .set(e.odometer_km.map(|km| km.to_string()).unwrap_or_default());
        self.location.set(e.location.clone().unwrap_or_default());
        self.notes.set(e.notes.clone().unwrap_or_default());
        self.editing_id.set(Some(e.id));
        self.error.set(None);
    }
}

/// Stable expense-form state for the app lifetime.
pub fn use_expense_form() -> ExpenseForm {
    use_hook(ExpenseForm::new)
}

/// Document form state (T2-2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DocumentForm {
    pub name: dioxus::prelude::Signal<String>,
    pub doc_type: dioxus::prelude::Signal<dasauto_core::entities::DocType>,
    pub valid_from: dioxus::prelude::Signal<String>,
    pub valid_until: dioxus::prelude::Signal<String>,
    pub error: dioxus::prelude::Signal<Option<String>>,
    pub busy: dioxus::prelude::Signal<bool>,
}

impl DocumentForm {
    pub(crate) fn new() -> Self {
        Self {
            name: Signal::new(String::new()),
            doc_type: Signal::new(dasauto_core::entities::DocType::Crlv),
            valid_from: Signal::new(String::new()),
            valid_until: Signal::new(String::new()),
            error: Signal::new(None),
            busy: Signal::new(false),
        }
    }

    pub fn reset(&mut self) {
        self.name.set(String::new());
        self.doc_type.set(dasauto_core::entities::DocType::Crlv);
        self.valid_from.set(String::new());
        self.valid_until.set(String::new());
        self.error.set(None);
        self.busy.set(false);
    }
}

/// Stable document-form state for the app lifetime.
pub fn use_document_form() -> DocumentForm {
    use_hook(DocumentForm::new)
}

/// Alert/Deadline form state (T2-2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlertForm {
    pub label: dioxus::prelude::Signal<String>,
    pub kind: dioxus::prelude::Signal<dasauto_core::entities::DeadlineKind>,
    pub due_on: dioxus::prelude::Signal<String>,
    pub deep_link: dioxus::prelude::Signal<String>,
    pub error: dioxus::prelude::Signal<Option<String>>,
    pub busy: dioxus::prelude::Signal<bool>,
}

impl AlertForm {
    pub(crate) fn new() -> Self {
        Self {
            label: Signal::new(String::new()),
            kind: Signal::new(dasauto_core::entities::DeadlineKind::Ipva),
            due_on: Signal::new(String::new()),
            deep_link: Signal::new(String::new()),
            error: Signal::new(None),
            busy: Signal::new(false),
        }
    }

    pub fn reset(&mut self) {
        self.label.set(String::new());
        self.kind.set(dasauto_core::entities::DeadlineKind::Ipva);
        self.due_on.set(String::new());
        self.deep_link.set(String::new());
        self.error.set(None);
        self.busy.set(false);
    }
}

/// Stable alert-form state for the app lifetime.
pub fn use_alert_form() -> AlertForm {
    use_hook(AlertForm::new)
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

    #[test]
    fn money_str_formats_brl_with_thousands_separator() {
        use crate::i18n;
        assert_eq!(i18n::money_str(123_456), "R$ 1.234,56");
        assert_eq!(i18n::money_str(0), "R$ 0,00");
        assert_eq!(i18n::money_str(-99), "-R$ 0,99");
        assert_eq!(i18n::money_str(1_000_000), "R$ 10.000,00");
    }
}

#[allow(dead_code)]
pub fn use_selected_vehicle(backend: AppBackend) -> (Signal<Option<Uuid>>, EventHandler<Uuid>) {
    let id = backend.selected_vehicle_id;
    let mut backend_for_handler = backend.clone();
    let handler = EventHandler::new(move |new_id| {
        backend_for_handler.selected_vehicle_id.set(Some(new_id));
        let _ = backend_for_handler.store.set_selected_vehicle(new_id);
    });
    (id, handler)
}

#[cfg(target_arch = "wasm32")]
fn make_store() -> Arc<dyn LocalStore> {
    Arc::new(dasauto_net::store::GlooStore)
}

#[cfg(not(target_arch = "wasm32"))]
fn make_store() -> Arc<dyn LocalStore> {
    Arc::new(MemoryStore::default())
}

#[derive(Debug, Clone, Copy)]
pub struct Wizard {
    pub step: dioxus::prelude::Signal<u8>,
    pub make: dioxus::prelude::Signal<String>,
    pub model: dioxus::prelude::Signal<String>,
    pub version: dioxus::prelude::Signal<Option<String>>,
    pub year: dioxus::prelude::Signal<i32>,
    pub fuel: dioxus::prelude::Signal<dasauto_core::entities::FuelType>,
    pub plate: dioxus::prelude::Signal<String>,
    pub renavam: dioxus::prelude::Signal<Option<String>>,
    pub uf: dioxus::prelude::Signal<String>,
    pub error: dioxus::prelude::Signal<Option<String>>,
    pub busy: dioxus::prelude::Signal<bool>,
}

impl Wizard {
    pub fn new() -> Self {
        Self {
            step: Signal::new(1),
            make: Signal::new(String::new()),
            model: Signal::new(String::new()),
            version: Signal::new(None),
            year: Signal::new(0),
            fuel: Signal::new(dasauto_core::entities::FuelType::Flex),
            plate: Signal::new(String::new()),
            renavam: Signal::new(None),
            uf: Signal::new(String::new()),
            error: Signal::new(None),
            busy: Signal::new(false),
        }
    }

    pub fn reset(&mut self) {
        self.step.set(1);
        self.make.set(String::new());
        self.model.set(String::new());
        self.version.set(None);
        self.year.set(0);
        self.fuel.set(dasauto_core::entities::FuelType::Flex);
        self.plate.set(String::new());
        self.renavam.set(None);
        self.uf.set(String::new());
        self.error.set(None);
        self.busy.set(false);
    }
}
