//! Home dashboard + bottom tab bar (T1-2/T2-1/T2-2) — pure view layer.
//!
//! The Home tab lists the user's vehicles; the Expenses tab renders the form
//! card + month-grouped list (aggregation lives in `dasauto_core::expenses`
//! and the summary text in `actions::summary_text`); the Documents tab shows
//! the document vault; the Alerts tab shows deadlines; the Parts tab is a
//! phase-2 placeholder; the Profile tab shows user info.
//!
//! 0.8.0-alpha.3 notes:
//! - `Profile` lives in `dasauto_core::session` (not `entities`).
//! - A signal is read by *calling* it: `vehicles()` (a path) works; calling
//!   `.iter()` directly on the `Signal` picks a different (signal-ref) method,
//!   so read the Vec first: `vehicles().iter()`.
//! - rsx `move` closures must be `'static`; an `&EventHandler` parameter is a
//!   non-`'static` borrow, so clone the (Copy) handler to an owned local first.

use dasauto_core::alerts::evaluate;
use dasauto_core::entities::{Document, Expense, ExpenseCategory, Vehicle};
use dasauto_core::session::Profile;
use dasauto_core::Uuid;
use dioxus::prelude::*;

use crate::actions::{confirm_bar, summary_text};
use crate::i18n;
use crate::screen::alerts_screen;
use crate::screen::documents_screen;
use crate::screen::parts_screen;
use crate::state::{vehicle_name, AlertForm, Banner, DocumentForm, ExpenseForm, Tab};

#[component]
pub fn HomeScreen(
    vehicles: dioxus::prelude::Signal<Vec<Vehicle>>,
    profile: dioxus::prelude::Signal<Option<Profile>>,
    syncing: dioxus::prelude::Signal<bool>,
    banner: dioxus::prelude::Signal<Option<Banner>>,
    active_tab: dioxus::prelude::Signal<Tab>,
    remove_confirm: dioxus::prelude::Signal<Option<Uuid>>,
    on_tab: Callback<Tab>,
    on_add: Callback<()>,
    on_remove: Callback<Uuid>,
    on_confirm_remove: Callback<()>,
    on_logout: Callback<()>,
    expenses: dioxus::prelude::Signal<Vec<Expense>>,
    form: ExpenseForm,
    on_expense_save: Callback<()>,
    on_expense_delete: Callback<Uuid>,
    documents: dioxus::prelude::Signal<Vec<Document>>,
    doc_form: DocumentForm,
    on_doc_save: Callback<()>,
    on_doc_delete: Callback<Uuid>,
    on_doc_upload: Callback<()>,
    deadlines: dioxus::prelude::Signal<Vec<dasauto_core::entities::Deadline>>,
    alert_form: AlertForm,
    on_alert_save: Callback<()>,
    on_alert_toggle_paid: Callback<Uuid>,
    on_alert_delete: Callback<Uuid>,
    parts_query: dioxus::prelude::Signal<String>,
    parts_results: dioxus::prelude::Signal<Option<dasauto_core::parts::PartsSearch>>,
    parts_loading: dioxus::prelude::Signal<bool>,
    parts_error: dioxus::prelude::Signal<Option<String>>,
    on_parts_search: Callback<()>,
) -> Element {
    // Get selected vehicle for documents/alerts tabs
    let selected_vehicle = vehicles().first().cloned();

    // Compute alerts from deadlines
    let alerts = evaluate(&deadlines(), dasauto_core::Local::now().date_naive());

    let content: Element = match active_tab() {
        Tab::Home => home_tab(&vehicles, on_add, on_remove),
        Tab::Expenses => expenses_tab(&expenses, form, on_expense_save, on_expense_delete),
        Tab::Documents => documents_screen(
            selected_vehicle,
            documents,
            doc_form,
            banner,
            on_doc_save,
            on_doc_delete,
            on_doc_upload,
        ),
        Tab::Parts => parts_screen(
            parts_query,
            parts_results,
            parts_loading,
            parts_error,
            banner,
            on_parts_search,
        ),
        Tab::Profile => profile_tab(&profile, on_logout),
        Tab::Alerts => alerts_screen(
            selected_vehicle,
            deadlines,
            alerts,
            alert_form,
            banner,
            on_alert_save,
            on_alert_toggle_paid,
            on_alert_delete,
        ),
    };

    let banner_el: Element = match banner() {
        None => rsx! {},
        Some(Banner::Unconfigured) => {
            rsx! { div { class: "banner", {i18n::ERR_UNCONFIGURED} } }
        }
        Some(Banner::SyncFailed(msg)) => {
            rsx! { div { class: "banner", {msg} } }
        }
    };

    // The "Remover veículo?" bottom bar; None when nothing is armed.
    let remove_bar = confirm_bar(&vehicles, &remove_confirm).unwrap_or_else(|| rsx! {});

    rsx! {
        {banner_el}
        {remove_bar}
        {content}
        nav { class: "tabs",
            if syncing() {
                span { class: "syncing", {i18n::HOME_SYNCING} }
            }
            for t in Tab::ALL {
                TabButton { tab: t, active: active_tab() == t, on_click: on_tab }
            }
        }
    }
}

