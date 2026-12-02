//! Official Detran deep links per UF (plan.md §5.3, T2-2, decision D7).
//!
//! There is **no public Detran API** (D7), so each deadline carries a
//! user-adjustable deep link to the official state Detran site. This module
//! is the source of truth for the UF → URL table: the UI prefill reads it,
//! and unit tests pin the table (plan §7 T2-2: "map of UFs → URLs in `core`,
//! with unit tests for the table").
//!
//! No network is involved: the table is static data. URLs follow the
//! official `https://www.detran.<uf>.gov.br` pattern used by every state
//! department (spot-checked live for RR, GO, AL on 2026-12-02); a few sites
//! are slow or geo-restricted, which does not change the canonical domain.

/// All 27 Brazilian UFs with their official Detran home page, sorted by UF.
///
/// Kept as a `&'static` slice so it can be iterated by pickers and tests
/// without allocation.
pub const DETRAN_URLS: &[(&str, &str)] = &[
    ("AC", "https://www.detran.ac.gov.br"),
    ("AL", "https://www.detran.al.gov.br"),
    ("AM", "https://www.detran.am.gov.br"),
    ("AP", "https://www.detran.ap.gov.br"),
    ("BA", "https://www.detran.ba.gov.br"),
    ("CE", "https://www.detran.ce.gov.br"),
    ("DF", "https://www.detran.df.gov.br"),
    ("ES", "https://www.detran.es.gov.br"),
    ("GO", "https://www.detran.go.gov.br"),
    ("MA", "https://www.detran.ma.gov.br"),
    ("MG", "https://www.detran.mg.gov.br"),
    ("MS", "https://www.detran.ms.gov.br"),
    ("MT", "https://www.detran.mt.gov.br"),
    ("PA", "https://www.detran.pa.gov.br"),
    ("PB", "https://www.detran.pb.gov.br"),
    ("PE", "https://www.detran.pe.gov.br"),
    ("PI", "https://www.detran.pi.gov.br"),
    ("PR", "https://www.detran.pr.gov.br"),
    ("RJ", "https://www.detran.rj.gov.br"),
    ("RN", "https://www.detran.rn.gov.br"),
    ("RO", "https://www.detran.ro.gov.br"),
    ("RR", "https://www.detran.rr.gov.br"),
    ("RS", "https://www.detran.rs.gov.br"),
    ("SC", "https://www.detran.sc.gov.br"),
    ("SE", "https://www.detran.se.gov.br"),
    ("SP", "https://www.detran.sp.gov.br"),
    ("TO", "https://www.detran.to.gov.br"),
];

/// Number of UFs covered by [`DETRAN_URLS`] (27 = 26 states + DF).
pub const UF_COUNT: usize = 27;

/// Official Detran URL for a UF code (`"SP"`, `"sp"`, `" sp "` all match).
///
/// Returns `None` for anything that is not one of the 27 UF codes — the
/// caller then leaves `deep_link` empty instead of guessing a wrong state
/// site. Matching is case-insensitive and trims whitespace; it never
/// panics (rules.md §3).
pub fn base_url(uf: &str) -> Option<&'static str> {
    let needle = uf.trim().to_ascii_uppercase();
    if needle.len() != 2 {
        return None;
    }
    DETRAN_URLS
        .iter()
        .find(|(code, _)| *code == needle)
        .map(|(_, url)| *url)
}

/// Whether `uf` is a known Brazilian UF code (see [`base_url`]).
pub fn is_valid_uf(uf: &str) -> bool {
    base_url(uf).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_covers_all_27_uf_codes() {
        assert_eq!(DETRAN_URLS.len(), UF_COUNT);
        assert_eq!(DETRAN_URLS.len(), 27);
        let mut codes: Vec<&str> = DETRAN_URLS.iter().map(|(c, _)| *c).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 27, "UF codes must be unique");
    }

    #[test]
    fn table_is_sorted_by_uf() {
        for pair in DETRAN_URLS.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "expected sorted UF order: {} before {}",
                pair[0].0,
                pair[1].0
            );
        }
    }

    #[test]
    fn every_entry_is_a_well_formed_https_gov_br_url() {
        for (code, url) in DETRAN_URLS {
            assert_eq!(code.len(), 2, "UF code {code} must be 2 chars");
            assert_eq!(
                *code,
                code.to_ascii_uppercase(),
                "UF code {code} must be uppercase"
            );
            assert!(
                url.starts_with("https://www.detran."),
                "url for {code} must be the canonical Detran host: {url}"
            );
            assert!(
                url.ends_with(".gov.br"),
                "url for {code} must be a gov.br domain: {url}"
            );
        }
    }

    #[test]
    fn base_url_is_case_and_whitespace_insensitive() {
        for (code, url) in DETRAN_URLS {
            assert_eq!(base_url(code), Some(*url));
            let lower = code.to_ascii_lowercase();
            assert_eq!(base_url(&lower), Some(*url), "lowercase {lower}");
            let padded = format!("  {code}  ");
            assert_eq!(base_url(&padded), Some(*url), "padded {code}");
        }
    }

    #[test]
    fn base_url_rejects_unknown_and_malformed_input() {
        for bad in ["XX", "BR", "", "   ", "SPR", "São Paulo", "1A", "s&p"] {
            assert_eq!(base_url(bad), None, "input {bad:?} must not match");
        }
    }

    #[test]
    fn spot_checked_states_point_at_their_official_sites() {
        // Verified live 2026-12-02 (RR, GO, AL) + the well-known SP/RJ/MG ones.
        assert_eq!(base_url("SP"), Some("https://www.detran.sp.gov.br"));
        assert_eq!(base_url("RJ"), Some("https://www.detran.rj.gov.br"));
        assert_eq!(base_url("MG"), Some("https://www.detran.mg.gov.br"));
        assert_eq!(base_url("RR"), Some("https://www.detran.rr.gov.br"));
        assert_eq!(base_url("GO"), Some("https://www.detran.go.gov.br"));
        assert_eq!(base_url("AL"), Some("https://www.detran.al.gov.br"));
    }

    #[test]
    fn is_valid_uf_accepts_only_real_codes() {
        assert!(is_valid_uf("SP"));
        assert!(is_valid_uf("df"));
        assert!(!is_valid_uf("XX"));
        assert!(!is_valid_uf(""));
    }
}
