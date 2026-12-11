//! Business logic of the app — the half of the old `main.rs` that has no rsx.
//!
//! Every action takes the signals it updates plus the `AppBackend`; screens
//! call them from `EventHandler` closures, so the `#[component]` files under
//! `screen/` stay pure view code (rules.md §4: business logic never lives
//! inside a component's render).
//!
//! Error text is mapped in `crate::errors` (never here, so `core` error types
//! never leak into UI modules).
//!
use dioxus::prelude::*;

use dasauto_core::api::{
    AuthService, DeadlineService, DocumentService, ExpenseService, RepoError,
    SavedPartsSearchService, VehicleService,
};
use dasauto_core::entities::{Deadline, Document, Expense, SavedPartsSearch, Vehicle};
use dasauto_core::money::Money;
use dasauto_core::parts::{PartsError, PartsSearchProvider};
use dasauto_core::session::{Profile, Session};
use dasauto_core::store::keys;
use dasauto_core::sync::{SyncEntity, SyncOp};
use dasauto_core::Uuid;

use crate::errors;
use crate::i18n;
use crate::state::{
    AlertForm, AppBackend, AuthMode, Banner, DocumentForm, ExpenseForm, Stage, Tab, Wizard,
};

/// Enters the logged-in stage: paints the vehicle cache immediately, then
/// refreshes from Supabase in the background (T1-3 load sequence,
/// stale-while-revalidate).
#[allow(clippy::too_many_arguments)]
pub fn enter_home(
    backend: &AppBackend,
    session: Session,
    mut stage: Signal<Stage>,
    mut active_tab: Signal<Tab>,
    mut profile: Signal<Option<Profile>>,
    mut vehicles: Signal<Vec<Vehicle>>,
    mut syncing: Signal<bool>,
    mut banner: Signal<Option<Banner>>,
) {
    profile.set(Some(session.profile()));
    let user_id = session.user_id;
    let cached = backend.cache.load(&user_id);
    vehicles.set(cached);
    banner.set(None);
    active_tab.set(Tab::Home);
    stage.set(Stage::Home);

    let vehicles_svc = backend.vehicles.clone();
    let cache = backend.cache.clone();
    spawn(async move {
        syncing.set(true);
        match VehicleService::list(vehicles_svc.as_ref()).await {
            Ok(rows) => {
                if cache.save(&user_id, &rows).is_err() {
                    // Refresh succeeded; persisting the cache failed. Rare;
                    // surface it but keep the fresh rows on screen.
                    banner.set(Some(Banner::SyncFailed(i18n::ERR_OFFLINE.to_string())));
                }
                vehicles.set(rows);
            }
            Err(RepoError::NoSession) => {
                // Session expired mid-flight: drop back to login.
                stage.set(Stage::NoAuth);
            }
            Err(e) => {
                // Stale cache stays on screen (D11).
                banner.set(Some(Banner::SyncFailed(errors::repo_error_text(&e))));
            }
        }
        syncing.set(false);
    });
}

/// Clears the whole app state and returns to the login screen (T1-3 logout).
#[allow(clippy::too_many_arguments)]
pub fn sign_out(
    backend: AppBackend,
    mut profile: Signal<Option<Profile>>,
    mut vehicles: Signal<Vec<Vehicle>>,
    mut banner: Signal<Option<Banner>>,
    mut auth_email: Signal<String>,
    mut auth_password: Signal<String>,
    mut stage: Signal<Stage>,
) {
    spawn(async move {
        if let Some(uid) = profile.read().as_ref().map(|p| p.id.clone()) {
            backend.cache.clear(&uid);
            let _ = backend.auth.sign_out().await;
        }
        vehicles.set(Vec::new());
        profile.set(None);
        banner.set(None);
        auth_email.set(String::new());
        auth_password.set(String::new());
        stage.set(Stage::NoAuth);
    });
}

/// Email sign-in / sign-up submission (auth screen). The outcome is binary:
/// success → home, failure → inline error.
#[allow(clippy::too_many_arguments)]
pub fn submit_auth(
    backend: AppBackend,
    mode: AuthMode,
    email: Signal<String>,
    password: Signal<String>,
    mut busy: Signal<bool>,
    mut error: Signal<Option<String>>,
    stage: Signal<Stage>,
    active_tab: Signal<Tab>,
    profile: Signal<Option<Profile>>,
    vehicles: Signal<Vec<Vehicle>>,
    syncing: Signal<bool>,
    banner: Signal<Option<Banner>>,
) {
    let email = email.read().trim().to_string();
    let password = password.read().to_string();
    busy.set(true);
    spawn(async move {
        match mode {
            AuthMode::SignIn => match backend.auth.sign_in_email(&email, &password).await {
                Ok(s) => enter_home(
                    &backend, s, stage, active_tab, profile, vehicles, syncing, banner,
                ),
                Err(e) => error.set(Some(errors::auth_error_text(&e))),
            },
            AuthMode::SignUp => match backend.auth.sign_up_email(&email, &password).await {
                Ok(ok) => match ok {
                    dasauto_core::api::SignUpOutcome::Authenticated(s) => enter_home(
                        &backend, s, stage, active_tab, profile, vehicles, syncing, banner,
                    ),
                    dasauto_core::api::SignUpOutcome::ConfirmationSent => {
                        error.set(Some(i18n::INFO_CONFIRM.to_string()));
                    }
                },
                Err(e) => error.set(Some(errors::auth_error_text(&e))),
            },
        }
        busy.set(false);
    });
}

