//! Root `App` component (T1-3/T2-1/T2-2).
//!
//! This is the glue between the three layers of the app crate:
//! - `state`  — the signals + `AppBackend` it owns,
//! - `actions`— the business logic the event handlers call,
//! - `screen/`— the child components it renders (`AuthScreen`, `HomeScreen`,
//!   `wizard_screen`).
//!
//! Boot sequence (see the `use_effect` bodies): PKCE callback (Google) →
//! restored session → `NoAuth`/`Home`. All services come from `AppBackend`
//! (rules.md §4). The first paint never waits on an async task — only a
//! *persisted* session needs the restore path (splash → home); a fresh store
//! goes straight to the login screen.
//!
//! #[allow(dead_code)] // the favicon is bundled for the web tab icon; the const is the manganis anchor
#[allow(dead_code)]
const FAVICON: Asset = asset!("/assets/favicon.ico");

/// The single canonical stylesheet, embedded at compile time (U1/D19, fixed
/// 2026-12-08). The bytes are inlined into the binary, so the injection in
/// `document::Style` (rendered in the root rsx) never depends on the dx bundler
/// shipping the file (the dx 0.7.x mobile bundler ships an empty `assets/` dir
/// — and the native mobile target is NOT wasm, so a wasm-only gate would compile
/// the injection out on iOS). Do not re-add an `asset!` const for the CSS:
/// nothing reads it, and the bundler ignores it.
const MAIN_CSS_BYTES: &[u8] = include_bytes!("../../assets/main.css");

use dioxus::prelude::*;

use crate::actions;
use crate::i18n;
use crate::screen::auth::AuthScreen;
use crate::screen::home::HomeScreen;
use crate::screen::wizard::wizard_screen;
use crate::state::{
    use_alert_form, use_document_form, use_expense_form, use_wizard, AppBackend, AuthMode, Banner,
    Profile, Stage, Tab,
};
use dasauto_core::api::AuthService;
use dasauto_core::entities::{Deadline, Document, ExpenseCategory};
use dasauto_core::parts::PartsSearch;
use dasauto_core::Uuid;

