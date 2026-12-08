//! Profile tab component.

use dasauto_core::session::Profile;
use dioxus::prelude::*;

use crate::i18n;

pub fn profile_tab(
    profile: &dioxus::prelude::Signal<Option<Profile>>,
    on_logout: Callback<()>,
) -> Element {
    let email = profile
        .as_ref()
        .map(|p| p.email.clone())
        .unwrap_or_default();
    rsx! {
        div { class: "card",
            h2 { {i18n::TAB_PROFILE} }
            p { class: "hint", {email} }
            button { class: "danger", onclick: move |_| on_logout.call(()), {i18n::HOME_LOGOUT} }
        }
    }
}
