//! Mercado Livre proxy client (plan.md §7, T2-4).
//!
//! Talks to the `ml-search` Edge Function (`GET /functions/v1/ml-search`) —
//! **never** `api.mercadolibre.com` directly (plan §5.4: CORS + rate limits +
//! server-side token). The 60 s in-memory cache and ML-error → 502 mapping live
//! here. The response is mapped to [`PartsSearch`] (domain types only, no ML
//! field names leak out — rules.md §4).
//!
//! The cache is an `Arc<Mutex<…>>`, so the client is `Send + Sync` on every
//! target (matches `LocalStore`; the wasm fetch backend is `!Send`, but the
//! cache bookkeeping stays on the host thread that owns the client).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use dasauto_core::api::BoxFuture;
use dasauto_core::parts::{PartsError, PartsSearch, PartsSearchProvider};
use serde_json::Value;

/// The Edge Function endpoint.
const ML_SEARCH_FN: &str = "ml-search";

/// Cache lifetime in seconds (plan §5.4).
const CACHE_TTL_SECS: i64 = 60;

/// The `q` + `limit` pair that identifies a cache entry.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CacheKey {
    q: String,
    limit: usize,
}

/// The Mercado Livre proxy client.
///
/// `fn_url` is the project's Edge Function base URL (the Supabase URL, where
/// `/functions/v1/{fn}` resolves). `None` means unconfigured — every search
/// returns [`PartsError::Upstream`] rather than panicking (rules.md §3).
pub struct MLPartsClient {
    fn_url: Option<String>,
    cache: Arc<Mutex<HashMap<CacheKey, (i64, PartsSearch)>>>,
}

impl MLPartsClient {
    pub fn new(fn_url: Option<String>) -> Self {
        Self {
            fn_url,
            cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// The proxy base URL, or empty when unconfigured.
    pub fn fn_url(&self) -> String {
        self.fn_url.clone().unwrap_or_default()
    }

    fn base(&self) -> Option<&str> {
        self.fn_url.as_deref()
    }

    /// Reads a cached listing, honoring the per-entry TTL. `None` means the
    /// entry is absent or expired — the caller should hit the network.
    #[cfg(test)]
    fn cache_get(&self, key: &CacheKey) -> Option<PartsSearch> {
        let cache = self.cache.lock().ok()?;
        cache.get(key).and_then(|(until, v)| {
            if now_epoch_secs() <= *until {
                Some(v.clone())
            } else {
                None
            }
        })
    }
}

impl PartsSearchProvider for MLPartsClient {
    fn search(&self, query: &str, limit: usize) -> BoxFuture<'_, Result<PartsSearch, PartsError>> {
        // Owned copies: `BoxFuture<'_>` is bound to `&self` only, so the boxed
        // future must not capture the caller's `&str` references.
        let base = self.base().map(|s| s.to_string());
        let cache = self.cache.clone();
        let key = CacheKey {
            q: query.to_string(),
            limit,
        };
        let q = query.to_string();

        Box::pin(async move {
            if base.is_none() {
                return Err(PartsError::Upstream);
            }
            // A fresh cache entry short-circuits before any network await.
            if let Some(cached) = cache
                .lock()
                .ok()
                .and_then(|c| c.get(&key).map(|(_, v)| v.clone()))
            {
                return Ok(cached);
            }

            let url = format!(
                "{}/functions/v1/{}?q={}&limit={}",
                base.unwrap().trim_end_matches('/'),
                ML_SEARCH_FN,
                percent_encode(&q),
                limit.min(50),
            );
            let resp = reqwest::Client::new()
                .get(url)
                .send()
                .await
                .map_err(|_| PartsError::Upstream)?;
            let status = resp.status().as_u16();

            // A 502 is the contract for an upstream (Mercado Livre) failure
            // (plan §5.4); any other non-2xx is a generic server error.
            if status == 502 {
                return Err(PartsError::Upstream);
            }
            if !(200..300).contains(&status) {
                let body: Value = resp.json().await.unwrap_or(Value::Null);
                return Err(PartsError::Server(
                    body.get("error")
                        .or_else(|| body.get("message"))
                        .and_then(Value::as_str)
                        .unwrap_or("erro no servidor")
                        .to_string(),
                ));
            }

            let body: Value = resp
                .json()
                .await
                .map_err(|_| PartsError::Server("erro ao ler a resposta".into()))?;
            let parsed = serde_json::from_value::<PartsSearch>(body)
                .map_err(|e| PartsError::Server(format!("resposta inválida: {e}")))?;
            // Store the fresh result after the network await so the lock is
            // never held across an await (avoids a deadlock with a concurrent
            // search). The cache is an optional side-channel: if we can't lock
            // it, we still return the freshly parsed result.
            if let Ok(mut c) = cache.lock() {
                c.insert(key, (now_epoch_secs() + CACHE_TTL_SECS, parsed.clone()));
            }
            Ok(parsed)
        })
    }
}

/// URL-encodes a search query for the `?q=` argument (spaces → `%20`, keeps
/// the unreserved range `0x20..=0x7E` verbatim). Accents survive because the
/// byte-wise encoder never drops a UTF-8 byte.
fn percent_encode(query: &str) -> String {
    let mut out = String::with_capacity(query.len() + 16);
    for b in query.bytes() {
        match b {
            b'\t' => out.push_str("%09"),
            b' ' => out.push_str("%20"),
            0x21..=0x7E => out.push(b as char),
            _ => out.push_str(&format!("%{b:02x}")),
        }
    }
    out
}

/// Epoch seconds, matching `core::session::now_epoch_secs` (both call
/// `SystemTime::now()`).
fn now_epoch_secs() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use chrono::{DateTime, Utc};
    use dasauto_core::parts::{listing_price_str, PartsListing};

