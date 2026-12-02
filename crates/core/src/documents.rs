//! Document validity chips (plan.md §5.3, T2-2).
//!
//! Pure functions with an injected `today` (rules.md §2 — no clock reads in
//! `core`, deterministic tests). The Documents screen renders one chip per
//! document:
//!
//! | condition                    | chip            |
//! |------------------------------|-----------------|
//! | `valid_until < today`        | `Vencido`       |
//! | `valid_until ≤ today + 30d`  | `Expira em breve` |
//! | `valid_until > today + 30d`  | `Válido`        |
//! | `valid_until = None`         | *(no chip)*     |
//!
//! The ±1 day boundaries are pinned by tests (T2-2 acceptance: "chip states
//! correct at ±1 day boundaries").

use chrono::NaiveDate;

/// Days ahead (inclusive) at which a document switches from `Válido` to
/// `Expira em breve` (plan §5.3).
pub const EXPIRY_WARNING_DAYS: i64 = 30;

/// Validity chip for a document. Ordered most → least severe so `Ord` matches
/// display priority (expired first).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DocStatus {
    /// `valid_until < today` — the document is expired.
    Expired,
    /// Due today or within [`EXPIRY_WARNING_DAYS`].
    ExpiringSoon,
    /// Valid beyond the warning window.
    Valid,
}

/// Status chip for a document at `today`, or `None` when it carries no
/// `valid_until` (plan §5.3: "Documents without `valid_until` show no chip").
pub fn doc_status(valid_until: Option<NaiveDate>, today: NaiveDate) -> Option<DocStatus> {
    let until = valid_until?;
    if until < today {
        Some(DocStatus::Expired)
    } else if until.signed_duration_since(today).num_days() <= EXPIRY_WARNING_DAYS {
        Some(DocStatus::ExpiringSoon)
    } else {
        Some(DocStatus::Valid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn no_valid_until_means_no_chip() {
        assert_eq!(doc_status(None, day(2026, 12, 1)), None);
    }

    #[test]
    fn expired_is_one_day_past_due() {
        // valid_until = today - 1 → Vencido (boundary, plan §5.3 "< today").
        assert_eq!(
            doc_status(Some(day(2026, 11, 30)), day(2026, 12, 1)),
            Some(DocStatus::Expired)
        );
        // valid_until = today → NOT expired (boundary +1).
        assert_eq!(
            doc_status(Some(day(2026, 12, 1)), day(2026, 12, 1)),
            Some(DocStatus::ExpiringSoon)
        );
    }

    #[test]
    fn warning_window_is_today_through_thirty_days() {
        // exactly 30 days ahead → ExpiringSoon (boundary, inclusive).
        assert_eq!(
            doc_status(Some(day(2026, 12, 31)), day(2026, 12, 1)),
            Some(DocStatus::ExpiringSoon)
        );
        // 31 days ahead → Válido (boundary +1).
        assert_eq!(
            doc_status(Some(day(2027, 1, 1)), day(2026, 12, 1)),
            Some(DocStatus::Valid)
        );
        // far future stays valid.
        assert_eq!(
            doc_status(Some(day(2027, 6, 1)), day(2026, 12, 1)),
            Some(DocStatus::Valid)
        );
    }

    #[test]
    fn status_orders_most_severe_first() {
        assert!(DocStatus::Expired < DocStatus::ExpiringSoon);
        assert!(DocStatus::ExpiringSoon < DocStatus::Valid);
    }

    #[test]
    fn leap_day_is_handled() {
        // 2028-02-29 is a leap day; 30 days before it is 2028-01-30.
        assert_eq!(
            doc_status(Some(day(2028, 2, 29)), day(2028, 1, 30)),
            Some(DocStatus::ExpiringSoon)
        );
        assert_eq!(
            doc_status(Some(day(2028, 2, 29)), day(2028, 1, 29)),
            Some(DocStatus::Valid)
        );
    }

    #[test]
    fn year_boundary_counts_calendar_days() {
        // 31/12 → 01/01 is 1 day: still inside the warning window.
        assert_eq!(
            doc_status(Some(day(2026, 12, 31)), day(2026, 12, 30)),
            Some(DocStatus::ExpiringSoon)
        );
        assert_eq!(
            doc_status(Some(day(2027, 1, 31)), day(2026, 12, 31)),
            Some(DocStatus::Valid)
        );
    }
}
