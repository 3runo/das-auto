//! Deadline alert engine (plan.md §4 "Deadline semantics", §5.3, T2-2).
//!
//! Pure functions: `now` is always a parameter, never read from the clock
//! (rules.md §2 — deterministic, fully unit-tested). The engine turns the
//! user's known deadlines (IPVA, licenciamento, seguro…) into display-ready
//! alerts with a severity, and answers the two questions the Home screen
//! asks: "how many need attention?" and "which one is most urgent?".
//!
//! Semantics (plan.md §4):
//! - an alert exists for each *active* deadline where `due_on - now <= 30d`;
//! - severity: `Expired` (due_on < today), `Critical` (<= 7 days),
//!   `Upcoming` (<= 30 days);
//! - the Home badge counts `expired + critical` across the user's vehicles;
//! - `paid` deadlines are silenced (§5.3 "Pagar/Pago" toggle) and
//!   soft-deleted rows (`deleted_at`) never alert.

use chrono::NaiveDate;

use crate::entities::Deadline;

/// Deadlines further out than this never raise an alert (plan §4).
pub const ALERT_WINDOW_DAYS: i64 = 30;
/// `Critical` covers this many days ahead (inclusive); beyond it, `Upcoming`.
pub const CRITICAL_WINDOW_DAYS: i64 = 7;

/// How urgent an alert is. Ordered most → least severe so `Ord` matches
/// display priority (expired first, then critical, then upcoming).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// `due_on < today` — already past due.
    Expired,
    /// Due today or within [`CRITICAL_WINDOW_DAYS`].
    Critical,
    /// Due within [`ALERT_WINDOW_DAYS`], beyond the critical window.
    Upcoming,
}

/// One deadline raised as an alert, with everything the row needs to render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    pub deadline: Deadline,
    pub severity: Severity,
    /// Whole days from `now` to `due_on`; negative when overdue.
    pub days_left: i64,
}

/// Severity of a single deadline at `now`, or `None` when it falls outside
/// the alert window (more than [`ALERT_WINDOW_DAYS`] ahead).
///
/// Paid and soft-deleted deadlines are never severities — they are silenced.
pub fn severity_of(deadline: &Deadline, now: NaiveDate) -> Option<Severity> {
    if deadline.paid || deadline.deleted_at.is_some() {
        return None;
    }
    let days_left = deadline.due_on.signed_duration_since(now).num_days();
    if days_left < 0 {
        Some(Severity::Expired)
    } else if days_left <= CRITICAL_WINDOW_DAYS {
        Some(Severity::Critical)
    } else if days_left <= ALERT_WINDOW_DAYS {
        Some(Severity::Upcoming)
    } else {
        None
    }
}

/// All alerts for `deadlines` at `now`, sorted most-urgent first:
/// severity (Expired → Critical → Upcoming), then soonest due date.
pub fn evaluate(deadlines: &[Deadline], now: NaiveDate) -> Vec<Alert> {
    let mut alerts: Vec<Alert> = deadlines
        .iter()
        .filter_map(|d| {
            let severity = severity_of(d, now)?;
            let days_left = d.due_on.signed_duration_since(now).num_days();
            Some(Alert {
                deadline: d.clone(),
                severity,
                days_left,
            })
        })
        .collect();
    alerts.sort_by(|a, b| {
        a.severity
            .cmp(&b.severity)
            .then_with(|| a.deadline.due_on.cmp(&b.deadline.due_on))
            .then_with(|| a.deadline.id.cmp(&b.deadline.id))
    });
    alerts
}

/// The Home badge count: `expired + critical` alerts (plan §4).
pub fn badge_count(alerts: &[Alert]) -> usize {
    alerts
        .iter()
        .filter(|a| a.severity <= Severity::Critical)
        .count()
}

