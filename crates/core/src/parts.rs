//! Parts search domain logic (plan.md §7, T2-4).
//!
//! Pure functions (query augmentation, sorting, price rendering) live here so
//! the whole surface is unit-testable without a device or the network. The
//! HTTP boundary (talking to the `ml-search` Edge Function proxy) lives in the
//! `net` crate behind the [`PartsSearchProvider`] trait; the in-memory fake
//! lives in `fakes`.
//!
//! The app talks to the Mercado Livre proxy only through
//! [`PartsSearchProvider`] — it never reaches `api.mercadolibre.com` directly
//! (plan §5.4: CORS + rate limits + server-side token).

use std::future::Future;

use serde::{Deserialize, Serialize};

use crate::money::Money;

/// A Mercado Livre listing as returned by the proxy (plan §5.4 response
/// shape). Prices are integer centavos; `None` means the seller hid the price
/// ("Consultar").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartsListing {
    /// ML listing id.
    pub id: String,
    /// e.g. "Pastilha dianteira VW Gol".
    pub title: String,
    /// BRL centavos, or `None` ("Consultar").
    pub price_cents: Option<i64>,
    /// ML currency code (e.g. "BRL"), or `None`.
    pub currency: Option<String>,
    /// Whether the listing ships free.
    pub shipping_free: Option<bool>,
    /// Shipping cost in centavos, or `None`.
    pub shipping_cost_cents: Option<i64>,
    /// Seller nickname.
    pub seller: Option<String>,
    /// "Ver no Mercado Livre" permalink.
    pub permalink: Option<String>,
    /// `published_date`, ISO-8601 string, or `None`.
    pub published_date: Option<String>,
}

/// The proxy response (plan §5.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartsSearch {
    /// The query that was run.
    pub q: String,
    /// ISO-8601 timestamp of when the proxy fetched the results.
    pub fetched_at: String,
    /// Top results (already limited to ≤ 50 by the proxy).
    pub results: Vec<PartsListing>,
}

/// How the results list is ordered. The proxy returns relevance order; the
/// client re-sorts (plan §5.4: "real server-side sort is a phase-2
/// enhancement").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListingSort {
    /// Relevance (the proxy's default order).
    Relevance,
    /// Cheapest first. Listings without a price sort last.
    PriceAsc,
    /// Most expensive first. Listings without a price sort last.
    PriceDesc,
}

/// The Mercado Livre proxy client. The app depends only on this trait; the
/// `net` crate implements it over HTTP to the Edge Function.
pub trait PartsSearchProvider: Send + Sync {
    /// Runs a search. `limit` is clamped to 50 by the proxy (plan §5.4).
    fn search(&self, query: &str, limit: usize) -> BoxFuture<'_, Result<PartsSearch, PartsError>>;
}

/// `BoxFuture` — lets the trait stay object-safe (`Arc<dyn …>`).
///
/// `Send + Sync` on native targets: the mobile/desktop runtime is
/// multi-threaded and `spawn`s `Send` tasks. On wasm32 the runtime is
/// single-threaded and the fetch backend yields `!Send` futures, so the
/// bounds are dropped there (same reasoning as `core::api::BoxFuture`).
#[cfg(target_arch = "wasm32")]
pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn Future<Output = T> + 'a>>;
#[cfg(not(target_arch = "wasm32"))]
pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn Future<Output = T> + Send + Sync + 'a>>;

/// Errors from a parts search. UI maps each variant to a pt-BR string
/// (rules.md §6: message text never leaks from the domain).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PartsError {
    /// The proxy reported an upstream (Mercado Livre) failure → 502.
    #[error("Mercado Livre indisponível. Tente novamente mais tarde.")]
    Upstream,

    /// No results for the query (proxy returned an empty list).
    #[error("Nenhum resultado para \"{0}\"")]
    Empty(String),

    /// The proxy returned a non-502 error status.
    #[error("Erro no servidor: {0}")]
    Server(String),
}

/// Augments a free-text part name with the vehicle's make/model/version
/// (plan §5.4: the client builds `"pastilha de freio Volkswagen Gol 1.6"` and
/// the user can clear the augmentation). `version` is optional; a trailing
/// empty segment is dropped.
pub fn smart_query(part: &str, make: &str, model: &str, version: Option<&str>) -> String {
    let mut query = format!("{part} {make} {model}").trim().to_string();
    // Collapse runs of whitespace to single spaces (so a trimmed, padded
    // make/model doesn't leave gaps).
    query = query.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(v) = version {
        let trimmed = v.trim();
        if !trimmed.is_empty() {
            query.push(' ');
            query.push_str(trimmed);
        }
    }
    query.trim().to_string()
}

