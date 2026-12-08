//! Expense category helpers: pt-BR labels and inline SVG icons.
//!
//! Inline SVG icon per expense category (stroke = currentColor, 16x16).

use dioxus::prelude::*;

use crate::i18n;
use dasauto_core::entities::ExpenseCategory;

/// pt-BR label for an expense category (order follows ExpenseCategory::ALL).
pub fn cat_label(c: ExpenseCategory) -> &'static str {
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

/// Inline SVG icon per expense category (stroke = currentColor, 16x16).
/// Kept tiny and hand-written — no asset pipeline (design language §8).
pub fn category_icon(c: ExpenseCategory) -> Element {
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
