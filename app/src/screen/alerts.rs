//! Alerts / Deadlines screen (T2-2) — pure view layer.
//!
//! Shows the user's deadlines (IPVA, licenciamento, seguro, inspeção) with
//! severity badges and "Pagar/Pago" toggle. Deep links to Detran.

use dasauto_core::alerts::{Alert, Severity};
use dasauto_core::entities::{Deadline, DeadlineKind, Vehicle};
use dasauto_core::Uuid;
use dioxus::prelude::*;

use crate::i18n;
use crate::state::{AlertForm, Banner};

#[allow(clippy::too_many_arguments)]
pub fn alerts_screen(
    vehicle: Option<Vehicle>,
    deadlines: dioxus::prelude::Signal<Vec<Deadline>>,
    alerts: Vec<Alert>,
    form: AlertForm,
    _banner: dioxus::prelude::Signal<Option<Banner>>,
    on_save: Callback<()>,
    on_toggle_paid: Callback<Uuid>,
    on_delete: Callback<Uuid>,
) -> Element {
    let rows = deadlines();

    rsx! {
        section {
            h2 { {i18n::TAB_ALERTS} }
            if vehicle.is_none() {
                div { class: "card empty",
                    p { {i18n::ALT_SELECT_VEHICLE} }
                }
            } else if alerts.is_empty() && rows.is_empty() {
                div { class: "card empty",
                    p { {i18n::ALT_EMPTY_LIST} }
                    button { class: "primary", onclick: move |_| on_save.call(()), {i18n::ALT_ADD} }
                }
            } else {
                // Active alerts section (expired + critical + upcoming)
                if !alerts.is_empty() {
                    div { class: "card",
                        h3 { {i18n::ALT_ACTIVE_ALERTS} }
                        for alert in alerts.iter() {
                            AlertRow { alert: alert.clone(), on_toggle_paid: on_toggle_paid }
                        }
                    }
                }
                // All deadlines list
                if !rows.is_empty() {
                    div { class: "card",
                        h3 { {i18n::ALT_ALL_DEADLINES} }
                        for dl in rows.iter() {
                            DeadlineRow { deadline: dl.clone(), on_toggle_paid: on_toggle_paid, on_delete: on_delete }
                        }
                    }
                }
                // Add new deadline form
                AlertFormCard { form: form, on_save: on_save }
            }
        }
    }
}

#[component]
fn AlertRow(alert: Alert, on_toggle_paid: Callback<Uuid>) -> Element {
    let id = alert.deadline.id;
    let severity_class = match alert.severity {
        Severity::Expired => "severity expired",
        Severity::Critical => "severity critical",
        Severity::Upcoming => "severity upcoming",
    };
    let severity_label = match alert.severity {
        Severity::Expired => i18n::ALT_SEVERITY_EXPIRED,
        Severity::Critical => i18n::ALT_SEVERITY_CRITICAL,
        Severity::Upcoming => i18n::ALT_SEVERITY_UPCOMING,
    };

    let days_text = if alert.days_left < 0 {
        format!("{} {}", i18n::ALT_OVERDUE_BY, alert.days_left.abs())
    } else if alert.days_left == 0 {
        i18n::ALT_DUE_TODAY.to_string()
    } else {
        format!("em {} {}", alert.days_left, i18n::ALT_DAYS)
    };

    rsx! {
        div { class: "alert-row",
            span { class: "alert-severity {severity_class}", {severity_label} }
            span { class: "alert-label", {alert.deadline.label} }
            span { class: "alert-days", {days_text} }
            if let Some(link) = &alert.deadline.deep_link {
                a { href: "{link}", target: "_blank", class: "link", {i18n::ALT_DETRAN_LINK} }
            }
            if !alert.deadline.paid {
                button {
                    class: "link",
                    onclick: move |_| on_toggle_paid.call(id),
                    {i18n::ALT_MARK_PAID}
                }
            }
        }
    }
}

#[component]
fn DeadlineRow(
    deadline: Deadline,
    on_toggle_paid: Callback<Uuid>,
    on_delete: Callback<Uuid>,
) -> Element {
    let id = deadline.id;
    let kind_label = match deadline.kind {
        DeadlineKind::Ipva => i18n::ALT_KIND_IPVA,
        DeadlineKind::Licensing => i18n::ALT_KIND_LICENSING,
        DeadlineKind::Insurance => i18n::ALT_KIND_INSURANCE,
        DeadlineKind::Inspection => i18n::ALT_KIND_INSPECTION,
        DeadlineKind::Other => i18n::ALT_KIND_OTHER,
    };
    let paid_badge = if deadline.paid {
        Some(rsx! { span { class: "chip paid", {i18n::ALT_PAID} } })
    } else {
        None
    };

    let due_date_str = deadline.due_on.format("%d/%m/%Y").to_string();

    rsx! {
        div { class: "deadline-row",
            span { class: "deadline-kind", {kind_label} }
            span { class: "deadline-label", {deadline.label} }
            span { class: "deadline-date", {due_date_str} }
            {paid_badge}
            if let Some(link) = &deadline.deep_link {
                a { href: "{link}", target: "_blank", class: "link", {i18n::ALT_DETRAN_LINK} }
            }
            if !deadline.paid {
                button {
                    class: "link",
                    onclick: move |_| on_toggle_paid.call(id),
                    {i18n::ALT_MARK_PAID}
                }
            }
            button { class: "deadline-del", title: "Excluir", onclick: move |_| on_delete.call(id), "✕" }
        }
    }
}

#[component]
fn AlertFormCard(form: AlertForm, on_save: Callback<()>) -> Element {
    let mut label = form.label;
    let mut kind = form.kind;
    let mut due_on = form.due_on;
    let mut deep_link = form.deep_link;
    let error = form.error;
    let busy = form.busy;

    rsx! {
        div { class: "card alert-form",
            h3 { {i18n::ALT_NEW} }
            input {
                placeholder: i18n::ALT_LABEL_FIELD,
                oninput: move |e| label.set(e.value()),
            }
            select {
                value: (*kind.read()).as_str(),
                oninput: move |e| kind.set(DeadlineKind::from_label(&e.value())),
                option { value: "", {i18n::ALT_KIND_EMPTY} }
                option { value: "ipva", {i18n::ALT_KIND_IPVA} }
                option { value: "licensing", {i18n::ALT_KIND_LICENSING} }
                option { value: "insurance", {i18n::ALT_KIND_INSURANCE} }
                option { value: "inspection", {i18n::ALT_KIND_INSPECTION} }
                option { value: "other", {i18n::ALT_KIND_OTHER} }
            }
            input {
                class: "num",
                placeholder: i18n::ALT_DUE_DATE,
                oninput: move |e| due_on.set(e.value()),
            }
            input {
                placeholder: i18n::ALT_DEEP_LINK_FIELD,
                oninput: move |e| deep_link.set(e.value()),
            }
            button {
                class: "primary",
                disabled: busy(),
                onclick: move |_| on_save.call(()),
                { if busy() { i18n::ALT_SAVING } else { i18n::ALT_SAVE } }
            }
            if let Some(msg) = error() {
                p { class: "error", {msg} }
            }
        }
    }
}
