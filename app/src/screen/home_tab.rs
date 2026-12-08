//! Home tab (T2-1): Next-deadline card, Spending card, vehicle list, and
//! an "Add vehicle" button.
//!
//! The sub-components live in their own modules under `app/src/screen/`.

use dasauto_core::alerts::most_urgent;
use dasauto_core::entities::{Expense, Vehicle};
use dasauto_core::Uuid;
use dioxus::prelude::*;

use crate::i18n;
use crate::screen::next_deadline_card::NextDeadlineCard;
use crate::screen::spending_card::SpendingCard;
use crate::screen::vehicle_card::VehicleCard;

/// The Home tab (T2-1): Next-deadline card, Spending card, vehicle list, and
/// an "Add vehicle" button.
#[allow(non_snake_case)]
pub fn HomeTab(
    vehicles: &Signal<Vec<Vehicle>>,
    expenses: &Signal<Vec<Expense>>,
    alerts: &[dasauto_core::alerts::Alert],
    on_add: Callback<()>,
    on_remove: Callback<Uuid>,
) -> Element {
    if vehicles().is_empty() {
        rsx! {
            div { class: "card empty",
                h2 { {i18n::HOME_EMPTY_TITLE} }
                p { {i18n::HOME_EMPTY_TEXT} }
                button { class: "primary", onclick: move |_| on_add.call(()), {i18n::HOME_ADD} }
            }
        }
    } else {
        rsx! {
            section {
                NextDeadlineCard { alert: most_urgent(alerts).cloned() }
                SpendingCard { expenses: *expenses }
                h2 { {i18n::HOME_VEHICLES} }
                for v in vehicles().iter() {
                    VehicleCard { vehicle: v.clone(), on_remove: on_remove }
                }
                button { class: "link", onclick: move |_| on_add.call(()), {i18n::HOME_ADD} }
            }
        }
    }
}