/// Re-sorts the proxy's results by `mode`. Listings without a price sink to
/// the end (both directions) so a price-ordered list still shows priced items
/// first — matching the "top 50 by relevance/price" UX. Ties within a price
/// bucket break on title so the order is deterministic.
pub fn sort_results(results: Vec<PartsListing>, sort: ListingSort) -> Vec<PartsListing> {
    let mut rows = results;
    match sort {
        ListingSort::Relevance => {}
        ListingSort::PriceAsc => {
            rows.sort_by(|a, b| price_cmp(a, b).then_with(|| a.title.cmp(&b.title)))
        }
        ListingSort::PriceDesc => {
            rows.sort_by(|a, b| match (a.price_cents, b.price_cents) {
                // equal price (or both hidden): fall back to a title tiebreak
                (None, None) => a.title.cmp(&b.title).reverse(),
                // a is hidden: sink to the end; a has a price: come first
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (Some(_), None) => std::cmp::Ordering::Less,
                // both priced: pricier first
                (Some(x), Some(y)) => y.cmp(&x),
            })
        }
    }
    rows
}

/// Comparison for sorting: negative when `a` is cheaper than `b`, positive when
/// `a` is pricier. Listings without a price are always `> 0` so they sink to
/// the end.
fn price_cmp(a: &PartsListing, b: &PartsListing) -> std::cmp::Ordering {
    match (a.price_cents, b.price_cents) {
        (Some(x), Some(y)) => (x - y).cmp(&0),
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Greater, // `a` has no price → after `b`
        (Some(_), None) => std::cmp::Ordering::Less,    // `a` has a price → before `b`
    }
}

/// pt-BR price string for a listing: `Some(12990)` → "R$ 129,90",
/// `None` → "Consultar" (plan §5.4 ML price note).
pub fn listing_price_str(listing: &PartsListing) -> String {
    match listing.price_cents {
        Some(cents) => Money::from_cents(cents).format_brl(),
        None => "Consultar".to_string(),
    }
}

