//! Vehicle card component.

use dasauto_core::entities::Vehicle;
use dasauto_core::Uuid;
use dioxus::prelude::*;

use crate::i18n;
use crate::state::vehicle_name;

#[component]
pub fn VehicleCard(vehicle: Vehicle, on_remove: Callback<Uuid>) -> Element {
    let name = vehicle_name(&vehicle);
    let plate = vehicle.plate.clone();
    let uf = vehicle.state_uo.clone();
    let id = vehicle.id;
    rsx! {
        div { class: "card vehicle-card",
            h3 { {name} }
            p { class: "plate-badge", {format!("{plate} {uf}")} }
            button {
                class: "link danger",
                onclick: move |_| on_remove.call(id),
                {i18n::HOME_REMOVE}
            }
        }
    }
}