fn home_tab(
    vehicles: &dioxus::prelude::Signal<Vec<Vehicle>>,
    on_add: Callback<()>,
    on_remove: Callback<Uuid>,
) -> Element {
    if vehicles().is_empty() {
        rsx! {
            div { class: "card empty",
                h2 { {i18n::HOME_EMPTY_TITLE} }
                p { {i18n::HOME_EMPTY_TEXT} }
                button { class: "primary", onclick: move |_| on_add.call(()), {i18n::HOME_ADD} }
            }
        }
    } else {
        rsx! {
            section {
                h2 { {i18n::HOME_VEHICLES} }
                for v in vehicles().iter() {
                    VehicleCard { vehicle: v.clone(), on_remove: on_remove }
                }
                button { class: "link", onclick: move |_| on_add.call(()), {i18n::HOME_ADD} }
            }
        }
    }
}

#[component]
fn VehicleCard(vehicle: Vehicle, on_remove: Callback<Uuid>) -> Element {
    let name = vehicle_name(&vehicle);
    let plate = vehicle.plate.clone();
    let uf = vehicle.state_uo.clone();
    let id = vehicle.id;
    rsx! {
        div { class: "card vehicle-card",
            h3 { {name} }
            p { class: "plate-badge", {format!("{plate} {uf}")} }
            button {
                class: "link danger",
                onclick: move |_| on_remove.call(id),
                {i18n::HOME_REMOVE}
            }
        }
    }
}

fn profile_tab(
    profile: &dioxus::prelude::Signal<Option<Profile>>,
    on_logout: Callback<()>,
) -> Element {
    let email = profile
        .as_ref()
        .map(|p| p.email.clone())
        .unwrap_or_default();
    rsx! {
        div { class: "card",
            h2 { {i18n::TAB_PROFILE} }
            p { class: "hint", {email} }
            button { class: "danger", onclick: move |_| on_logout.call(()), {i18n::HOME_LOGOUT} }
        }
    }
}

#[component]
fn TabButton(tab: Tab, active: bool, on_click: Callback<Tab>) -> Element {
    let label = match tab {
        Tab::Home => i18n::TAB_HOME,
        Tab::Expenses => i18n::TAB_EXPENSES,
        Tab::Documents => i18n::TAB_DOCUMENTS,
        Tab::Parts => i18n::TAB_PARTS,
        Tab::Profile => i18n::TAB_PROFILE,
        Tab::Alerts => i18n::TAB_ALERTS,
    };
    let t = tab;
    rsx! {
        button {
            class: if active { "tab active" } else { "tab" },
            onclick: move |_| on_click.call(t),
            {label}
        }
    }
}

