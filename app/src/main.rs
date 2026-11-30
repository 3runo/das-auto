//! Das Auto — root app (T1-2).
//!
//! Boot: PKCE callback (Google) → restored session → NoAuth. Home: cache
//! paint + background sync. All services come from `AppBackend`
//! (rules.md §4); the Google flow uses `window.location` on the web target.

mod appstate;
mod auth;
mod home;
mod i18n;
mod wizard;

use appstate::*;
use appstate::{use_wizard, AppBackend, PKCE_STORAGE_KEY};
use auth::*;
use dasauto_core::api::{AuthService, VehicleService};
use dasauto_core::entities::{Expense, FuelType, Vehicle};
use dasauto_core::session::Profile;
#[cfg(target_arch = "wasm32")]
use dasauto_core::store::LocalStore;
use dasauto_core::Uuid;
use dioxus::prelude::*;
use home::HomeScreen;
#[cfg(target_arch = "wasm32")]
use std::sync::Arc;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::closure::Closure;
use wizard::wizard_screen;

#[cfg(target_arch = "wasm32")]
use web_sys;

#[allow(dead_code)]
const FAVICON: Asset = asset!("/assets/favicon.ico");
/// The single canonical stylesheet (U1). On the web target (and the
/// wasm-in-webview mobile targets) it is read at launch and injected into a
/// `<style>` element — this is what makes the UI styled on every target.
const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

/// Parses the amount input per plan §4.1: up to 6 significant digits and up
/// to 2 decimals; ',' and '.' both accepted as the decimal separator; an
/// optional leading `R$` is ignored. Returns cents on success, or the
/// pt-BR validation message on failure.
fn parse_money(raw: &str) -> Result<i64, String> {
    let err = i18n::EXP_ERR_AMOUNT.to_string();
    let mut text = raw.trim().to_string();
    for prefix in ["R$", "$"] {
        if let Some(stripped) = text.strip_prefix(prefix) {
            text = stripped.trim().to_string();
            break;
        }
    }
    let (int, frac) = match text.find(|c: char| c == ',' || c == '.') {
        Some(pos) => (&text[..pos], &text[pos + 1..]),
        None => (text.as_str(), ""),
    };
    let int = int.replace(' ', "");
    if int.is_empty() || !int.chars().all(|c| c.is_ascii_digit()) {
        return Err(err);
    }
    if frac.chars().any(|c| !c.is_ascii_digit() && c != ' ') {
        return Err(err);
    }
    let frac_digits: String = frac.chars().filter(|c| c.is_ascii_digit()).collect();
    if frac_digits.len() > 2 {
        return Err(err);
    }
    let padded = format!(
        "{}{:>2}",
        frac_digits,
        "00".chars()
            .take(2 - frac_digits.len().min(2))
            .collect::<String>()
    )
    .trim_end()
    .to_string();
    let value = format!("{int}{padded}");
    if value.len() > 6 {
        return Err(err);
    }
    value.parse::<i64>().map_err(|_| err)
}

/// Saves a new expense (T2-1): client-generated id (D3), then the list
/// refreshes from Supabase so the new row shows up everywhere.
fn save_expense(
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
    form.error.set(None);

    if title.is_empty() {
        form.error.set(Some(i18n::EXP_ERR_TITLE.to_string()));
        return;
    }
    let cents = match parse_money(&amount) {
        Ok(c) if c > 0 => c,
        _ => {
            form.error.set(Some(i18n::EXP_ERR_AMOUNT.to_string()));
            return;
        }
    };
    let occurred_on = match dasauto_core::NaiveDate::parse_from_str(&date, "%Y-%m-%d") {
        Ok(d) => d,
        Err(_) => {
            form.error.set(Some(i18n::EXP_ERR_DATE.to_string()));
            return;
        }
    };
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
    let user_id: Uuid = match profile.read().as_ref() {
        Some(p) => p.id.parse().unwrap_or_else(|_| Uuid::new_v4()),
        None => {
            form.error
                .set(Some("Sessão encerrada — entre novamente".to_string()));
            return;
        }
    };
    let vehicle_id = match vehicles.read().first() {
        Some(v) => v.id,
        None => {
            form.error
                .set(Some("Cadastre um veículo primeiro".to_string()));
            return;
        }
    };

    form.busy.set(true);
    let svc = app.expenses.clone();
    let id = Uuid::new_v4();
    spawn(async move {
        let now = dasauto_core::Utc::now();
        let expense = Expense {
            id,
            vehicle_id,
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
            notes: None,
            deleted_at: None,
            created_at: now,
            updated_at: now,
        };
        match dasauto_core::api::ExpenseService::create(svc.as_ref(), expense).await {
            Ok(_) => {
                form.reset();
                load_expenses(app, expenses, banner);
            }
            Err(e) => {
                form.busy.set(false);
                form.error.set(Some(repo_error_text(&e)));
            }
        }
    });
}

