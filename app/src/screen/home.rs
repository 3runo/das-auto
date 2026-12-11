//! Home dashboard + bottom tab bar (T1-2/T2-1/T2-2) — pure view layer.
//!
//! The Home tab lists the user's vehicles; the Expenses tab renders the form
//! card + month-grouped list (aggregation lives in `dasauto_core::expenses`
//! and the summary text in `actions::summary_text`); the Documents tab shows
//! the document vault; the Alerts tab shows deadlines; the Parts tab is a
//! phase-2 placeholder; the Profile tab shows user info. The individual
//! sub-components live in separate modules under `app/src/screen/`.
//!
//! 0.8.0-alpha.3 notes:
//! - `Profile` lives in `dasauto_core::session` (not `entities`).
//! - A signal is read by *calling* it: `vehicles()` (a path) works; calling
//!   `.iter()` directly on the `Signal` picks a different (signal-ref) method,
//!   so read the Vec first: `vehicles().iter()`.
//! - rsx `move` closures must be `'static`; an `&EventHandler` parameter is a
//!   non-`'static` borrow, so clone the (Copy) handler to an owned local first.
use dasauto_core::alerts::evaluate;
use dasauto_core::entities::{Deadline, Document, Expense, ExpenseCategory, Vehicle};
use dasauto_core::session::Profile;
use dasauto_core::Uuid;
use dioxus::prelude::*;

use crate::actions::confirm_bar;
use crate::i18n;
use crate::screen::alerts::alerts_screen;
use crate::screen::documents::documents_screen;
use crate::screen::expenses_tab::expenses_tab;
use crate::screen::home_tab::HomeTab;
use crate::screen::parts::parts_screen;
use crate::screen::profile_tab::profile_tab;
use crate::screen::tab_button::TabButton;
use crate::state::{AlertForm, Banner, DocumentForm, ExpenseForm, Tab};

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
    deadlines: dioxus::prelude::Signal<Vec<Deadline>>,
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
    pending: dioxus::prelude::Signal<usize>,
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
            } else if pending() == 0 {
                span { class: "synced", {i18n::HOME_SYNCED} }
            } else {
                span { class: "pending", {format!("{} pendentes", pending())} }
            }
            for t in Tab::ALL {
                TabButton { tab: t, active: active_tab() == t, on_click: on_tab }
            }
        }
    }
}
