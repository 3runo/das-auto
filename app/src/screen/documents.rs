//! Documents vault screen (T2-2) — pure view layer.
//!
//! Shows the user's documents for the selected vehicle with status chips
// (Válido / Expira em breve / Vencido). Upload, view, edit metadata, delete.

use dasauto_core::entities::{DocType, Document, Vehicle};
use dasauto_core::Uuid;
use dioxus::prelude::*;

use crate::i18n;
use crate::state::{Banner, DocumentForm};

pub fn documents_screen(
    vehicle: Option<Vehicle>,
    documents: dioxus::prelude::Signal<Vec<Document>>,
    form: DocumentForm,
    _banner: dioxus::prelude::Signal<Option<Banner>>,
    on_save: Callback<()>,
    on_delete: Callback<Uuid>,
    on_upload: Callback<()>,
) -> Element {
    let rows = documents();
    rsx! {
        section {
            h2 { {i18n::TAB_DOCUMENTS} }
            if vehicle.is_none() {
                div { class: "card empty",
                    p { {i18n::DOC_SELECT_VEHICLE} }
                }
            } else if rows.is_empty() {
                div { class: "card empty",
                    p { {i18n::DOC_EMPTY_LIST} }
                    button { class: "primary", onclick: move |_| on_upload.call(()), {i18n::DOC_UPLOAD} }
                }
            } else {
                DocumentFormCard { form: form, on_save: on_save, on_upload: on_upload }
                for doc in rows.iter() {
                    DocumentRow { document: doc.clone(), on_delete: on_delete }
                }
            }
        }
    }
}

#[component]
fn DocumentFormCard(form: DocumentForm, on_save: Callback<()>, on_upload: Callback<()>) -> Element {
    let mut name = form.name;
    let mut doc_type = form.doc_type;
    let mut valid_from = form.valid_from;
    let mut valid_until = form.valid_until;
    let error = form.error;
    let busy = form.busy;

    rsx! {
        div { class: "card doc-form",
            h3 { {i18n::DOC_NEW} }
            input {
                placeholder: i18n::DOC_NAME_FIELD,
                oninput: move |e| name.set(e.value()),
            }
            select {
                value: (*doc_type.read()).as_str(),
                oninput: move |e| doc_type.set(DocType::from_label(&e.value())),
                option { value: "", {i18n::DOC_TYPE_EMPTY} }
                option { value: "crlv", {i18n::DOC_TYPE_CRLV} }
                option { value: "insurance", {i18n::DOC_TYPE_INSURANCE} }
                option { value: "registration", {i18n::DOC_TYPE_REGISTRATION} }
                option { value: "warranty", {i18n::DOC_TYPE_WARRANTY} }
                option { value: "other", {i18n::DOC_TYPE_OTHER} }
            }
            input {
                class: "num",
                placeholder: i18n::DOC_VALID_FROM,
                oninput: move |e| valid_from.set(e.value()),
            }
            input {
                class: "num",
                placeholder: i18n::DOC_VALID_UNTIL,
                oninput: move |e| valid_until.set(e.value()),
            }
            div { class: "btn-row",
                button { class: "secondary", onclick: move |_| on_upload.call(()), {i18n::DOC_UPLOAD} }
                button {
                    class: "primary",
                    disabled: busy(),
                    onclick: move |_| on_save.call(()),
                    { if busy() { i18n::DOC_SAVING } else { i18n::DOC_SAVE } }
                }
            }
            if let Some(msg) = error() {
                p { class: "error", {msg} }
            }
        }
    }
}

/// Computes the document status chip from `valid_until` (the comparison
/// itself lives in `core::documents` — this is only the label mapping).
fn doc_status_chip(valid_until: Option<dasauto_core::NaiveDate>) -> Option<Element> {
    let today = dasauto_core::Local::now().date_naive();
    dasauto_core::documents::doc_status(valid_until, today).map(|status| {
        let (label, class) = match status {
            dasauto_core::documents::DocStatus::Expired => {
                (i18n::DOC_STATUS_EXPIRED, "chip expired")
            }
            dasauto_core::documents::DocStatus::ExpiringSoon => {
                (i18n::DOC_STATUS_EXPIRING, "chip expiring")
            }
            dasauto_core::documents::DocStatus::Valid => (i18n::DOC_STATUS_VALID, "chip valid"),
        };
        rsx! { span { class: "{class}", {label} } }
    })
}

#[component]
fn DocumentRow(document: Document, on_delete: Callback<Uuid>) -> Element {
    let id = document.id;
    let status_chip = doc_status_chip(document.valid_until);

    let type_label = match document.doc_type {
        DocType::Crlv => i18n::DOC_TYPE_CRLV,
        DocType::Insurance => i18n::DOC_TYPE_INSURANCE,
        DocType::Registration => i18n::DOC_TYPE_REGISTRATION,
        DocType::Warranty => i18n::DOC_TYPE_WARRANTY,
        DocType::Other => i18n::DOC_TYPE_OTHER,
    };

    rsx! {
        div { class: "doc-row",
            span { class: "doc-name", {document.name} }
            span { class: "doc-type", {type_label} }
            {status_chip}
            if let Some(vu) = document.valid_until {
                span { class: "doc-date", {format!("até {}", vu.format("%d/%m/%Y"))} }
            }
            button { class: "doc-del", title: i18n::DOC_DELETE, onclick: move |_| on_delete.call(id), "✕" }
        }
    }
}