/// Deletes an expense and refreshes the list (confirm bar/toast land in T2-3;
/// this exploratory build deletes straight away).
fn delete_expense(
    app: AppBackend,
    expenses: Signal<Vec<Expense>>,
    banner: Signal<Option<Banner>>,
    id: Uuid,
) {
    let svc = app.expenses.clone();
    spawn(async move {
        if dasauto_core::api::ExpenseService::remove(svc.as_ref(), id)
            .await
            .is_ok()
        {
            load_expenses(app, expenses, banner);
        }
    });
}

/// Fetches every expense for the signed-in user (RLS scopes it server-side);
/// non-deleted rows replace the list signal. Errors surface via the banner
/// instead of failing silently (D3).
fn load_expenses(
    app: AppBackend,
    mut expenses: Signal<Vec<Expense>>,
    mut banner: Signal<Option<Banner>>,
) {
    let svc = app.expenses.clone();
    spawn(async move {
        match dasauto_core::api::ExpenseService::list(svc.as_ref()).await {
            Ok(rows) => {
                expenses.set(
                    rows.into_iter()
                        .filter(|e| e.deleted_at.is_none())
                        .collect(),
                );
            }
            Err(e) => {
                banner.set(Some(Banner::SyncFailed(repo_error_text(&e))));
            }
        }
    });
}

/// (web) Pull `?code=…` off the URL + the stored PKCE verifier, clearing
/// both so a refresh can't re-exchange the code.
#[cfg(target_arch = "wasm32")]
fn take_pkce_callback(store: &Arc<dyn LocalStore>) -> Option<(String, String)> {
    let window = web_sys::window()?;
    // web-sys `Location::search()` is `Result<String, JsValue>`; unwrap the Ok
    // string, then strip the `?code=` prefix.
    let search = window.location().search().ok()?;
    let code = search.strip_prefix("?code=")?;
    if code.is_empty() {
        return None;
    }
    let verifier = store.get_raw(PKCE_STORAGE_KEY).ok()??;
    let _ = store.remove_raw(PKCE_STORAGE_KEY);
    // The `?code=…` query stays in the URL, but re-exchange is impossible: the
    // verifier was cleared above, so a refresh returns None here. (web-sys
    // `History` has no hash-only rewrite; the URL cleanup is cosmetic.)
    Some((code.to_string(), verifier))
}