/// pt-BR shipping label: free → "Frete grátis", otherwise "R$ {cost}".
pub fn listing_shipping_str(listing: &PartsListing) -> String {
    match (listing.shipping_free, listing.shipping_cost_cents) {
        (Some(true), _) => "Frete grátis".to_string(),
        (Some(false), Some(cents)) => Money::from_cents(cents).format_brl(),
        _ => "Frete a consultar".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::SavedPartsSearch;
    use crate::Uuid;
    use chrono::{DateTime, TimeZone, Utc};

    fn listing(id: &str, cents: Option<i64>, free: bool, cost: Option<i64>) -> PartsListing {
        PartsListing {
            id: id.into(),
            title: format!("item {id}"),
            price_cents: cents,
            currency: Some("BRL".into()),
            shipping_free: Some(free),
            shipping_cost_cents: cost,
            seller: Some("loja".into()),
            permalink: Some(format!("https://ml.com/{id}")),
            published_date: Some("2026-11-01T00:00:00Z".into()),
        }
    }

    fn utc(y: i32, m: u32, d: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, 0, 0, 0).unwrap()
    }

    fn saved_search(vehicle_id: Uuid, query: &str, search_id: Uuid) -> SavedPartsSearch {
        SavedPartsSearch {
            id: search_id,
            vehicle_id,
            user_id: Uuid::from_u128(2),
            query: query.into(),
            // The snapshot is the ML listing array (one `results` object),
            // with a hidden-price listing so the round-trip keeps nulls intact.
            snapshot: serde_json::json!({
                "results": [
                    { "id": "MLB1", "title": "a", "price_cents": 1000 },
                    { "id": "MLB2", "title": "b", "price_cents": null },
                ]
            }),
            created_at: utc(2026, 11, 4),
        }
    }

    fn u(n: u8) -> Uuid {
        Uuid::from_u128(u128::from(n))
    }

    #[test]
    fn smart_query_includes_make_model_version() {
        let q = smart_query("pastilha de freio", "Volkswagen", "Gol", Some("1.6 MSI"));
        assert_eq!(q, "pastilha de freio Volkswagen Gol 1.6 MSI");
    }

    #[test]
    fn smart_query_drops_empty_version() {
        let q = smart_query("pastilha", "VW", "Gol", Some(""));
        assert_eq!(q, "pastilha VW Gol");
        let q2 = smart_query("pastilha", "VW", "Gol", None);
        assert_eq!(q2, "pastilha VW Gol");
    }

    #[test]
    fn smart_query_trims_everything() {
        let q = smart_query("  pastilha  ", " vw ", " gol ", Some(" 1.6 "));
        assert_eq!(q, "pastilha vw gol 1.6");
    }

    #[test]
    fn relevance_leaves_order_unchanged() {
        let rows = vec![
            listing("a", Some(3000), true, None),
            listing("b", Some(1000), false, None),
        ];
        let sorted = sort_results(rows, ListingSort::Relevance);
        assert_eq!(
            sorted.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            vec!["a", "b"]
        );
    }

    #[test]
    fn price_asc_orders_by_price() {
        let rows = vec![
            listing("a", Some(3000), true, None),
            listing("b", Some(1000), false, None),
            listing("c", None, false, None), // no price → last
        ];
        let sorted = sort_results(rows, ListingSort::PriceAsc);
        assert_eq!(
            sorted.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            vec!["b", "a", "c"]
        );
    }

    #[test]
    fn price_desc_orders_by_price() {
        let rows = vec![
            listing("a", Some(3000), true, None),
            listing("b", Some(1000), false, None),
        ];
        let sorted = sort_results(rows, ListingSort::PriceDesc);
        assert_eq!(
            sorted.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            vec!["a", "b"]
        );
    }

    #[test]
    fn no_price_sinks_to_the_end_in_both_directions() {
        let rows = vec![
            listing("a", None, false, None),
            listing("b", Some(1000), false, None),
            listing("c", None, false, None),
        ];
        let asc = sort_results(rows.clone(), ListingSort::PriceAsc);
        assert_eq!(
            asc.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            vec!["b", "a", "c"]
        );
        let desc = sort_results(rows, ListingSort::PriceDesc);
        assert_eq!(
            desc.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            vec!["b", "c", "a"]
        );
    }

    #[test]
    fn sort_is_stable_and_clones() {
        let rows = vec![
            listing("a", Some(3000), true, None),
            listing("b", Some(1000), false, None),
        ];
        let sorted = sort_results(rows.clone(), ListingSort::PriceAsc);
        // a fresh vec, not a borrow of the original
        assert_ne!(sorted, rows);
        assert_eq!(sorted.len(), 2);
    }

    #[test]
    fn listing_price_str_handles_null_and_values() {
        assert_eq!(
            listing_price_str(&listing("a", Some(12990), true, None)),
            "R$ 129,90"
        );
        assert_eq!(
            listing_price_str(&listing("b", None, false, None)),
            "Consultar"
        );
        assert_eq!(
            listing_price_str(&listing("c", Some(0), false, None)),
            "R$ 0,00"
        );
    }

    #[test]
    fn listing_shipping_str_detects_free_and_cost() {
        assert_eq!(
            listing_shipping_str(&listing("a", Some(100), true, None)),
            "Frete grátis"
        );
        assert_eq!(
            listing_shipping_str(&listing("b", Some(100), false, Some(1590))),
            "R$ 15,90"
        );
        assert_eq!(
            listing_shipping_str(&listing("c", Some(100), false, None)),
            "Frete a consultar"
        );
    }

    #[test]
    fn saved_search_round_trips_through_the_store() {
        use crate::store::{LocalStore, MemoryStore};
        let store = MemoryStore::new();
        let vid = Uuid::from_u128(9);
        let s = saved_search(vid, "pastilha de freio Volkswagen Gol 1.6", u(40));
        store.upsert_saved_parts_search(&s).unwrap();
        let got = store.get_saved_parts_search(&vid, &s.id).unwrap().unwrap();
        eprintln!("GOT: {got:?}");
        assert_eq!(got.query, s.query);
        // snapshot is preserved (JSON round-trip) with null price intact
        assert!(
            got.snapshot
                .get("results")
                .unwrap()
                .as_array()
                .unwrap()
                .len()
                == 2
        );
        assert!(
            got.snapshot.get("results").unwrap().as_array().unwrap()[1]["price_cents"].is_null()
        );
        assert!(store.list_saved_parts_searches(&vid).unwrap().len() == 1);
    }

    #[test]
    fn saved_search_validates_query() {
        let vid = Uuid::from_u128(41);
        let mut s = saved_search(vid, "ok", u(41));
        s.query = "  ".into();
        assert_eq!(s.validate().unwrap_err().field(), "query");
    }
}
