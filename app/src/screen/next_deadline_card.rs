//! Plan §5.5 — "Next deadline" card: the most urgent active alert, or the
//! "Sem pendências" state.

use dasauto_core::alerts::Severity;
use dioxus::prelude::*;

use crate::i18n;

/// Plan §5.5 — "Next deadline" card: the most urgent active alert, or the
/// "Sem pendências" state.
#[component]
pub fn NextDeadlineCard(alert: Option<dasauto_core::alerts::Alert>) -> Element {
    let Some(alert) = alert else {
        return rsx! {
            div { class: "card home-next",
                h3 { {i18n::HOME_NEXT_DEADLINE} }
                p { class: "hint", {i18n::HOME_NO_PENDING} }
            }
        };
    };
    let days_text = if alert.days_left < 0 {
        format!("{} {}", i18n::ALT_OVERDUE_BY, alert.days_left.abs())
    } else if alert.days_left == 0 {
        i18n::ALT_DUE_TODAY.to_string()
    } else {
        format!("em {} {}", alert.days_left, i18n::ALT_DAYS)
    };
    let severity_class = match alert.severity {
        Severity::Expired => "severity expired",
        Severity::Critical => "severity critical",
        Severity::Upcoming => "severity upcoming",
    };
    rsx! {
        div { class: "card home-next",
            h3 { {i18n::HOME_NEXT_DEADLINE} }
            p { class: "home-next-label",
                span { class: "alert-severity {severity_class}",
                    {match alert.severity {
                        Severity::Expired => i18n::ALT_SEVERITY_EXPIRED,
                        Severity::Critical => i18n::ALT_SEVERITY_CRITICAL,
                        Severity::Upcoming => i18n::ALT_SEVERITY_UPCOMING,
                    }}
                }
                {alert.deadline.label}
            }
            p { class: "hint", {days_text} }
        }
    }
}