/// pt-BR label for an expense category (order follows ExpenseCategory::ALL).
fn cat_label(c: ExpenseCategory) -> &'static str {
    match c {
        ExpenseCategory::Fuel => i18n::EXP_CAT_FUEL,
        ExpenseCategory::Maintenance => i18n::EXP_CAT_MAINT,
        ExpenseCategory::Insurance => i18n::EXP_CAT_INSURANCE,
        ExpenseCategory::Tax => i18n::EXP_CAT_TAX,
        ExpenseCategory::Tire => i18n::EXP_CAT_TIRE,
        ExpenseCategory::Fine => i18n::EXP_CAT_FINE,
        ExpenseCategory::Other => i18n::EXP_CAT_OTHER,
    }
}

/// Expenses tab (T2-1): one always-visible card — category chip row,
/// amount/odometer/location inputs, save — plus a month-grouped list with a
/// "current month vs last" summary (plan §4.1/4.2: no wizard, no overlay).
fn expenses_tab(
    expenses: &dioxus::prelude::Signal<Vec<Expense>>,
    form: ExpenseForm,
    on_save: Callback<()>,
    on_delete: Callback<Uuid>,
) -> Element {
    let rows = expenses().to_vec();
    let sum_text = summary_text(&rows);
    rsx! {
        section {
            h2 { {i18n::TAB_EXPENSES} }
            ExpenseFormCard { form: form, on_save: on_save }
            if rows.is_empty() {
                div { class: "card empty",
                    p { {i18n::EXP_EMPTY_LIST} }
                }
            } else {
                if let Some(text) = sum_text {
                    div { class: "card exp-summary",
                        p { {text} }
                    }
                }
                for (m, items) in dasauto_core::expenses::group_by_month(&rows).iter() {
                    div { class: "exp-month",
                        h3 { {i18n::month_label(m.0, m.1)} }
                        for e in items.iter() {
                            ExpenseRow { expense: e.clone(), on_delete: on_delete }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ExpenseFormCard(form: ExpenseForm, on_save: Callback<()>) -> Element {
    let mut category = form.category;
    let mut title = form.title;
    let mut amount = form.amount;
    let mut date = form.date;
    let mut odometer = form.odometer;
    let mut location = form.location;
    let error = form.error;
    let busy = form.busy;
    rsx! {
        div { class: "card exp-form",
            h3 { {i18n::EXP_NEW} }
            div { class: "exp-cats",
                for c in ExpenseCategory::ALL {
                    button { class: if category() == c { "chip active" } else { "chip" },
                        onclick: move |_| category.set(c),
                        {cat_label(c)} }
                }
            }
            input {
                placeholder: i18n::EXP_TITLE_FIELD,
                oninput: move |e| title.set(e.value()),
            }
            input {
                class: "num",
                placeholder: i18n::EXP_AMOUNT,
                oninput: move |e| amount.set(e.value()),
            }
            input {
                class: "num",
                placeholder: i18n::EXP_DATE,
                oninput: move |e| date.set(e.value()),
            }
            input {
                class: "num",
                placeholder: i18n::EXP_ODOMETER,
                oninput: move |e| odometer.set(e.value()),
            }
            input {
                placeholder: i18n::EXP_LOCATION,
                oninput: move |e| location.set(e.value()),
            }
            button {
                class: "primary",
                disabled: busy(),
                onclick: move |_| on_save.call(()),
                { if busy() { i18n::EXP_SAVING } else { i18n::EXP_SAVE } }
            }
            if let Some(msg) = error() {
                p { class: "error", {msg} }
            }
        }
    }
}

#[component]
fn ExpenseRow(expense: Expense, on_delete: Callback<Uuid>) -> Element {
    let id = expense.id;
    let cat = cat_label(expense.category);
    let amount = i18n::money_str(expense.amount_cents);
    let day = expense.occurred_on.format("%d/%m").to_string();
    rsx! {
        div { class: "exp-row",
            span { class: "exp-day", {day} }
            span { class: "exp-title", {cat} }
            if let Some(km) = expense.odometer_km {
                span { class: "exp-odo", {format!("{km} km")} }
            }
            span { class: "exp-amount", {amount} }
            button { class: "exp-del", title: "Excluir", onclick: move |_| on_delete.call(id), "✕" }
        }
    }
}
