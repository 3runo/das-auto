//! Plan §5.5 — "Spending this month" card: total + month-over-month delta.

use dasauto_core::entities::Expense;
use dioxus::prelude::*;

use crate::i18n;

/// Plan §5.5 — "Spending this month" card: total + month-over-month delta.
#[component]
pub fn SpendingCard(expenses: Signal<Vec<Expense>>) -> Element {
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