/// The most urgent active alert (the Home "next deadline" card), if any.
pub fn most_urgent(alerts: &[Alert]) -> Option<&Alert> {
    alerts.first()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::DeadlineKind;
    use crate::{Utc, Uuid};

    fn deadline(due: &str, paid: bool, deleted: bool) -> Deadline {
        Deadline {
            id: Uuid::new_v4(),
            vehicle_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            kind: DeadlineKind::Ipva,
            label: "IPVA 2026".into(),
            due_on: NaiveDate::parse_from_str(due, "%Y-%m-%d").unwrap(),
            paid,
            deep_link: None,
            deleted_at: deleted.then(Utc::now),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    // ── severity boundaries (±1 day, plan §4/§5.3) ──────────────────────

    #[test]
    fn expired_is_one_day_past_due() {
        let d = deadline("2026-11-30", false, false);
        assert_eq!(severity_of(&d, day(2026, 12, 1)), Some(Severity::Expired));
        // due today is NOT expired
        assert_eq!(severity_of(&d, day(2026, 11, 30)), Some(Severity::Critical));
    }

    #[test]
    fn critical_window_is_today_through_seven_days() {
        let d = deadline("2026-12-08", false, false);
        // 7 days ahead → critical (boundary, inclusive)
        assert_eq!(severity_of(&d, day(2026, 12, 1)), Some(Severity::Critical));
        // 6 days ahead → critical
        assert_eq!(severity_of(&d, day(2026, 12, 2)), Some(Severity::Critical));
        // 8 days ahead → upcoming (boundary +1)
        assert_eq!(severity_of(&d, day(2026, 11, 30)), Some(Severity::Upcoming));
    }

    #[test]
    fn upcoming_window_is_up_to_thirty_days_then_silent() {
        let d = deadline("2026-12-31", false, false);
        // exactly 30 days → upcoming (boundary, inclusive)
        assert_eq!(severity_of(&d, day(2026, 12, 1)), Some(Severity::Upcoming));
        // 31 days → outside the window, no alert
        assert_eq!(severity_of(&d, day(2026, 11, 30)), None);
    }

    // ── silencing ───────────────────────────────────────────────────────

    #[test]
    fn paid_deadline_is_silenced_at_every_severity() {
        for due in ["2026-11-01", "2026-12-05", "2026-12-31"] {
            let d = deadline(due, true, false);
            assert_eq!(severity_of(&d, day(2026, 12, 1)), None, "paid {due}");
        }
    }

    #[test]
    fn soft_deleted_deadline_never_alerts() {
        let d = deadline("2026-12-02", false, true);
        assert_eq!(severity_of(&d, day(2026, 12, 1)), None);
    }

    // ── evaluate: sorting, badge, most urgent ───────────────────────────

    #[test]
    fn evaluate_sorts_expired_then_critical_then_upcoming_by_date() {
        let upcoming = deadline("2026-12-20", false, false);
        let critical_later = deadline("2026-12-08", false, false);
        let critical_sooner = deadline("2026-12-03", false, false);
        let expired = deadline("2026-10-05", false, false);
        let paid = deadline("2026-12-02", true, false);
        let far = deadline("2027-06-01", false, false);

        let alerts = evaluate(
            &[
                upcoming,
                critical_later,
                expired,
                paid,
                far,
                critical_sooner,
            ],
            day(2026, 12, 1),
        );
        // All non-silenced, in priority order; paid + far-future absent.
        assert_eq!(alerts.len(), 4);
        assert_eq!(alerts[0].severity, Severity::Expired);
        assert_eq!(alerts[1].severity, Severity::Critical);
        assert_eq!(alerts[2].severity, Severity::Critical);
        assert_eq!(alerts[3].severity, Severity::Upcoming);
        assert_eq!(alerts[0].days_left, -57);
        assert_eq!(alerts[1].deadline.due_on, day(2026, 12, 3));
        assert_eq!(alerts[2].deadline.due_on, day(2026, 12, 8));
        assert_eq!(alerts[3].deadline.due_on, day(2026, 12, 20));
    }

    #[test]
    fn evaluate_on_empty_list_is_empty() {
        assert!(evaluate(&[], day(2026, 12, 1)).is_empty());
        assert_eq!(badge_count(&[]), 0);
        assert!(most_urgent(&[]).is_none());
    }

    #[test]
    fn badge_counts_expired_and_critical_only() {
        let alerts = evaluate(
            &[
                deadline("2026-11-01", false, false), // expired
                deadline("2026-12-05", false, false), // critical
                deadline("2026-12-25", false, false), // upcoming
                deadline("2026-12-06", true, false),  // paid: silent
            ],
            day(2026, 12, 1),
        );
        assert_eq!(badge_count(&alerts), 2);
        assert_eq!(
            most_urgent(&alerts).map(|a| a.severity),
            Some(Severity::Expired)
        );
    }

    #[test]
    fn multiple_vehicles_are_evaluated_together() {
        // The engine takes a flat slice; the caller concatenates vehicles.
        let mut a = deadline("2026-12-02", false, false);
        let mut b = deadline("2026-12-02", false, false);
        a.label = "IPVA A".into();
        b.label = "IPVA B".into();
        let alerts = evaluate(&[a, b], day(2026, 12, 1));
        assert_eq!(alerts.len(), 2);
        assert_eq!(badge_count(&alerts), 2);
    }

    #[test]
    fn evaluate_is_deterministic_for_equal_rows() {
        // Same deadline ids/dates → same order every call (stable sort key
        // includes the id as the final tie-break).
        let d = deadline("2026-12-02", false, false);
        let first = evaluate(std::slice::from_ref(&d), day(2026, 12, 1));
        let second = evaluate(std::slice::from_ref(&d), day(2026, 12, 1));
        assert_eq!(first, second);
    }

    #[test]
    fn days_left_is_signed_whole_days() {
        let d = deadline("2026-12-11", false, false);
        let alerts = evaluate(std::slice::from_ref(&d), day(2026, 12, 1));
        assert_eq!(alerts[0].days_left, 10);
        let d = deadline("2026-11-21", false, false);
        let alerts = evaluate(std::slice::from_ref(&d), day(2026, 12, 1));
        assert_eq!(alerts[0].days_left, -10);
    }
}