#[cfg(target_arch = "wasm32")]
fn current_origin() -> String {
    web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn current_origin() -> String {
    String::new()
}

/// Injects the canonical stylesheet into the running document (U1).
///
/// Primary path: read the embedded bytes and inline a `<style>` element. This
/// works on the mobile targets (wasm-in-webview; the dx 0.7.x bundler ships an
/// empty `assets/` dir, so a `<link>` would never resolve) and on the web dev
/// server. If the read fails (built web bundle: the asset is served under a
/// hashed filename, so the source path 404s) and we are on the web target,
/// fall back to a `<link rel=stylesheet>` whose `href` the asset resolver
/// rewrites to the bundled (hashed) asset.
///
/// Sets `style_ok` to `Some(true)` on success, `Some(false)` (plus a visible
/// warning banner) if neither path works — never fail silently.
#[cfg(target_arch = "wasm32")]
async fn inject_style(mut style_ok: Signal<Option<bool>>) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        style_ok.set(Some(false));
        return;
    };

    // 1) Inline <style> from the embedded bytes (canonical mobile port).
    let inlined = match dioxus::asset_resolver::read_asset_bytes(&MAIN_CSS).await {
        Ok(bytes) => {
            let css = String::from_utf8_lossy(&bytes).to_string();
            if doc.get_element_by_id("dasauto-styles").is_none() {
                if let (Ok(el), Some(head)) = (doc.create_element("style"), doc.head()) {
                    el.set_id("dasauto-styles");
                    el.set_text_content(Some(&css));
                    let _ = head.append_child(&el);
                }
            }
            true
        }
        Err(_) => false,
    };

    if inlined {
        style_ok.set(Some(true));
        return;
    }

    // 2) Web-only fallback: a <link> to the bundled (hashed) asset. The
    //    `asset!` const's `href` is resolved by the CLI to the hashed path in
    //    the built bundle. We verify the link actually loads via its
    //    `onload`/`onerror` handlers (deterministic — no timer, no flake).
    #[cfg(feature = "web")]
    {
        if doc.get_element_by_id("dasauto-css-link").is_none() {
            let href = MAIN_CSS.to_string();
            if let (Ok(link), Some(head)) = (doc.create_element("link"), doc.head()) {
                link.set_id("dasauto-css-link");
                let _ = link.set_attribute("rel", "stylesheet");
                let _ = link.set_attribute("href", &href);
                let _ = head.append_child(&link);
                // `set_onload`/`set_onerror` live on `HtmlLinkElement`; the
                // generic `Element` must be downcast first.
                let link = link.unchecked_into::<web_sys::HtmlLinkElement>();
                // Verify the link actually resolves: in the built web bundle the
                // hashed asset is served, but a 404 would leave the app unstyled
                // with no visible signal. `Closure::once_into_js` (wasm-bindgen
                // 0.2.130) wraps a `FnOnce` in a JS `Function` that
                // self-deallocates on fire, so no `Rc`/`forget` bookkeeping is
                // needed. On failure we surface a banner; on success we do
                // nothing (the `<style>`/`<link>` is already in place).
                let doc2 = doc.clone();
                let err = Closure::once_into_js(move |_ev: web_sys::Event| {
                    show_style_failure_banner(&doc2);
                });
                link.set_onerror(Some(&err.unchecked_into::<js_sys::Function>()));
                return;
            }
        }
    }

    // Neither path worked: surface a visible warning (never fail silently).
    style_ok.set(Some(false));
    #[cfg(feature = "web")]
    show_style_failure_banner(&doc);
}

/// A visible "styles failed to load" banner (U1) — the last-resort signal that
/// the webview is unstyled.
#[cfg(target_arch = "wasm32")]
fn show_style_failure_banner(doc: &web_sys::Document) {
    if let (Ok(div), Some(body)) = (doc.create_element("div"), doc.body()) {
        div.set_id("dasauto-style-failure");
        div.set_text_content(Some("Estilos indisponíveis — recarregue a página."));
        // Inline fallback styles so the banner is visible even unstyled.
        let _ = div.set_attribute(
            "style",
            "position:fixed;top:8px;left:8px;right:8px;z-index:9999;background:#dc2626;color:#fff;padding:10px 12px;border-radius:8px;font:14px sans-serif;",
        );
        let _ = body.append_child(&div);
    }
}

