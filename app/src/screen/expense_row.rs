//! Expense row component.

use dasauto_core::entities::Expense;
use dioxus::prelude::*;

use crate::i18n;
use crate::screen::category_icon::category_icon;
use dasauto_core::Uuid;

#[component]
pub fn ExpenseRow(expense: Expense, on_edit: Callback<Uuid>, on_delete: Callback<Uuid>) -> Element {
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
                onclick: move |evt: dioxus::prelude::Event<dioxus::prelude::MouseData>| {
                    evt.stop_propagation();
                    on_delete.call(id);
                },
                "✕"
            }
        }
    }
}
