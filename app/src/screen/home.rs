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

use dasauto_core::alerts::{evaluate, most_urgent, Severity};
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
    expense_filter: dioxus::prelude::Signal<Option<ExpenseCategory>>,
    on_expense_filter: Callback<Option<ExpenseCategory>>,
    form: ExpenseForm,
    on_expense_save: Callback<()>,
    on_expense_edit: Callback<Uuid>,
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
    parts_augmented: dioxus::prelude::Signal<bool>,
    parts_sort: dioxus::prelude::Signal<dasauto_core::parts::ListingSort>,
    parts_results: dioxus::prelude::Signal<Option<dasauto_core::parts::PartsSearch>>,
    parts_loading: dioxus::prelude::Signal<bool>,
    parts_error: dioxus::prelude::Signal<Option<String>>,
    saved_searches: dioxus::prelude::Signal<Vec<dasauto_core::entities::SavedPartsSearch>>,
    on_parts_search: Callback<String>,
    on_parts_sort: Callback<dasauto_core::parts::ListingSort>,
    on_parts_save: Callback<()>,
) -> Element {
    // Get selected vehicle for documents/alerts tabs
    let selected_vehicle = vehicles().first().cloned();

    // Compute alerts from deadlines
    let alerts = evaluate(&deadlines(), dasauto_core::Local::now().date_naive());

    let content: Element = match active_tab() {
        Tab::Home => HomeTab(&vehicles, &expenses, &alerts, on_add, on_remove),
        Tab::Expenses => expenses_tab(
            &expenses,
            expense_filter,
            on_expense_filter,
            form,
            on_expense_save,
            on_expense_edit,
            on_expense_delete,
        ),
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
            selected_vehicle,
            parts_query,
            parts_augmented,
            parts_results,
            parts_sort,
            parts_loading,
            parts_error,
            saved_searches,
            on_parts_search,
            on_parts_sort,
            on_parts_save,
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
        Some(Banner::SyncFailed(msg)) | Some(Banner::Info(msg)) => {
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

/// The Home tab (T2-1): Next-deadline card, Spending card, vehicle list, and
/// an "Add vehicle" button.
#[allow(non_snake_case)]
fn HomeTab(
    vehicles: &dioxus::prelude::Signal<Vec<Vehicle>>,
    expenses: &dioxus::prelude::Signal<Vec<Expense>>,
    alerts: &[dasauto_core::alerts::Alert],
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
                NextDeadlineCard { alert: most_urgent(alerts).cloned() }
                SpendingCard { expenses: *expenses }
                h2 { {i18n::HOME_VEHICLES} }
                for v in vehicles().iter() {
                    VehicleCard { vehicle: v.clone(), on_remove: on_remove }
                }
                button { class: "link", onclick: move |_| on_add.call(()), {i18n::HOME_ADD} }
            }
        }
    }
}

/// Plan §5.5 — "Next deadline" card: the most urgent active alert, or the
/// "Sem pendências" state.
#[component]
fn NextDeadlineCard(alert: Option<dasauto_core::alerts::Alert>) -> Element {
    let Some(alert) = alert else {
        return rsx! {
            div { class: "card home-next",
                h3 { {i18n::HOME_NEXT_DEADLINE} }
                p { class: "hint", {i18n::HOME_NO_PENDING} }
            }
        };
    };
    let days_text = if alert.days_left < 0 {
        format!("{} {}", i18n::ALT_OVERDUE_BY, alert.days_left.abs())
    } else if alert.days_left == 0 {
        i18n::ALT_DUE_TODAY.to_string()
    } else {
        format!("em {} {}", alert.days_left, i18n::ALT_DAYS)
    };
    let severity_class = match alert.severity {
        Severity::Expired => "severity expired",
        Severity::Critical => "severity critical",
        Severity::Upcoming => "severity upcoming",
    };
    rsx! {
        div { class: "card home-next",
            h3 { {i18n::HOME_NEXT_DEADLINE} }
            p { class: "home-next-label",
                span { class: "alert-severity {severity_class}",
                    {match alert.severity {
                        Severity::Expired => i18n::ALT_SEVERITY_EXPIRED,
                        Severity::Critical => i18n::ALT_SEVERITY_CRITICAL,
                        Severity::Upcoming => i18n::ALT_SEVERITY_UPCOMING,
                    }}
                }
                {alert.deadline.label}
            }
            p { class: "hint", {days_text} }
        }
    }
}

