//! Parts search screen (T2-4) — pure view layer.
//! Queries the Mercado Livre proxy (`MLPartsClient`) through `actions::load_parts`.

use dasauto_core::parts::{listing_price_str, listing_shipping_str, PartsListing};
use dioxus::prelude::*;

use crate::i18n;
use crate::state::Banner;

#[allow(clippy::too_many_arguments)]
pub fn parts_screen(
    mut query: dioxus::prelude::Signal<String>,
    results: dioxus::prelude::Signal<Option<dasauto_core::parts::PartsSearch>>,
    loading: dioxus::prelude::Signal<bool>,
    error: dioxus::prelude::Signal<Option<String>>,
    _banner: dioxus::prelude::Signal<Option<Banner>>,
    on_search: Callback<()>,
) -> Element {
    let rows = results().map(|s| s.results.clone()).unwrap_or_default();

    rsx! {
        section {
            h2 { {i18n::TAB_PARTS} }
            div { class: "card parts-search",
                input {
                    class: "search-input",
                    placeholder: i18n::PARTS_SEARCH_PLACEHOLDER,
                    value: query(),
                    oninput: move |e| query.set(e.value()),
                }
                button {
                    class: "primary",
                    disabled: loading(),
                    onclick: move |_| on_search.call(()),
                    { if loading() { i18n::EXP_SAVING } else { i18n::PARTS_SEARCH_BUTTON } }
                }
            }
            if let Some(msg) = error() {
                div { class: "card error",
                    p { {msg} }
                }
            } else if loading() {
                div { class: "card empty",
                    p { {i18n::AUTH_LOADING} }
                }
            } else if rows.is_empty() {
                div { class: "card empty",
                    p { {i18n::PARTS_NO_RESULTS} }
                }
            } else {
                div { class: "card parts-list",
                    h3 { {i18n::PARTS_RESULTS} }
                    for listing in rows.iter() {
                        PartsRow { listing: listing.clone() }
                    }
                }
            }
        }
    }
}

#[component]
fn PartsRow(listing: PartsListing) -> Element {
    let title = listing.title.clone();
    let price = listing_price_str(&listing);
    let shipping = listing_shipping_str(&listing);
    let seller = listing.seller.clone().unwrap_or_default();
    let permalink = listing.permalink.clone().unwrap_or_default();

    rsx! {
        div { class: "parts-row",
            div { class: "parts-info",
                h4 { {title} }
                p { class: "parts-price", {price} }
                p { class: "parts-shipping", {shipping} }
                if !seller.is_empty() {
                    p { class: "parts-seller", {format!("{}: {}", i18n::PARTS_SELLER, seller)} }
                }
            }
            if !permalink.is_empty() {
                a {
                    class: "parts-link",
                    href: permalink,
                    target: "_blank",
                    rel: "noopener",
                    {i18n::PARTS_VER_ML}
                }
            }
        }
    }
}