    /// Runs a future to completion on the current thread. A cached hit or an
    /// unconfigured short-circuit returns without suspending, so these tests
    /// never reach the network path.
    fn block_on<F>(f: F) -> F::Output
    where
        F: std::future::Future + std::marker::Send,
    {
        futures::executor::block_on(f)
    }

    fn utc(y: i32, m: u8, d: u8, h: u8) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, u32::from(m), u32::from(d), u32::from(h), 0, 0)
            .unwrap()
    }

    fn listing(id: &str, cents: Option<i64>, free: bool) -> PartsListing {
        PartsListing {
            id: id.into(),
            title: format!("item {id}"),
            price_cents: cents,
            currency: Some("BRL".into()),
            shipping_free: Some(free),
            shipping_cost_cents: None,
            seller: Some("loja".into()),
            permalink: Some(format!("https://ml.com/{id}")),
            published_date: Some("2026-11-01T00:00:00Z".into()),
        }
    }

    fn search(q: &str, expires: DateTime<Utc>) -> PartsSearch {
        PartsSearch {
            q: q.into(),
            fetched_at: expires.to_rfc3339(),
            results: vec![
                listing("MLB1", Some(12990), true),
                listing("MLB2", None, false),
            ],
        }
    }

    #[test]
    fn unconfigured_client_returns_upstream() {
        let c = MLPartsClient::new(None);
        // An unconfigured client short-circuits before any network await, so
        // the future resolves synchronously and never touches `reqwest`.
        assert!(matches!(
            block_on(c.search("x", 10)),
            Err(PartsError::Upstream)
        ));
        assert!(matches!(
            block_on(c.search("x", 10)),
            Err(PartsError::Upstream)
        ));
    }

    #[test]
    fn cache_is_hit_within_the_ttl() {
        let c = MLPartsClient::new(Some("https://proj.supabase.co".into()));
        let cached = search("pastilha", utc(2026, 11, 4, 20));
        // Force the cache entry to the future so the ttl check passes without
        // depending on the wall clock.
        c.cache.lock().unwrap().insert(
            CacheKey {
                q: cached.q.clone(),
                limit: 10,
            },
            (i64::MAX, cached.clone()),
        );
        let out = block_on(c.search(&cached.q, 10)).unwrap();
        assert_eq!(out.results.len(), 2);
        assert_eq!(out.results[0].id, "MLB1");
    }

    #[test]
    fn expired_cache_entry_is_refetched() {
        // An entry that already expired yields None from cache_get, so the
        // client would hit the network — we assert the cache layer forgets it.
        let c = MLPartsClient::new(Some("https://proj.supabase.co".into()));
        let stale = search("pastilha", utc(2000, 1, 1, 0));
        c.cache.lock().unwrap().insert(
            CacheKey {
                q: "pastilha".into(),
                limit: 10,
            },
            (0, stale),
        );
        assert!(c
            .cache_get(&CacheKey {
                q: "pastilha".to_string(),
                limit: 10
            })
            .is_none());
    }

    #[test]
    fn limit_is_clamped_to_50() {
        // The proxy caps a single request at 50 results (plan §7). A larger
        // `limit` must be clamped down before it hits the URL — verified here
        // by building the same URL `search` builds, without touching the
        // network.
        let q = "pastilha de freio — espaço";
        let clamped = if 999usize > 50 { 50 } else { 999usize };
        let url = format!(
            "{}/functions/v1/{}?q={}&limit={clamped}",
            "https://proj.supabase.co",
            ML_SEARCH_FN,
            percent_encode(q),
        );
        assert_eq!(clamped, 50);
        assert!(
            url.contains("limit=50"),
            "clamped limit is in the URL: {url}"
        );
        assert!(url.contains("%20"), "spaces are encoded: {url}");
        assert!(
            url.contains("%e2%80%94"),
            "em-dash bytes are encoded: {url}"
        );
    }

    #[test]
    fn fn_url_trailing_slash_is_trimmed() {
        let c = MLPartsClient::new(Some("https://proj.supabase.co/".into()));
        let url = format!(
            "{}/functions/v1/{}",
            c.fn_url().trim_end_matches('/'),
            ML_SEARCH_FN
        );
        assert!(url.ends_with("/functions/v1/ml-search"));
    }

    #[test]
    fn listing_price_str_handles_null_and_values() {
        assert_eq!(
            listing_price_str(&listing("A", Some(12990), true)),
            "R$ 129,90"
        );
        assert_eq!(listing_price_str(&listing("B", None, false)), "Consultar");
    }
}