/// Switches the auth screen between sign-in and sign-up, clearing any
/// leftover error/info line. The screen passes the *requested* mode.
pub fn switch_auth_mode_forced(
    mut mode: Signal<AuthMode>,
    mut error: Signal<Option<String>>,
    mut info: Signal<Option<String>>,
    mut busy: Signal<bool>,
    requested: AuthMode,
) {
    mode.set(requested);
    error.set(None);
    info.set(None);
    busy.set(false);
}

/// Toggles the auth screen between sign-in and sign-up.
#[allow(dead_code)]
pub fn switch_auth_mode(
    mut mode: Signal<AuthMode>,
    mut error: Signal<Option<String>>,
    mut info: Signal<Option<String>>,
    mut busy: Signal<bool>,
) {
    mode.set(if mode() == AuthMode::SignIn {
        AuthMode::SignUp
    } else {
        AuthMode::SignIn
    });
    error.set(None);
    info.set(None);
    busy.set(false);
}

/// Starts the Google OAuth flow (T1-3): mint a PKCE pair, store the verifier
/// for the callback, and redirect the browser to the authorize URL.
///
/// The redirect target is the page's origin on the web (where the OAuth
/// callback must land); unconfigured builds (no Supabase URL) just arm the
/// busy state and stay put.
pub fn start_google_auth(backend: AppBackend, mut busy: Signal<bool>) {
    let (verifier, challenge) = dasauto_net::oauth::pkce_pair();
    let redirect_to = current_redirect_origin();
    let url = dasauto_net::oauth::authorize_url(&backend.base_url, &challenge, &redirect_to);
    let _ = backend.store.set_raw(keys::PKCE_VERIFIER, &verifier);
    // Only the web target has a browser to redirect; the mobile webview
    // navigates via the same `location` (wasm-in-webview).
    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_href(&url);
    }
    busy.set(true);
    drop(url);
}

