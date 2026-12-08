//! Tab button component.

use dioxus::prelude::*;

use crate::i18n;
use crate::state::Tab;

#[component]
pub fn TabButton(tab: Tab, active: bool, on_click: Callback<Tab>) -> Element {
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
