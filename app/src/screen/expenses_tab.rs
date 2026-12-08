//! Expenses tab (T2-1): one always-visible card — category chip row, amount/odometer/location inputs, save — plus a filter row and a month-grouped list with a "current month vs last" summary (plan §4.1/4.2: no wizard, no overlay).

use dasauto_core::entities::{Expense, ExpenseCategory};
use dasauto_core::expenses::group_by_month;
use dasauto_core::Uuid;
use dioxus::prelude::*;

use crate::actions::summary_text;
use crate::i18n;
use crate::screen::category_icon::cat_label;
use crate::screen::expense_form_card::ExpenseFormCard;
use crate::screen::expense_row::ExpenseRow;
use crate::state::ExpenseForm;

pub fn expenses_tab(
    expenses: &Signal<Vec<Expense>>,
    filter: Signal<Option<ExpenseCategory>>,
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
                for (m, items) in group_by_month(&filtered).iter() {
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