/// (web) The page's current origin, or the dev-server URL when there is none.
#[cfg(target_arch = "wasm32")]
fn current_redirect_origin() -> String {
    let origin = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    if origin.is_empty() {
        "http://localhost:5173".to_string()
    } else {
        origin
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn current_redirect_origin() -> String {
    String::new()
}

/// (web) Pull `?code=…` off the URL + the stored PKCE verifier, clearing the
/// verifier so a refresh can't re-exchange the code.
#[cfg(target_arch = "wasm32")]
pub fn take_pkce_callback(
    store: &std::sync::Arc<dyn dasauto_core::store::LocalStore>,
) -> Option<(String, String)> {
    let window = web_sys::window()?;
    // web-sys `Location::search()` is `Result<String, JsValue>`; unwrap the Ok
    // string, then strip the `?code=` prefix.
    let search = window.location().search().ok()?;
    let code = search.strip_prefix("?code=")?;
    if code.is_empty() {
        return None;
    }
    let verifier = store.get_raw(keys::PKCE_VERIFIER).ok()??;
    // The verifier is cleared so a refresh returns None here — re-exchange is
    // impossible even though the `?code=…` query stays in the URL (web-sys
    // `History` has no hash-only rewrite; the URL cleanup is cosmetic).
    let _ = store.remove_raw(keys::PKCE_VERIFIER);
    Some((code.to_string(), verifier))
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub fn take_pkce_callback(
    _store: &std::sync::Arc<dyn dasauto_core::store::LocalStore>,
) -> Option<(String, String)> {
    // No browser on native targets; the OAuth callback never lands here.
    None
}

/// The wizard's "Next" button: validates step 1 (make/model/year/plate/UF
/// required, year in range) before revealing step 2.
pub fn wizard_next(mut wiz: Wizard) {
    let make = wiz.make.read().trim().to_string();
    let model = wiz.model.read().trim().to_string();
    let year_s = wiz.year.read().to_string();
    let plate_raw = wiz.plate.read().trim().to_string();
    let uf = wiz.uf.read().clone();

    if make.is_empty()
        || model.is_empty()
        || year_s.is_empty()
        || plate_raw.is_empty()
        || uf.is_empty()
    {
        wiz.error.set(Some(i18n::ERR_FILL_FIELDS.to_string()));
        return;
    }
    let ok = matches!(year_s.parse::<i32>(), Ok(y) if (1900..=2100).contains(&y));
    if !ok {
        wiz.error.set(Some(i18n::ERR_YEAR.to_string()));
        return;
    }
    wiz.error.set(None);
    wiz.step.set(2);
}

/// The wizard's "Back" button.
pub fn wizard_back(mut wiz: Wizard) {
    wiz.step.set(1);
    wiz.error.set(None);
}

/// The wizard's "Cancel" button: reset and return to home.
pub fn wizard_cancel(mut wiz: Wizard, mut stage: Signal<Stage>) {
    wiz.reset();
    stage.set(Stage::Home);
}

/// The wizard's "Save" button (step 2): validates the plate/renavam via
/// `dasauto_core`, creates the vehicle, and refreshes the list + cache.
#[allow(clippy::too_many_arguments)]
pub fn wizard_save_vehicle(
    mut wiz: Wizard,
    profile: Signal<Option<Profile>>,
    backend: AppBackend,
    mut stage: Signal<Stage>,
    mut vehicles: Signal<Vec<Vehicle>>,
) {
    let uid: Uuid = match profile.read().as_ref() {
        Some(p) => p.id.parse().unwrap_or_else(|_| Uuid::new_v4()),
        None => return,
    };
    let make = wiz.make.read().trim().to_string();
    let model = wiz.model.read().trim().to_string();
    let version = wiz
        .version
        .read()
        .as_ref()
        .map(|s| s.trim())
        .unwrap_or_default()
        .to_string();
    let year_s = wiz.year.read().to_string();
    let fuel_label = wiz.fuel.read().as_str().to_string();
    let plate_raw = wiz.plate.read().trim().to_string();
    let uf = wiz.uf.read().clone();
    let renavam = wiz
        .renavam
        .read()
        .as_ref()
        .map(|s| s.trim())
        .unwrap_or_default()
        .to_string();

    if make.is_empty()
        || model.is_empty()
        || year_s.is_empty()
        || plate_raw.is_empty()
        || uf.is_empty()
    {
        wiz.error.set(Some(i18n::ERR_FILL_FIELDS.to_string()));
        return;
    }
    let year: i32 = match year_s.parse() {
        Ok(y) if (1900..=2100).contains(&y) => y,
        _ => {
            wiz.error.set(Some(i18n::ERR_YEAR.to_string()));
            return;
        }
    };
    let plate = dasauto_core::plate::normalize_plate(&plate_raw);
    if let Err(e) = dasauto_core::plate::validate_plate(&plate) {
        wiz.error.set(Some(e.to_string()));
        return;
    }
    let renavam = match renavam.as_str() {
        "" => None,
        digits => {
            if digits.len() != 11 || !digits.bytes().all(|b| b.is_ascii_digit()) {
                wiz.error.set(Some(i18n::ERR_RENAVAM.to_string()));
                return;
            }
            Some(digits.to_string())
        }
    };

    let now = dasauto_core::Utc::now();
    let vehicle = Vehicle {
        id: Uuid::new_v4(),
        user_id: uid,
        make,
        model,
        version: Some(version),
        year,
        fuel_type: dasauto_core::entities::FuelType::from_label(&fuel_label),
        plate,
        state_uo: uf,
        renavam,
        created_at: now,
        updated_at: now,
    };
    wiz.error.set(None);
    wiz.busy.set(true);
    let cache = backend.cache.clone();
    // Offline-first (D5 revision): with no Supabase config the vehicle is
    // saved to the per-user cache directly — the app never blocks on the
    // network in this mode.
    if !backend.configured {
        let mut all = vehicles.read().clone();
        all.push(vehicle.clone());
        vehicles.set(all.clone());
        let _ = cache.save(&uid.to_string(), &all);
        wiz.reset();
        stage.set(Stage::Home);
        wiz.busy.set(false);
        return;
    }
    spawn(async move {
        match VehicleService::create(backend.vehicles.as_ref(), vehicle.clone()).await {
            Ok(v) => {
                let row_json = serde_json::to_value(&v).expect("vehicle serialization");
                let _ = backend
                    .sync_queue
                    .enqueue(SyncOp::upsert(SyncEntity::Vehicle, row_json));
                let mut all = vehicles.read().clone();
                all.push(v);
                vehicles.set(all.clone());
                let _ = cache.save(&uid.to_string(), &all);
                wiz.reset();
                stage.set(Stage::Home);
            }
            Err(e) => {
                wiz.error.set(Some(errors::repo_error_text(&e)));
            }
        }
        wiz.busy.set(false);
    });
}

/// Fetches every expense for the signed-in user (RLS scopes it server-side);
/// non-deleted rows replace the list signal. Errors surface via the banner
/// instead of failing silently (D3).
pub fn load_expenses(
    app: AppBackend,
    mut expenses: Signal<Vec<Expense>>,
    mut banner: Signal<Option<Banner>>,
) {
    let svc = app.expenses.clone();
    spawn(async move {
        match ExpenseService::list(svc.as_ref()).await {
            Ok(rows) => {
                expenses.set(
                    rows.into_iter()
                        .filter(|e| e.deleted_at.is_none())
                        .collect(),
                );
            }
            Err(e) => {
                banner.set(Some(Banner::SyncFailed(errors::repo_error_text(&e))));
            }
        }
    });
}

/// Saves a new expense (T2-1): client-generated id (D3), then the list
/// refreshes from Supabase so the new row shows up everywhere.
#[allow(clippy::too_many_arguments)]
pub fn save_expense(
    app: AppBackend,
    mut form: ExpenseForm,
    profile: Signal<Option<Profile>>,
    vehicles: Signal<Vec<Vehicle>>,
    expenses: Signal<Vec<Expense>>,
    banner: Signal<Option<Banner>>,
) {
    let category = (form.category)();
    let title = form.title.read().trim().to_string();
    let amount = form.amount.read().to_string();
    let date = form.date.read().to_string();
    let odometer = form.odometer.read().trim().to_string();
    let location = form.location.read().trim().to_string();
    let notes = form.notes.read().trim().to_string();
    let editing_id = (form.editing_id)();
    form.error.set(None);

    if title.is_empty() {
        form.error.set(Some(i18n::EXP_ERR_TITLE.to_string()));
        return;
    }
    // Tolerant parser (both separators, optional R$ prefix) — the strict
    // pt-BR `money::parse` stays for data round-trips (plan §5.2).
    let Some(cents) = Money::parse_input(&amount) else {
        form.error.set(Some(i18n::EXP_ERR_AMOUNT.to_string()));
        return;
    };
    if cents <= 0 {
        form.error.set(Some(i18n::EXP_ERR_AMOUNT.to_string()));
        return;
    }
    let occurred_on = match dasauto_core::NaiveDate::parse_from_str(&date, "%Y-%m-%d") {
        Ok(d) => d,
        Err(_) => {
            form.error.set(Some(i18n::EXP_ERR_DATE.to_string()));
            return;
        }
    };
    // Plan §5.2: the date may be at most tomorrow (planned spend).
    if !dasauto_core::expenses::is_valid_expense_date(
        occurred_on,
        dasauto_core::Local::now().date_naive(),
    ) {
        form.error.set(Some(i18n::EXP_ERR_DATE_FUTURE.to_string()));
        return;
    }
    let odometer_km = match odometer.as_str() {
        "" => None,
        s => match s.parse::<i32>() {
            Ok(km) if (0..=3_000_000).contains(&km) => Some(km),
            _ => {
                form.error.set(Some(i18n::EXP_ERR_ODOMETER.to_string()));
                return;
            }
        },
    };
    let Some(user_id) = profile.read().as_ref().and_then(|p| p.id.parse().ok()) else {
        form.error
            .set(Some(errors::session_gone_text().to_string()));
        return;
    };
    let Some(first_vehicle) = vehicles.read().first().cloned() else {
        form.error
            .set(Some("Cadastre um veículo primeiro".to_string()));
        return;
    };

    form.busy.set(true);
    let svc = app.expenses.clone();
    spawn(async move {
        let now = dasauto_core::Utc::now();
        // Edit mode: keep the original created_at, bump updated_at (D15).
        let existing =
            editing_id.and_then(|id| expenses.read().iter().find(|e| e.id == id).cloned());
        let expense = Expense {
            id: existing.as_ref().map(|e| e.id).unwrap_or_else(Uuid::new_v4),
            vehicle_id: first_vehicle.id,
            user_id,
            category,
            title,
            amount_cents: cents,
            occurred_on,
            odometer_km,
            location: if location.is_empty() {
                None
            } else {
                Some(location)
            },
            notes: if notes.is_empty() { None } else { Some(notes) },
            deleted_at: None,
            created_at: existing.as_ref().map(|e| e.created_at).unwrap_or(now),
            updated_at: now,
        };
        // Serialize before the service call moves `expense`: the queue op
        // needs the JSON row, and the entity is gone after the await.
        let row_json = serde_json::to_value(&expense).expect("expense serialization");
        let result = match existing {
            Some(_) => ExpenseService::update(svc.as_ref(), expense).await,
            None => ExpenseService::create(svc.as_ref(), expense).await,
        };
        match result {
            Ok(_) => {
                form.reset();
                let _ = app
                    .sync_queue
                    .enqueue(SyncOp::upsert(SyncEntity::Expense, row_json));
                load_expenses(app, expenses, banner);
            }
            Err(e) => {
                form.busy.set(false);
                form.error.set(Some(errors::repo_error_text(&e)));
            }
        }
    });
}

/// Pure validation for the expense form's date (plan §5.2: at most
/// Deletes an expense and refreshes the list (confirm bar/toast land in T2-3;
/// this build deletes straight away).
pub fn delete_expense(
    app: AppBackend,
    expenses: Signal<Vec<Expense>>,
    banner: Signal<Option<Banner>>,
    id: Uuid,
) {
    let svc = app.expenses.clone();
    spawn(async move {
        if ExpenseService::remove(svc.as_ref(), id).await.is_ok() {
            let _ = app
                .sync_queue
                .enqueue(SyncOp::delete(SyncEntity::Expense, id));
            load_expenses(app, expenses, banner);
        }
    });
}

/// Removes a vehicle from the on-screen list, then a best-effort server delete
/// (T1-3). The list update is synchronous (immediate UI feedback); the remote
/// delete is fire-and-forget — `VehicleService::remove` never fails the UI,
/// and the next home entry re-syncs the authoritative list. Kept as an action
/// (not inlined in the component) so the "Remover veículo?" confirm flow stays
/// in the business-logic layer (rules.md §4).
pub fn vehicle_remove(
    app: AppBackend,
    profile: Signal<Option<Profile>>,
    mut vehicles: Signal<Vec<Vehicle>>,
    id: Uuid,
) {
    let new_list: Vec<Vehicle> = vehicles
        .read()
        .iter()
        .filter(|v| v.id != id)
        .cloned()
        .collect();
    vehicles.set(new_list.clone());
    // Offline-first: persist the filtered list to the per-user cache right
    // away, so the vehicle doesn't reappear on the next home entry.
    if let Some(uid) = profile.read().as_ref().map(|p| p.id.clone()) {
        let _ = app.cache.save(&uid, &new_list);
    }
    let svc = app.vehicles.clone();
    spawn(async move {
        if VehicleService::remove(svc.as_ref(), id).await.is_ok() {
            let _ = app
                .sync_queue
                .enqueue(SyncOp::delete(SyncEntity::Vehicle, id));
        }
    });
}

/// The expenses summary line ("este mês — Dezembro de 2026: R$ 1.500,00
/// (↑ 50% vs. mês anterior)") or `None` when the list is empty.
pub fn summary_text(expenses: &[Expense]) -> Option<String> {
    let rows: Vec<Expense> = expenses
        .iter()
        .filter(|e| e.deleted_at.is_none())
        .cloned()
        .collect();
    if rows.is_empty() {
        return None;
    }
    let summary =
        dasauto_core::expenses::month_summary(&rows, dasauto_core::Local::now().date_naive());
    let delta = match summary.delta_pct {
        Some(p) if p > 0 => i18n::EXP_DELTA_UP.replace("{}", &p.to_string()),
        Some(p) if p < 0 => i18n::EXP_DELTA_DOWN.replace("{}", &p.abs().to_string()),
        Some(_) => i18n::EXP_DELTA_SAME.to_string(),
        None => i18n::EXP_DELTA_NONE.to_string(),
    };
    Some(format!(
        "{} — {}: {}  ({})",
        i18n::EXP_MONTH,
        i18n::month_label(summary.current_month.0, summary.current_month.1),
        i18n::money_str(summary.current_total_cents),
        delta,
    ))
}

/// The label text for the "Remover veículo?" bar: the armed vehicle's display
/// name, or an empty string when no vehicle matches.
///
/// Kept as a plain function (no `Signal` involved) so the label logic is
/// unit-testable without a running Dioxus runtime (a `Signal` requires one —
/// `Runtime::current()` panics outside of it, which is what the previous
/// signal-based test hit in dioxus 0.8-alpha).
pub fn confirm_bar_text(name: &str) -> String {
    if name.is_empty() {
        String::new()
    } else {
        format!("{} {name}?", i18n::HOME_REMOVE_Q)
    }
}

/// The "Remover veículo?" bottom bar, or `None` when nothing is armed.
pub fn confirm_bar(
    vehicles: &Signal<Vec<Vehicle>>,
    confirm: &Signal<Option<Uuid>>,
) -> Option<Element> {
    let opt = *confirm.read();
    let uid = opt?;
    let name = vehicles
        .read()
        .iter()
        .find(|v| v.id == uid)
        .map(crate::state::vehicle_name)
        .unwrap_or_default();

    Some(rsx! {
        div { class: "confirm-bar",
            span { {confirm_bar_text(&name)} }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(dead_code)]
    fn vehicle(plate: &str) -> Vehicle {
        let now = dasauto_core::Utc::now();
        Vehicle {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            make: "VW".into(),
            model: "Gol".into(),
            version: None,
            year: 2015,
            fuel_type: dasauto_core::entities::FuelType::Flex,
            plate: plate.into(),
            state_uo: "SP".into(),
            renavam: None,
            created_at: now,
            updated_at: now,
        }
    }

    fn expense(occurred: &str, cents: i64, deleted: bool) -> Expense {
        let now = dasauto_core::Utc::now();
        Expense {
            id: Uuid::new_v4(),
            vehicle_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            category: dasauto_core::entities::ExpenseCategory::Fuel,
            title: "x".into(),
            amount_cents: cents,
            occurred_on: dasauto_core::NaiveDate::parse_from_str(occurred, "%Y-%m-%d").unwrap(),
            odometer_km: None,
            location: None,
            notes: None,
            deleted_at: deleted.then(dasauto_core::Utc::now),
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn money_str_formats_brl_with_thousands_separator() {
        use crate::i18n;
        assert_eq!(i18n::money_str(123_456), "R$ 1.234,56");
        assert_eq!(i18n::money_str(0), "R$ 0,00");
        assert_eq!(i18n::money_str(-99), "-R$ 0,99");
        assert_eq!(i18n::money_str(1_000_000), "R$ 10.000,00");
    }

    #[test]
    fn summary_text_empty_when_no_expenses() {
        assert_eq!(summary_text(&[]), None);
    }

    #[test]
    fn summary_text_shows_month_total_and_delta() {
        let rows = vec![
            expense("2026-12-05", 150_000, false),
            expense("2026-11-05", 100_000, false),
        ];
        let text = summary_text(&rows).unwrap();
        assert!(text.contains("R$ 1.500,00"), "{text}");
        assert!(text.contains("↑ 50%"), "{text}");
    }

    #[test]
    fn summary_text_without_previous_spend_shows_none_hint() {
        let rows = vec![expense("2026-12-05", 100_000, false)];
        let text = summary_text(&rows).unwrap();
        assert!(text.contains(i18n::EXP_DELTA_NONE), "{text}");
    }

    #[test]
    fn summary_text_skips_soft_deleted_rows() {
        let rows = vec![
            expense("2026-12-05", 100_000, false),
            expense("2026-12-06", 999_000, true),
        ];
        let text = summary_text(&rows).unwrap();
        assert!(text.contains("R$ 1.000,00"), "{text}");
        assert!(!text.contains("10.000"), "{text}");
    }

    #[test]
    fn confirm_bar_text_names_the_armed_vehicle() {
        assert_eq!(
            confirm_bar_text("VW Gol"),
            format!("{} VW Gol?", i18n::HOME_REMOVE_Q)
        );
        assert!(confirm_bar_text("").is_empty());
    }
}

/// Loads all documents for the signed-in user (RLS scopes it server-side);
/// non-deleted rows replace the list signal.
pub fn load_documents(
    app: AppBackend,
    mut documents: Signal<Vec<Document>>,
    mut banner: Signal<Option<Banner>>,
) {
    let svc = app.documents.clone();
    spawn(async move {
        match DocumentService::list(svc.as_ref()).await {
            Ok(rows) => {
                documents.set(
                    rows.into_iter()
                        .filter(|d| d.deleted_at.is_none())
                        .collect(),
                );
            }
            Err(e) => {
                banner.set(Some(Banner::SyncFailed(errors::repo_error_text(&e))));
            }
        }
    });
}

/// Saves a new document (T2-2): client-generated id, then the list
/// refreshes from Supabase so the new row shows up everywhere.
#[allow(clippy::too_many_arguments)]
pub fn save_document(
    app: AppBackend,
    mut form: DocumentForm,
    profile: Signal<Option<Profile>>,
    vehicles: Signal<Vec<Vehicle>>,
    documents: Signal<Vec<Document>>,
    banner: Signal<Option<Banner>>,
) {
    let name = form.name.read().trim().to_string();
    let doc_type = (form.doc_type)();
    let valid_from = form.valid_from.read().to_string();
    let valid_until = form.valid_until.read().to_string();
    form.error.set(None);

    if name.is_empty() {
        form.error.set(Some(i18n::DOC_ERR_NAME.to_string()));
        return;
    }
    let valid_from = if valid_from.is_empty() {
        None
    } else {
        match dasauto_core::NaiveDate::parse_from_str(&valid_from, "%Y-%m-%d") {
            Ok(d) => Some(d),
            Err(_) => {
                form.error.set(Some(i18n::DOC_ERR_DATE.to_string()));
                return;
            }
        }
    };
    let valid_until = if valid_until.is_empty() {
        None
    } else {
        match dasauto_core::NaiveDate::parse_from_str(&valid_until, "%Y-%m-%d") {
            Ok(d) => Some(d),
            Err(_) => {
                form.error.set(Some(i18n::DOC_ERR_DATE.to_string()));
                return;
            }
        }
    };
    let Some(user_id) = profile.read().as_ref().and_then(|p| p.id.parse().ok()) else {
        form.error
            .set(Some(errors::session_gone_text().to_string()));
        return;
    };
    let Some(first_vehicle) = vehicles.read().first().cloned() else {
        form.error.set(Some(i18n::DOC_ERR_NO_VEHICLE.to_string()));
        return;
    };

    form.busy.set(true);
    let svc = app.documents.clone();
    let id = Uuid::new_v4();
    spawn(async move {
        let now = dasauto_core::Utc::now();
        let document = Document {
            id,
            vehicle_id: first_vehicle.id,
            user_id,
            name,
            doc_type,
            storage_path: "documents/pending/".to_string(), // placeholder until upload
            valid_from,
            valid_until,
            deleted_at: None,
            created_at: now,
            updated_at: now,
        };
        let row_json = serde_json::to_value(&document).expect("document serialization");
        match DocumentService::create(svc.as_ref(), document).await {
            Ok(_) => {
                form.reset();
                let _ = app
                    .sync_queue
                    .enqueue(SyncOp::upsert(SyncEntity::Document, row_json));
                load_documents(app, documents, banner);
            }
            Err(e) => {
                form.busy.set(false);
                form.error.set(Some(errors::repo_error_text(&e)));
            }
        }
    });
}

/// Uploads a document file (placeholder for T2-2 - full implementation needs file input handling).
pub fn upload_document(
    _app: AppBackend,
    _form: DocumentForm,
    _profile: Signal<Option<Profile>>,
    _vehicles: Signal<Vec<Vehicle>>,
    _documents: Signal<Vec<Document>>,
    _banner: Signal<Option<Banner>>,
) {
    // TODO: Implement file upload to Supabase Storage
    // This requires handling file input in the UI and uploading to the private bucket
}

/// Deletes a document and refreshes the list.
pub fn delete_document(
    app: AppBackend,
    documents: Signal<Vec<Document>>,
    banner: Signal<Option<Banner>>,
    id: Uuid,
) {
    let svc = app.documents.clone();
    spawn(async move {
        if DocumentService::remove(svc.as_ref(), id).await.is_ok() {
            let _ = app
                .sync_queue
                .enqueue(SyncOp::delete(SyncEntity::Document, id));
            load_documents(app, documents, banner);
        }
    });
}

/// Loads all deadlines for the signed-in user (RLS scopes it server-side);
/// non-deleted rows replace the list signal.
pub fn load_deadlines(
    app: AppBackend,
    mut deadlines: Signal<Vec<Deadline>>,
    mut banner: Signal<Option<Banner>>,
) {
    let svc = app.deadlines.clone();
    spawn(async move {
        match DeadlineService::list(svc.as_ref()).await {
            Ok(rows) => {
                deadlines.set(
                    rows.into_iter()
                        .filter(|d| d.deleted_at.is_none())
                        .collect(),
                );
            }
            Err(e) => {
                banner.set(Some(Banner::SyncFailed(errors::repo_error_text(&e))));
            }
        }
    });
}

/// Searches parts via the Mercado Livre proxy (T2-4). Results replace the
/// `results` signal; errors surface via `error` and the banner.
pub fn load_parts(
    app: AppBackend,
    query: String,
    mut results: Signal<Option<dasauto_core::parts::PartsSearch>>,
    mut loading: Signal<bool>,
    mut error: Signal<Option<String>>,
    mut banner: Signal<Option<Banner>>,
) {
    let client = app.parts.clone();
    spawn(async move {
        loading.set(true);
        error.set(None);
        match client.search(&query, 50).await {
            Ok(search) => {
                results.set(Some(search));
            }
            Err(PartsError::Empty(q)) => {
                results.set(None);
                error.set(Some(format!("{} \"{}\"", i18n::PARTS_NO_RESULTS, q)));
            }
            Err(e) => {
                results.set(None);
                let text = errors::parts_error_text(&e);
                error.set(Some(text.clone()));
                banner.set(Some(Banner::SyncFailed(text)));
            }
        }
        loading.set(false);
    });
}

/// Saves a new deadline (T2-2): client-generated id, then the list
/// refreshes from Supabase.
#[allow(clippy::too_many_arguments)]
pub fn save_deadline(
    app: AppBackend,
    mut form: AlertForm,
    profile: Signal<Option<Profile>>,
    vehicles: Signal<Vec<Vehicle>>,
    deadlines: Signal<Vec<Deadline>>,
    banner: Signal<Option<Banner>>,
) {
    let label = form.label.read().trim().to_string();
    let kind = (form.kind)();
    let due_on = form.due_on.read().to_string();
    let deep_link = form.deep_link.read().trim().to_string();
    form.error.set(None);

    if label.is_empty() {
        form.error.set(Some(i18n::ALT_ERR_LABEL.to_string()));
        return;
    }
    let due_on = match dasauto_core::NaiveDate::parse_from_str(&due_on, "%Y-%m-%d") {
        Ok(d) => d,
        Err(_) => {
            form.error.set(Some(i18n::ALT_ERR_DATE.to_string()));
            return;
        }
    };
    let deep_link = if deep_link.is_empty() {
        None
    } else {
        Some(deep_link)
    };
    let Some(user_id) = profile.read().as_ref().and_then(|p| p.id.parse().ok()) else {
        form.error
            .set(Some(errors::session_gone_text().to_string()));
        return;
    };
    let Some(first_vehicle) = vehicles.read().first().cloned() else {
        form.error.set(Some(i18n::ALT_ERR_NO_VEHICLE.to_string()));
        return;
    };

    form.busy.set(true);
    let svc = app.deadlines.clone();
    let id = Uuid::new_v4();
    spawn(async move {
        let now = dasauto_core::Utc::now();
        let deadline = Deadline {
            id,
            vehicle_id: first_vehicle.id,
            user_id,
            kind,
            label,
            due_on,
            paid: false,
            deep_link,
            deleted_at: None,
            created_at: now,
            updated_at: now,
        };
        let row_json = serde_json::to_value(&deadline).expect("deadline serialization");
        match DeadlineService::create(svc.as_ref(), deadline).await {
            Ok(_) => {
                form.reset();
                let _ = app
                    .sync_queue
                    .enqueue(SyncOp::upsert(SyncEntity::Deadline, row_json));
                load_deadlines(app, deadlines, banner);
            }
            Err(e) => {
                form.busy.set(false);
                form.error.set(Some(errors::repo_error_text(&e)));
            }
        }
    });
}

/// Toggles a deadline's paid status (Pagar/Pago) and refreshes the list.
pub fn toggle_deadline_paid(
    app: AppBackend,
    deadlines: Signal<Vec<Deadline>>,
    banner: Signal<Option<Banner>>,
    id: Uuid,
) {
    let svc = app.deadlines.clone();
    // Find the deadline to toggle
    let deadline_to_toggle = deadlines.read().iter().find(|d| d.id == id).cloned();
    if let Some(mut deadline) = deadline_to_toggle {
        deadline.paid = !deadline.paid;
        deadline.updated_at = dasauto_core::Utc::now();
        spawn(async move {
            let row_json = serde_json::to_value(&deadline).expect("deadline toggle serialization");
            if DeadlineService::update(svc.as_ref(), deadline)
                .await
                .is_ok()
            {
                let _ = app
                    .sync_queue
                    .enqueue(SyncOp::upsert(SyncEntity::Deadline, row_json));
                load_deadlines(app, deadlines, banner);
            }
        });
    }
}

/// Deletes a deadline and refreshes the list.
pub fn delete_deadline(
    app: AppBackend,
    deadlines: Signal<Vec<Deadline>>,
    banner: Signal<Option<Banner>>,
    id: Uuid,
) {
    let svc = app.deadlines.clone();
    spawn(async move {
        if DeadlineService::remove(svc.as_ref(), id).await.is_ok() {
            let _ = app
                .sync_queue
                .enqueue(SyncOp::delete(SyncEntity::Deadline, id));
            load_deadlines(app, deadlines, banner);
        }
    });
}

#[test]
fn confirm_bar_text_names_the_armed_vehicle() {
    assert_eq!(
        confirm_bar_text("VW Gol"),
        format!("{} VW Gol?", i18n::HOME_REMOVE_Q)
    );
    assert!(confirm_bar_text("").is_empty());
}

/// Saves a comparison snapshot of the current results (plan §5.4, T2-4):
/// the top-N results as JSON into `saved_parts_searches`. Returns the saved
/// row, or an error string mapped to the form's error field by the caller.
pub fn save_parts_search(
    app: AppBackend,
    results: Signal<Option<dasauto_core::parts::PartsSearch>>,
    sort: Signal<dasauto_core::parts::ListingSort>,
    saved_searches: Signal<Vec<SavedPartsSearch>>,
    profile: Signal<Option<Profile>>,
    vehicles: Signal<Vec<Vehicle>>,
    mut banner: Signal<Option<Banner>>,
) {
    let Some(search) = results.read().clone() else {
        banner.set(Some(Banner::SyncFailed(
            i18n::PARTS_SAVE_NOTHING.to_string(),
        )));
        return;
    };
    let Some(user_id) = profile.read().as_ref().and_then(|p| p.id.parse().ok()) else {
        banner.set(Some(Banner::SyncFailed(
            errors::session_gone_text().to_string(),
        )));
        return;
    };
    let Some(vehicle) = vehicles.read().first().cloned() else {
        banner.set(Some(Banner::SyncFailed(
            i18n::PARTS_SAVE_NO_VEHICLE.to_string(),
        )));
        return;
    };
    // Snapshot the results exactly as the user sees them (client-side sort),
    // capped at 10 — enough to compare later without bloating the store.
    let sorted = dasauto_core::parts::sort_results(search.results.clone(), sort());
    let snapshot = serde_json::json!({
        "q": search.q,
        "sort": format!("{:?}", sort()).to_lowercase(),
        "results": sorted.iter().take(10).collect::<Vec<_>>(),
    });
    let row = SavedPartsSearch {
        id: Uuid::new_v4(),
        vehicle_id: vehicle.id,
        user_id,
        query: search.q,
        snapshot,
        created_at: dasauto_core::Utc::now(),
    };
    let svc = app.saved_parts_searches.clone();
    spawn(async move {
        let row_json = serde_json::to_value(&row).expect("saved parts search serialization");
        match SavedPartsSearchService::save(svc.as_ref(), row).await {
            Ok(_) => {
                let _ = app
                    .sync_queue
                    .enqueue(SyncOp::upsert(SyncEntity::SavedPartsSearch, row_json));
                load_saved_parts_searches(app, saved_searches, banner);
                banner.set(Some(Banner::Info(i18n::PARTS_SAVE_DONE.to_string())));
            }
            Err(e) => {
                banner.set(Some(Banner::SyncFailed(errors::repo_error_text(&e))));
            }
        }
    });
}

/// Loads the saved comparisons (newest first) into `saved_searches`.
pub fn load_saved_parts_searches(
    app: AppBackend,
    mut saved_searches: Signal<Vec<SavedPartsSearch>>,
    mut banner: Signal<Option<Banner>>,
) {
    let svc = app.saved_parts_searches.clone();
    spawn(async move {
        match SavedPartsSearchService::list(svc.as_ref()).await {
            Ok(rows) => saved_searches.set(rows),
            Err(e) => {
                banner.set(Some(Banner::SyncFailed(errors::repo_error_text(&e))));
            }
        }
    });
}