/// Plan §5.5 — "Spending this month" card: total + month-over-month delta.
#[component]
fn SpendingCard(expenses: dioxus::prelude::Signal<Vec<Expense>>) -> Element {
    let today = dasauto_core::Local::now().date_naive();
    let summary = dasauto_core::expenses::month_summary(&expenses(), today);
    let month_label = i18n::month_label(summary.current_month.0, summary.current_month.1);
    let delta_text = match summary.delta_pct {
        Some(p) if p > 0 => i18n::EXP_DELTA_UP.replace("{}", &p.to_string()),
        Some(p) if p < 0 => i18n::EXP_DELTA_DOWN.replace("{}", &p.abs().to_string()),
        Some(_) => i18n::EXP_DELTA_SAME.to_string(),
        None => i18n::EXP_DELTA_NONE.to_string(),
    };
    rsx! {
        div { class: "card home-spending",
            h3 { {i18n::HOME_SPENDING} }
            p { class: "home-spending-total", {i18n::money_str(summary.current_total_cents)} }
            p { class: "hint", {format!("{} — {}", month_label, delta_text)} }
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
/// amount/odometer/location inputs, save — plus a filter row and a
/// month-grouped list with a "current month vs last" summary (plan §4.1/4.2:
/// no wizard, no overlay).
fn expenses_tab(
    expenses: &dioxus::prelude::Signal<Vec<Expense>>,
    filter: dioxus::prelude::Signal<Option<ExpenseCategory>>,
    on_filter: Callback<Option<ExpenseCategory>>,
    form: ExpenseForm,
    on_save: Callback<()>,
    on_edit: Callback<Uuid>,
    on_delete: Callback<Uuid>,
) -> Element {
    let rows = expenses().to_vec();
    let active_filter = filter();
    let filtered: Vec<Expense> = match active_filter {
        Some(cat) => rows.iter().filter(|e| e.category == cat).cloned().collect(),
        None => rows.clone(),
    };
    let sum_text = summary_text(&rows);
    rsx! {
        section {
            h2 { {i18n::TAB_EXPENSES} }
            ExpenseFormCard { form: form, on_save: on_save }
            div { class: "exp-filters",
                button {
                    class: if active_filter.is_none() { "chip active" } else { "chip" },
                    onclick: move |_| on_filter.call(None),
                    {i18n::EXP_FILTER_ALL}
                }
                for c in ExpenseCategory::ALL {
                    button {
                        class: if active_filter == Some(c) { "chip active" } else { "chip" },
                        onclick: move |_| on_filter.call(Some(c)),
                        {cat_label(c)}
                    }
                }
            }
            if filtered.is_empty() {
                div { class: "card empty",
                    p { {i18n::EXP_EMPTY_LIST} }
                }
            } else {
                if let Some(text) = sum_text {
                    div { class: "card exp-summary",
                        p { {text} }
                    }
                }
                for (m, items) in dasauto_core::expenses::group_by_month(&filtered).iter() {
                    div { class: "exp-month",
                        h3 { {i18n::month_label(m.0, m.1)} }
                        for e in items.iter() {
                            ExpenseRow { expense: e.clone(), on_edit: on_edit, on_delete: on_delete }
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
    let mut notes = form.notes;
    let error = form.error;
    let busy = form.busy;
    let editing = (form.editing_id)().is_some();
    rsx! {
        div { class: "card exp-form",
            h3 {
                if editing { {i18n::EXP_EDIT} } else { {i18n::EXP_NEW} }
            }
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
            input {
                placeholder: i18n::EXP_NOTES_FIELD,
                oninput: move |e| notes.set(e.value()),
            }
            button {
                class: "primary",
                disabled: busy(),
                onclick: move |_| on_save.call(()),
                { if busy() { i18n::EXP_SAVING } else if editing { i18n::EXP_EDIT_SAVE } else { i18n::EXP_SAVE } }
            }
            if editing {
                button {
                    class: "link",
                    onclick: move |_| {
                        let mut f = form;
                        f.reset();
                    },
                    {i18n::EXP_CANCEL}
                }
            }
            if let Some(msg) = error() {
                p { class: "error", {msg} }
            }
        }
    }
}

#[component]
fn ExpenseRow(expense: Expense, on_edit: Callback<Uuid>, on_delete: Callback<Uuid>) -> Element {
    let id = expense.id;
    let amount = i18n::money_str(expense.amount_cents);
    let day = expense.occurred_on.format("%d/%m/%Y").to_string();
    let title = expense.title.clone();
    let odometer_km = expense.odometer_km;
    rsx! {
        div { class: "exp-row",
            onclick: move |_| on_edit.call(id),
            span { class: "exp-icon", {category_icon(expense.category)} }
            span { class: "exp-day", {day} }
            span { class: "exp-title", {title} }
            if let Some(km) = odometer_km {
                span { class: "exp-odo", {format!("{km} km")} }
            }
            span { class: "exp-amount", {amount} }
            button {
                class: "exp-del",
                title: i18n::EXP_DELETE,
                onclick: move |evt: Event<MouseData>| {
                    evt.stop_propagation();
                    on_delete.call(id);
                },
                "✕"
            }
        }
    }
}

/// Inline SVG icon per expense category (stroke = currentColor, 16x16).
/// Kept tiny and hand-written — no asset pipeline (design language §8).
fn category_icon(c: ExpenseCategory) -> Element {
    let inner: Element = match c {
        ExpenseCategory::Fuel => rsx! {
            path { d: "M12 3c3 4 6 7.5 6 11a6 6 0 0 1-12 0c0-3.5 3-7 6-11z" }
        },
        ExpenseCategory::Maintenance => rsx! {
            circle { cx: "12", cy: "12", r: "3" }
            path { d: "M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1L7 17M17 7l2.1-2.1" }
        },
        ExpenseCategory::Insurance => rsx! {
            path { d: "M12 3l7 3v5c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6l7-3z" }
        },
        ExpenseCategory::Tax => rsx! {
            path { d: "M6 3h12v18l-2-1.5L14 21l-2-1.5L10 21l-2-1.5L6 21V3z" }
            path { d: "M9 8h6M9 12h6" }
        },
        ExpenseCategory::Tire => rsx! {
            circle { cx: "12", cy: "12", r: "8" }
            circle { cx: "12", cy: "12", r: "3" }
            path { d: "M12 4v3M12 17v3M4 12h3M17 12h3" }
        },
        ExpenseCategory::Fine => rsx! {
            path { d: "M12 4L2 20h20L12 4z" }
            path { d: "M12 10v4M12 17h.01" }
        },
        ExpenseCategory::Other => rsx! {
            circle { cx: "12", cy: "12", r: "5" }
        },
    };
    rsx! {
        svg {
            class: "exp-cat-icon",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.8",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            {inner}
        }
    }
}