#[component]
pub fn App() -> Element {
    let backend = use_memo(AppBackend::make);

    // ---- app-level signals (T1-3 boot) -------------------------------------
    // These MUST be `use_signal` (hooks), not bare `Signal::new`: a signal
    // constructed in the render body is recreated on every re-render, so
    // `stage` would reset to its initial value and the app would freeze on the
    // login screen / splash.
    let mut stage = use_signal(|| {
        if backend().saved_session_signal()() {
            Stage::Booting
        } else {
            Stage::NoAuth
        }
    });
    let mut active_tab = use_signal(|| Tab::Home);
    let vehicles = use_signal(Vec::new);
    let profile = use_signal(|| None::<Profile>);
    let syncing = use_signal(|| false);
    let banner = use_signal(|| None::<Banner>);
    let auth_mode = use_signal(|| AuthMode::SignIn);
    let auth_email = use_signal(String::new);
    let auth_password = use_signal(String::new);
    let auth_busy = use_signal(|| false);
    let auth_error = use_signal(|| None::<String>);
    let auth_info = use_signal(|| None::<String>);
    let mut wiz = use_wizard();
    let mut remove_confirm = use_signal(|| None::<Uuid>);
    let expenses = use_signal(Vec::new);
    let mut expense_filter = use_signal(|| None::<ExpenseCategory>);
    let expense_form = use_expense_form();
    let documents = use_signal(Vec::<Document>::new);
    let doc_form = use_document_form();
    let deadlines = use_signal(Vec::<Deadline>::new);
    let mut alert_form = use_alert_form();
    let mut booted = use_signal(|| false);
    // Parts search state (T2-4)
    let parts_query = use_signal(String::new);
    let parts_augmented = use_signal(|| true);
    let mut parts_sort = use_signal(|| dasauto_core::parts::ListingSort::Relevance);
    let parts_results = use_signal(|| None::<PartsSearch>);
    let parts_loading = use_signal(|| false);
    let parts_error = use_signal(|| None::<String>);
    let saved_searches = use_signal(Vec::new);

    // ---- stylesheet injection (U1) -----------------------------------------
    // The canonical mechanism: a `document::Style` component rendered in the
    // root rsx. It works identically on every target — web (wasm) AND the
    // native mobile builds (dioxus-desktop/wry, which is what `dx build --ios`
    // produces: NOT wasm). The bytes are embedded at compile time via
    // `include_bytes!` (see `MAIN_CSS_BYTES`) so the webview never depends on
    // the dx bundler shipping the file (the dx 0.7.x mobile bundler ships an
    // empty `assets/` dir). Rendered via `use_memo` so the string is built once.
    let main_css = use_memo(|| String::from_utf8_lossy(MAIN_CSS_BYTES).to_string());

    // ---- boot --------------------------------------------------------------
    // The restore path is the only async work on boot, and it is intentionally
    // *synchronous* (offline-first, no network): the 0.8-alpha runtime drops a
    // spawned task before its first `await`, which froze the app on the splash
    // for every persisted session. Only the genuine network exchange (PKCE
    // callback) is spawned.
    let backend_boot = backend;
    let mut stage_b = stage; // `stage_b.set` inside the restore fallback below
    let banner_b = banner;
    let profile_b = profile;
    let vehicles_b = vehicles;
    let syncing_b = syncing;
    let active_tab_b = active_tab;
    use_effect(move || {
        if booted() || stage_b() != Stage::Booting {
            return;
        }
        booted.set(true);
        let backend = backend_boot;
        let _ = backend;

        // 1) Google PKCE callback (web redirect lands here). No-op when the
        //    URL carries no `?code=` (native targets: `take_pkce_callback`
        //    returns `None`).
        #[cfg(target_arch = "wasm32")]
        if let Some((code, verifier)) = actions::take_pkce_callback(&backend().store) {
            let mut banner_b = banner_b; // re-bound `mut`: used only in this wasm block
            spawn(async move {
                match backend().auth.exchange_pkce(&code, &verifier).await {
                    Ok(s) => actions::enter_home(
                        &backend(),
                        s,
                        stage_b,
                        active_tab_b,
                        profile_b,
                        vehicles_b,
                        syncing_b,
                        banner_b,
                    ),
                    Err(e) => {
                        banner_b.set(Some(Banner::SyncFailed(crate::errors::auth_error_text(&e))));
                        stage_b.set(Stage::NoAuth);
                    }
                }
            });
        }

        // 2) Persisted session: synchronous, offline-first restore. `None`
        //    means go straight to the login screen.
        if let Some(s) = backend().auth.restore_session_sync() {
            actions::enter_home(
                &backend(),
                s,
                stage_b,
                active_tab_b,
                profile_b,
                vehicles_b,
                syncing_b,
                banner_b,
            );
        } else {
            stage_b.set(Stage::NoAuth);
        }
    });

    // ---- expenses: refresh whenever the tab is shown (T2-1) --------------
    use_effect(move || {
        if stage() == Stage::Home && active_tab() == Tab::Expenses {
            actions::load_expenses(backend(), expenses, banner);
        }
    });

    // ---- documents: refresh whenever the tab is shown (T2-2) -------------
    use_effect(move || {
        if stage() == Stage::Home && active_tab() == Tab::Documents {
            actions::load_documents(backend(), documents, banner);
        }
    });

    // ---- alerts/deadlines: refresh whenever the tab is shown (T2-2) ------
    use_effect(move || {
        if stage() == Stage::Home && active_tab() == Tab::Alerts {
            actions::load_deadlines(backend(), deadlines, banner);
            // DETRAN deep-link prefill (D7): seed the form with the vehicle's
            // official Detran site. Only when the form is still fresh (untouched),
            // so a user who cleared the link by hand is never re-prefilled.
            let label_empty = alert_form.label.read().trim().is_empty();
            let due_empty = alert_form.due_on.read().trim().is_empty();
            let link_empty = alert_form.deep_link.read().trim().is_empty();
            if label_empty && due_empty && link_empty {
                if let Some(vehicle) = vehicles.read().first().cloned() {
                    if let Some(url) = dasauto_core::detran_links::base_url(&vehicle.state_uo) {
                        alert_form.deep_link.set(url.to_string());
                    }
                }
            }
        }
    });

    // ---- parts: search when the user submits (T2-4) ----------------------
    use_effect(move || {
        if stage() == Stage::Home && active_tab() == Tab::Parts {
            actions::load_saved_parts_searches(backend(), saved_searches, banner);
        }
    });

    let on_parts_search = Callback::new(move |q: String| {
        let q = q.trim().to_string();
        if q.is_empty() {
            return;
        }
        actions::load_parts(
            backend(),
            q,
            parts_results,
            parts_loading,
            parts_error,
            banner,
        );
    });

    let on_parts_sort = Callback::new(move |s: dasauto_core::parts::ListingSort| {
        parts_sort.set(s);
    });

    let on_parts_save = Callback::new(move |_| {
        actions::save_parts_search(
            backend(),
            parts_results,
            parts_sort,
            saved_searches,
            profile,
            vehicles,
            banner,
        );
    });

    // ---- auth --------------------------------------------------------------
    let do_auth = Callback::new(move |_| {
        actions::submit_auth(
            backend(),
            auth_mode(),
            auth_email,
            auth_password,
            auth_busy,
            auth_error,
            stage,
            active_tab,
            profile,
            vehicles,
            syncing,
            banner,
        );
    });

    let do_google = Callback::new(move |_| actions::start_google_auth(backend(), auth_busy));

    let do_switch = Callback::new(move |m: AuthMode| {
        actions::switch_auth_mode_forced(auth_mode, auth_error, auth_info, auth_busy, m);
    });

    // ---- wizard -------------------------------------------------------------
    let on_next = Callback::new(move |_| actions::wizard_next(wiz));

    let on_back = Callback::new(move |_| actions::wizard_back(wiz));

    let on_cancel = Callback::new(move |_| actions::wizard_cancel(wiz, stage));

    let on_save_vehicle = Callback::new(move |_| {
        actions::wizard_save_vehicle(wiz, profile, backend(), stage, vehicles)
    });

    let on_add_vehicle = Callback::new(move |_| {
        wiz.reset();
        stage.set(Stage::AddVehicle);
    });

    // ---- home ---------------------------------------------------------------
    let on_remove_vehicle = Callback::new(move |u: Uuid| {
        remove_confirm.set(Some(u));
    });

    let on_remove_confirm = Callback::new(move |_| {
        let Some(u) = *remove_confirm.read() else {
            return;
        };
        remove_confirm.set(None);
        actions::vehicle_remove(backend(), profile, vehicles, u);
    });

    let on_logout = Callback::new(move |_| {
        actions::sign_out(
            backend(),
            profile,
            vehicles,
            banner,
            auth_email,
            auth_password,
            stage,
        );
    });

    let on_tab = Callback::new(move |t: Tab| {
        active_tab.set(t);
    });

    let do_expense_save = Callback::new(move |_| {
        actions::save_expense(backend(), expense_form, profile, vehicles, expenses, banner);
    });

    let do_expense_delete = Callback::new(move |id: Uuid| {
        // If the deleted expense was being edited, exit edit mode.
        if (expense_form.editing_id)() == Some(id) {
            let mut f = expense_form;
            f.reset();
        }
        actions::delete_expense(backend(), expenses, banner, id);
    });

    let do_expense_filter = Callback::new(move |cat: Option<ExpenseCategory>| {
        expense_filter.set(cat);
    });

    let do_expense_edit = Callback::new(move |id: Uuid| {
        if let Some(e) = expenses.read().iter().find(|e| e.id == id).cloned() {
            let mut f = expense_form;
            f.fill_from(&e);
        }
    });

    let do_doc_save = Callback::new(move |_| {
        actions::save_document(backend(), doc_form, profile, vehicles, documents, banner);
    });

    let do_doc_delete = Callback::new(move |id: Uuid| {
        actions::delete_document(backend(), documents, banner, id);
    });

    let do_doc_upload = Callback::new(move |_| {
        actions::upload_document(backend(), doc_form, profile, vehicles, documents, banner);
    });

    let do_alert_save = Callback::new(move |_| {
        actions::save_deadline(backend(), alert_form, profile, vehicles, deadlines, banner);
    });

    let do_alert_toggle_paid = Callback::new(move |id: Uuid| {
        actions::toggle_deadline_paid(backend(), deadlines, banner, id);
    });

    let do_alert_delete = Callback::new(move |id: Uuid| {
        actions::delete_deadline(backend(), deadlines, banner, id);
    });

    // ---- render -------------------------------------------------------------
    rsx! {
        document::Style {
            {main_css}
        }

        div { class: "card",
            h2 { {i18n::APP_TITLE} }
            p { class: "sub", {i18n::SUBTITLE} }

            if stage() == Stage::Booting {
                p { class: "boot", {i18n::AUTH_LOADING} }
            }
            if stage() == Stage::NoAuth {
                AuthScreen {
                    mode: auth_mode,
                    email: auth_email,
                    password: auth_password,
                    busy: auth_busy,
                    error: auth_error,
                    info: auth_info,
                    on_submit: do_auth,
                    on_switch: do_switch,
                    on_google: do_google,
                }
            }
            if stage() == Stage::AddVehicle {
                { wizard_screen(&wiz, on_next, on_back, on_cancel, on_save_vehicle) }
            }
            if stage() == Stage::Home {
                HomeScreen {
                    vehicles: vehicles,
                    profile: profile,
                    syncing: syncing,
                    banner: banner,
                    active_tab: active_tab,
                    remove_confirm: remove_confirm,
                    on_tab: on_tab,
                    on_add: on_add_vehicle,
                    on_remove: on_remove_vehicle,
                    on_confirm_remove: on_remove_confirm,
                    on_logout: on_logout,
                    expenses: expenses,
                    expense_filter: expense_filter,
                    on_expense_filter: do_expense_filter,
                    form: expense_form,
                    on_expense_save: do_expense_save,
                    on_expense_edit: do_expense_edit,
                    on_expense_delete: do_expense_delete,
                    documents: documents,
                    doc_form: doc_form,
                    on_doc_save: do_doc_save,
                    on_doc_delete: do_doc_delete,
                    on_doc_upload: do_doc_upload,
                    deadlines: deadlines,
                    alert_form: alert_form,
                    on_alert_save: do_alert_save,
                    on_alert_toggle_paid: do_alert_toggle_paid,
                    on_alert_delete: do_alert_delete,
                    parts_query: parts_query,
                    parts_augmented: parts_augmented,
                    parts_sort: parts_sort,
                    parts_results: parts_results,
                    parts_loading: parts_loading,
                    parts_error: parts_error,
                    saved_searches: saved_searches,
                    on_parts_search: on_parts_search,
                    on_parts_sort: on_parts_sort,
                    on_parts_save: on_parts_save,
                    pending: Signal::new(0),
                }
            }
        }
    }
}
