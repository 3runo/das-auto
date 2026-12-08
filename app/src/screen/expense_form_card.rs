//! Expense form card component.

use dioxus::prelude::*;

use crate::i18n;
use crate::screen::category_icon::cat_label;
use crate::state::ExpenseForm;
use dasauto_core::entities::ExpenseCategory;

#[component]
pub fn ExpenseFormCard(form: ExpenseForm, on_save: Callback<()>) -> Element {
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