#[component]
fn App() -> Element {
    let backend = use_memo(AppBackend::make);

    // T1-3 boot. NOTE: these MUST be `use_signal` (hooks), not bare
    // `Signal::new` — a signal constructed in the render body is recreated
    // on every re-render, so `stage` would reset to its initial value and
    // the app would freeze on the login screen / "Inicializando…" splash.
    // The first paint never waits on an async task: only a *persisted*
    // session needs the restore path (splash → home); a fresh store goes
    // straight to the login screen.
    let mut stage = use_signal(|| {
        if backend().has_saved_session {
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
    let mut auth_mode = use_signal(|| AuthMode::SignIn);
    let auth_email = use_signal(String::new);
    let auth_password = use_signal(String::new);
    let auth_busy = use_signal(|| false);
    let auth_error = use_signal(|| None::<String>);
    let auth_info = use_signal(|| None::<String>);
    let wiz = use_wizard();
    let remove_confirm = use_signal(|| None::<Uuid>);
    // ---- expenses (T2-1)
    let expenses = use_signal(Vec::new);
    let expense_form = use_expense_form();
    let mut booted = use_signal(|| false);

    // ---- stylesheet injection (U1) --------------------------------------
    // The single source of styling across every target. The `asset!` const
    // embeds the stylesheet bytes AND gives the CLI the path to bundle, so ONE
    // const serves both the runtime read and the bundle copy.
    //
    // Two delivery paths, chosen in `inject_style`:
    //   1. `read_asset_bytes(&MAIN_CSS)` -> inline `<style id="dasauto-styles">`.
    //      This is the canonical mobile port: the dx 0.7.x mobile bundler ships
    //      an EMPTY `assets/` dir, so a static `<link>` never reaches the
    //      WKWebView/WebView — the bytes read here are `include_bytes!`-embedded
    //      and independent of the bundler. It also works on the web *dev* server
    //      (the file is served from the manifest dir).
    //   2. On the web target only, if the read fails (built bundle: manganis
    //      serves the asset under a *hashed* filename, so the source path
    //      404s), fall back to a `<link rel=stylesheet href=MAIN_CSS>` whose
    //      URL the asset resolver rewrites to the hashed asset at runtime.
    // We never fail silently: if BOTH paths fail, a visible banner is injected
    // — a silent "unstyled webview" is exactly the failure mode the reverted
    // CSS-integration commits (2026-11-29) suffered.
    #[cfg(target_arch = "wasm32")]
    {
        let style_ok = use_signal(|| None::<bool>);
        use_effect(move || {
            if let Some(true) = style_ok() {
                return;
            }
            spawn(async move {
                inject_style(style_ok).await;
            });
        });
    }

    // ---- boot -------------------------------------------------------------
    let backend_boot = backend;
    let mut stage_b = stage;
    let mut banner_b = banner;
    use_effect(move || {
        if booted() || stage_b() != Stage::Booting {
            return;
        }
        booted.set(true);
        let backend = backend_boot;
        let profile = profile;
        let vehicles = vehicles;
        let syncing = syncing;
        let active_tab = active_tab;
        // The restore path is the only async work on boot: the 0.8-alpha
        // runtime drops a spawned task before its first await, which froze
        // the app on the splash for every persisted session. So the restore is
        // offline-first and synchronous (no network I/O) and runs on the first
        // paint; only the genuine network exchange (PKCE callback) is spawned.
        // 1) Google PKCE callback (web redirect lands here).
        #[cfg(target_arch = "wasm32")]
        if let Some((code, verifier)) = take_pkce_callback(&backend().store) {
            spawn(async move {
                match backend().auth.exchange_pkce(&code, &verifier).await {
                    Ok(s) => {
                        enter_home(
                            &backend(),
                            s,
                            stage_b,
                            active_tab,
                            profile,
                            vehicles,
                            syncing,
                            banner_b,
                        );
                    }
                    Err(e) => {
                        banner_b.set(Some(Banner::SyncFailed(auth_error_text(&e))));
                        stage_b.set(Stage::NoAuth);
                    }
                }
            });
        }
        // 2) Persisted session: synchronous, offline-first restore (no network
        //    I/O). A fresh token never needs a refresh here; `None` means go
        //    straight to the login screen. This completes on first paint.
        match backend().auth.restore_session_sync() {
            Some(s) => {
                enter_home(
                    &backend(),
                    s,
                    stage_b,
                    active_tab,
                    profile,
                    vehicles,
                    syncing,
                    banner_b,
                );
            }
            // No persisted session.
            None => {
                stage.set(Stage::NoAuth);
            }
        }
    });

    // ---- expenses: refresh whenever the tab is shown ------------------------
    {
        let backend = backend;
        let stage = stage;
        let active_tab = active_tab;
        let expenses = expenses;
        let banner = banner;
        use_effect(move || {
            if stage() == Stage::Home && active_tab() == Tab::Expenses {
                load_expenses(backend(), expenses, banner);
            }
        });
    }

    // ---- auth -------------------------------------------------------------
    let do_auth = {
        let email = auth_email;
        let password = auth_password;
        let mut busy = auth_busy;
        let mut error = auth_error;
        let stage = stage;
        let banner = banner;
        let active_tab = active_tab;
        EventHandler::new(move |_: ()| {
            let email = email.read().trim().to_string();
            let password = password.read().to_string();
            spawn(async move {
                match backend().auth.sign_in_email(&email, &password).await {
                    Ok(s) => {
                        enter_home(
                            &backend(),
                            s,
                            stage,
                            active_tab,
                            profile,
                            vehicles,
                            syncing,
                            banner,
                        );
                    }
                    Err(e) => {
                        error.set(Some(auth_error_text(&e)));
                    }
                }
                busy.set(false);
            });
        })
    };

    let do_google = {
        let mut busy = auth_busy;
        EventHandler::new(move |_: ()| {
            let (verifier, challenge) = dasauto_net::oauth::pkce_pair();
            let origin = current_origin();
            let redirect_to = if origin.is_empty() {
                "http://localhost:5173"
            } else {
                &origin
            };
            let url =
                dasauto_net::oauth::authorize_url(&backend().base_url, &challenge, redirect_to);
            let _ = backend().store.set_raw(PKCE_STORAGE_KEY, &verifier);
            #[cfg(target_arch = "wasm32")]
            if let Some(window) = web_sys::window() {
                let _ = window.location().set_href(&url);
            }
            busy.set(true);
            drop(url);
        })
    };

    let do_switch = EventHandler::new(move |m: AuthMode| {
        let mut error = auth_error;
        let mut info = auth_info;
        let mut busy = auth_busy;
        auth_mode.set(m);
        error.set(None);
        info.set(None);
        busy.set(false);
    });

    // ---- wizard -----------------------------------------------------------
    let on_next = {
        EventHandler::new(move |_: ()| {
            let mut w = wiz;
            let make = w.make.read().trim().to_string();
            let model = w.model.read().trim().to_string();
            let year_s = w.year.read().trim().to_string();
            let _fuel_type = *w.fuel.read();
            let plate_raw = w.plate.read().trim().to_string();
            let uf = w.uf.read().clone();
            let _renavam_s = w.renavam.read().trim().to_string();

            if make.is_empty()
                || model.is_empty()
                || year_s.is_empty()
                || plate_raw.is_empty()
                || uf.is_empty()
            {
                w.error.set(Some(i18n::ERR_FILL_FIELDS.to_string()));
                return;
            }
            match year_s.parse::<i32>() {
                Ok(y) if (1900..=2100).contains(&y) => {
                    w.error.set(None);
                    w.step.set(2);
                }
                _ => w.error.set(Some(i18n::ERR_YEAR.to_string())),
            }
        })
    };

    let on_back = EventHandler::new(move |_: ()| {
        let mut w = wiz;
        w.step.set(1);
        w.error.set(None);
    });

    let on_cancel = EventHandler::new(move |_: ()| {
        let mut w = wiz;
        w.reset();
        stage.set(Stage::Home);
    });

    let on_save_vehicle = {
        let mut wiz = wiz;
        let mut stage = stage;
        let mut vehicles = vehicles;
        let mut werr = wiz.error;
        let mut wbusy = wiz.busy;
        EventHandler::new(move |_: ()| {
            let w = wiz;
            let uid = match profile.read().as_ref() {
                Some(p) => p.id.clone(),
                None => return,
            };
            let uid: Uuid = uid.parse().unwrap_or_else(|_| Uuid::new_v4());
            let make = w.make.read().trim().to_string();
            let model = w.model.read().trim().to_string();
            let version = w.version.read().trim().to_string();
            let year_s = w.year.read().trim().to_string();
            let fuel_type = w.fuel.read().as_str().to_string();
            let plate_raw = w.plate.read().trim().to_string();
            let uf = w.uf.read().clone();
            let renavam_s = w.renavam.read().trim().to_string();

            if make.is_empty()
                || model.is_empty()
                || year_s.is_empty()
                || plate_raw.is_empty()
                || uf.is_empty()
            {
                werr.set(Some(i18n::ERR_FILL_FIELDS.to_string()));
                return;
            }
            let year: i32 = match year_s.parse() {
                Ok(y) if (1900..=2100).contains(&y) => y,
                _ => {
                    werr.set(Some(i18n::ERR_YEAR.to_string()));
                    return;
                }
            };
            let plate = dasauto_core::plate::normalize_plate(&plate_raw);
            if let Err(e) = dasauto_core::plate::validate_plate(&plate) {
                werr.set(Some(e.to_string()));
                return;
            }
            let fuel_type = FuelType::from_label(&fuel_type);
            let renavam = match renavam_s.as_str() {
                "" => None,
                digits => {
                    if digits.len() != 11 || !digits.bytes().all(|b| b.is_ascii_digit()) {
                        werr.set(Some(i18n::ERR_RENAVAM.to_string()));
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
                fuel_type,
                plate,
                state_uo: uf,
                renavam,
                created_at: now,
                updated_at: now,
            };
            werr.set(None);
            wbusy.set(true);
            let backend = backend;
            let cache = backend().cache.clone();
            spawn(async move {
                match backend().vehicles.create(vehicle.clone()).await {
                    Ok(v) => {
                        let mut all = vehicles.read().clone();
                        all.push(v);
                        vehicles.set(all.clone());
                        let _ = cache.save(&uid.to_string(), &all);
                        wiz.reset();
                        stage.set(Stage::Home);
                    }
                    Err(e) => {
                        werr.set(Some(repo_error_text(&e)));
                    }
                }
                wbusy.set(false);
            });
        })
    };

    let on_add_vehicle = EventHandler::new(move |_: ()| {
        let mut wiz = wiz;
        let mut stage = stage;
        wiz.reset();
        stage.set(Stage::AddVehicle);
    });

    let on_add = on_add_vehicle;

    // ---- home -------------------------------------------------------------
    let on_remove_vehicle = {
        let mut remove_confirm = remove_confirm;
        EventHandler::new(move |u: Uuid| {
            remove_confirm.set(Some(u));
        })
    };

    let on_sign_out = {
        let banner = banner;
        let stage = stage;
        EventHandler::new(move |_: ()| {
            let backend = backend;
            let mut profile = profile;
            let mut vehicles = vehicles;
            let mut banner = banner;
            let mut email = auth_email;
            let mut password = auth_password;
            let mut stage = stage;
            spawn(async move {
                if let Some(uid) = profile.read().as_ref().map(|p| p.id.clone()) {
                    backend().cache.clear(&uid.to_string());
                    let _ = backend().auth.sign_out().await;
                }
                vehicles.set(Vec::new());
                profile.set(None);
                banner.set(None);
                email.set(String::new());
                password.set(String::new());
                stage.set(Stage::NoAuth);
            });
        })
    };

    let on_remove_confirm = {
        let mut remove_confirm = remove_confirm;
        let mut vehicles = vehicles;
        EventHandler::new(move |_| {
            let Some(u) = *remove_confirm.read() else {
                return;
            };
            remove_confirm.set(None);
            let new_list: Vec<Vehicle> = vehicles
                .read()
                .iter()
                .filter(|v| v.id != u)
                .cloned()
                .collect();
            vehicles.set(new_list);
            let backend = backend;
            spawn(async move {
                let _ = backend().vehicles.remove(u).await;
            });
        })
    };

    let on_remove = on_remove_vehicle;
    let on_logout = on_sign_out;

    let on_tab = EventHandler::new(move |t: Tab| {
        active_tab.set(t);
    });

    let do_expense_save = EventHandler::new(move |_: ()| {
        save_expense(backend(), expense_form, profile, vehicles, expenses, banner);
    });

    let do_expense_delete = EventHandler::new(move |id: Uuid| {
        delete_expense(backend(), expenses, banner, id);
    });

    rsx! {
        div { class: "card",
            h2 { "Das Auto" }
            p { class: "sub", "Registro e diagnóstico veicular" }
            if stage() == Stage::Booting {
                p { class: "boot", "Inicializando…" }
            }
            if stage() == Stage::NoAuth {
                p { class: "sub", "Sessão encerrada — identifique-se para ver os veículos" }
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
            } else if stage() == Stage::AddVehicle {
                { wizard_screen(&wiz, on_next, on_back, on_cancel, on_save_vehicle) }
            } else if stage() == Stage::Home {
                HomeScreen {
                    vehicles: vehicles,
                    profile: profile,
                    remove_confirm: remove_confirm,
                    syncing: syncing,
                    banner: banner,
                    active_tab: active_tab,
                    on_tab: on_tab,
                    on_add: on_add,
                    on_remove: on_remove,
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
