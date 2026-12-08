//! Parts search screen (T2-4) — pure view layer.
//! Queries the Mercado Livre proxy (`MLPartsClient`) through `actions::load_parts`.

use dasauto_core::parts::{
    listing_price_str, listing_shipping_str, smart_query, sort_results, ListingSort, PartsListing,
    PartsSearch,
};
use dioxus::prelude::*;

use crate::i18n;
use dasauto_core::entities::Vehicle;

#[allow(clippy::too_many_arguments)]
pub fn parts_screen(
    vehicle: Option<Vehicle>,
    mut query: dioxus::prelude::Signal<String>,
    mut augmented: dioxus::prelude::Signal<bool>,
    results: dioxus::prelude::Signal<Option<PartsSearch>>,
    sort: dioxus::prelude::Signal<ListingSort>,
    loading: dioxus::prelude::Signal<bool>,
    error: dioxus::prelude::Signal<Option<String>>,
    saved_searches: dioxus::prelude::Signal<Vec<dasauto_core::entities::SavedPartsSearch>>,
    on_search: Callback<String>,
    on_sort: Callback<ListingSort>,
    on_save: Callback<()>,
) -> Element {
    let raw = query().trim().to_string();
    let sorted: Vec<PartsListing> = match results() {
        Some(search) => sort_results(search.results.clone(), sort()),
        None => Vec::new(),
    };
    let has_results = !sorted.is_empty();

    let vehicle_name = vehicle
        .as_ref()
        .map(|v| {
            let mut s = format!("{} {}", v.make, v.model);
            if let Some(v_str) = &v.version {
                if !v_str.trim().is_empty() {
                    s.push(' ');
                    s.push_str(v_str.trim());
                }
            }
            s
        })
        .unwrap_or_default();

    let augment_label = if vehicle_name.is_empty() {
        i18n::PARTS_AUGMENTED.to_string()
    } else {
        format!("{}: {}", i18n::PARTS_AUGMENTED, vehicle_name)
    };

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
                    class: if augmented() { "chip active" } else { "chip" },
                    disabled: vehicle.is_none(),
                    onclick: move |_| augmented.set(!augmented()),
                    {augment_label}
                }
                button {
                    class: "primary",
                    disabled: loading() || raw.is_empty(),
                    onclick: move |_| {
                        let q = match (augmented(), vehicle.as_ref()) {
                            (true, Some(v)) => {
                                smart_query(&raw, &v.make, &v.model, v.version.as_deref())
                            }
                            _ => raw.clone(),
                        };
                        on_search.call(q);
                    },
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
            } else if has_results {
                div { class: "parts-sort",
                    button {
                        class: if sort() == ListingSort::Relevance { "chip active" } else { "chip" },
                        onclick: move |_| on_sort.call(ListingSort::Relevance),
                        {i18n::PARTS_SORT_RELEVANCE}
                    }
                    button {
                        class: if sort() == ListingSort::PriceAsc { "chip active" } else { "chip" },
                        onclick: move |_| on_sort.call(ListingSort::PriceAsc),
                        {i18n::PARTS_SORT_PRICE_ASC}
                    }
                    button {
                        class: if sort() == ListingSort::PriceDesc { "chip active" } else { "chip" },
                        onclick: move |_| on_sort.call(ListingSort::PriceDesc),
                        {i18n::PARTS_SORT_PRICE_DESC}
                    }
                }
                div { class: "card parts-list",
                    h3 { {i18n::PARTS_RESULTS} }
                    for listing in sorted.iter() {
                        PartsRow { listing: listing.clone() }
                    }
                    button {
                        class: "secondary",
                        onclick: move |_| on_save.call(()),
                        {i18n::PARTS_SAVE}
                    }
                }
            } else {
                div { class: "card empty",
                    p { {i18n::PARTS_NO_RESULTS} }
                }
            }
            SavedList { saved_searches: saved_searches }
        }
    }
}

#[component]
fn SavedList(
    saved_searches: dioxus::prelude::Signal<Vec<dasauto_core::entities::SavedPartsSearch>>,
) -> Element {
    let rows = saved_searches();
    if rows.is_empty() {
        return rsx! {
            div { class: "card empty",
                p { {i18n::PARTS_NO_SAVED} }
            }
        };
    }
    rsx! {
        div { class: "card saved-list",
            h3 { {i18n::PARTS_SAVED} }
            for search in rows.iter() {
                SavedRow { search: search.clone() }
            }
        }
    }
}

#[component]
fn SavedRow(search: dasauto_core::entities::SavedPartsSearch) -> Element {
    let count = search
        .snapshot
        .get("results")
        .and_then(|r| r.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let date = search.created_at.format("%d/%m/%Y").to_string();
    let query = search.query.clone();
    rsx! {
        div { class: "saved-row",
            span { class: "saved-query", {query} }
            span { class: "saved-meta",
                {format!("{} · {}", date, i18n::PARTS_SAVED_COUNT.replace("{}", &count.to_string()))}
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
