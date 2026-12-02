//! Root `App` component (T1-3/T2-1).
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

#[allow(dead_code)] // the favicon is bundled for the web tab icon; the const is the manganis anchor
const FAVICON: Asset = asset!("/assets/favicon.ico");

/// The single canonical stylesheet (U1/D19). Read at launch and injected into
/// a `<style>` element — this is what styles the UI on every target (see
/// `actions::inject_style`). The `asset!` const embeds the bytes AND gives the
/// CLI the path to bundle, so one const serves both.
#[cfg_attr(not(feature = "web"), allow(unused))]
const MAIN_CSS: Asset = asset!("/assets/main.css");

use dioxus::prelude::*;

use crate::actions;
use crate::i18n;
use crate::screen::auth::AuthScreen;
use crate::screen::home::HomeScreen;
use crate::screen::wizard::wizard_screen;
use crate::state::{
    use_expense_form, use_wizard, AppBackend, AuthMode, Banner, Profile, Stage, Tab,
};
use dasauto_core::api::AuthService;
use dasauto_core::Uuid;

#[component]
pub fn App() -> Element {
    let backend = use_memo(AppBackend::make);

    // ---- app-level signals (T1-3 boot) -------------------------------------
    // These MUST be `use_signal` (hooks), not bare `Signal::new`: a signal
    // constructed in the render body is recreated on every re-render, so
    // `stage` would reset to its initial value and the app would freeze on the
    // login screen / splash.
    let stage = use_signal(|| {
        if backend().has_saved_session {
            Stage::Booting
        } else {
            Stage::NoAuth
        }
    });
    let active_tab = use_signal(|| Tab::Home);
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
    let wiz = use_wizard();
    let remove_confirm = use_signal(|| None::<Uuid>);
    let expenses = use_signal(Vec::new);
    let expense_form = use_expense_form();
    let mut booted = use_signal(|| false);

    // ---- stylesheet injection (U1) -----------------------------------------
    // Never fail silently: if both delivery paths fail, `inject_style` shows a
    // visible banner. Gated on `web` because the web is the only target with a
    // `window`; on mobile (wasm-in-webview, D9) the same code path runs in the
    // webview's own window.
    #[cfg(feature = "web")]
    {
        let style_ok = use_signal(|| None::<bool>);
        let main_css = &MAIN_CSS;
        use_effect(move || {
            if let Some(true) = style_ok() {
                return;
            }
            let css = *main_css;
            spawn(async move {
                actions::inject_style(style_ok, &css).await;
            });
        });
    }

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

    // ---- expenses: refresh whenever the tab is shown (T2-1) ---------------
    {
        let backend = backend;
        let stage = stage;
        let active_tab = active_tab;
        let expenses = expenses;
        let banner = banner;
        use_effect(move || {
            if stage() == Stage::Home && active_tab() == Tab::Expenses {
                actions::load_expenses(backend(), expenses, banner);
            }
        });
    }

    // ---- auth --------------------------------------------------------------
    let do_auth = EventHandler::new({
        let backend = backend;
        let email = auth_email;
        let password = auth_password;
        let busy = auth_busy;
        let error = auth_error;
        let mode = auth_mode;
        let stage = stage;
        let active_tab = active_tab;
        let profile = profile;
        let vehicles = vehicles;
        let syncing = syncing;
        let banner = banner;
        move |_| {
            actions::submit_auth(
                backend(),
                mode(),
                email,
                password,
                busy,
                error,
                stage,
                active_tab,
                profile,
                vehicles,
                syncing,
                banner,
            );
        }
    });

    let do_google = EventHandler::new({
        let backend = backend;
        let busy = auth_busy;
        move |_| actions::start_google_auth(backend(), busy)
    });

    let do_switch = EventHandler::new({
        let mode = auth_mode;
        let error = auth_error;
        let info = auth_info;
        let busy = auth_busy;
        move |m: AuthMode| {
            actions::switch_auth_mode_forced(mode, error, info, busy, m);
        }
    });

    // ---- wizard -------------------------------------------------------------
    let on_next = EventHandler::new({
        let w = wiz;
        move |_| actions::wizard_next(w)
    });

    let on_back = EventHandler::new({
        let w = wiz;
        move |_| actions::wizard_back(w)
    });

    let on_cancel = EventHandler::new({
        let w = wiz;
        let stage = stage;
        move |_| actions::wizard_cancel(w, stage)
    });

    let on_save_vehicle = EventHandler::new({
        let w = wiz;
        let profile = profile;
        let backend = backend;
        let stage = stage;
        let vehicles = vehicles;
        move |_| actions::wizard_save_vehicle(w, profile, backend(), stage, vehicles)
    });

    let on_add_vehicle = EventHandler::new({
        let mut w = wiz;
        let mut stage = stage;
        move |_| {
            w.reset();
            stage.set(Stage::AddVehicle);
        }
    });

    // ---- home ---------------------------------------------------------------
    let on_remove_vehicle = EventHandler::new({
        let mut remove_confirm = remove_confirm;
        move |u: Uuid| remove_confirm.set(Some(u))
    });

    let on_remove_confirm = EventHandler::new({
        let backend = backend;
        let mut remove_confirm = remove_confirm;
        let vehicles = vehicles;
        move |_| {
            let Some(u) = *remove_confirm.read() else {
                return;
            };
            remove_confirm.set(None);
            actions::vehicle_remove(backend(), vehicles, u);
        }
    });

    let on_logout = EventHandler::new({
        let backend = backend;
        let profile = profile;
        let vehicles = vehicles;
        let banner = banner;
        let email = auth_email;
        let password = auth_password;
        let stage = stage;
        move |_| {
            actions::sign_out(backend(), profile, vehicles, banner, email, password, stage);
        }
    });

    let on_tab = EventHandler::new({
        let mut active_tab = active_tab;
        move |t: Tab| active_tab.set(t)
    });

    let do_expense_save = EventHandler::new({
        let backend = backend;
        let form = expense_form;
        let profile = profile;
        let vehicles = vehicles;
        let expenses = expenses;
        let banner = banner;
        move |_| {
            actions::save_expense(backend(), form, profile, vehicles, expenses, banner);
        }
    });

    let do_expense_delete = EventHandler::new({
        let backend = backend;
        let expenses = expenses;
        let banner = banner;
        move |id: Uuid| actions::delete_expense(backend(), expenses, banner, id)
    });

    // ---- render -------------------------------------------------------------
    rsx! {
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
                    form: expense_form,
                    on_expense_save: do_expense_save,
                    on_expense_delete: do_expense_delete,
                }
            }
        }
    }
}
