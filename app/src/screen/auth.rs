//! Login / signup screen (T1-3) — pure view layer.
//!
//! Email + password via GoTrue, plus the Google button (PKCE — gated on
//! project configuration). All submission logic lives in
//! `actions::submit_auth` / `actions::start_google_auth` /
//! `actions::switch_auth_mode_forced`.

use dioxus::prelude::*;

use crate::i18n;
use crate::state::AuthMode;

#[component]
pub fn AuthScreen(
    mode: dioxus::prelude::Signal<AuthMode>,
    mut email: dioxus::prelude::Signal<String>,
    mut password: dioxus::prelude::Signal<String>,
    busy: dioxus::prelude::Signal<bool>,
    error: dioxus::prelude::Signal<Option<String>>,
    info: dioxus::prelude::Signal<Option<String>>,
    on_submit: Callback<()>,
    on_switch: Callback<AuthMode, ()>,
    on_google: Callback<()>,
) -> Element {
    let is_signin = mode() == AuthMode::SignIn;
    rsx! {
        div { class: "card auth-card",
            h2 { if is_signin { {i18n::AUTH_SIGNIN_TITLE} } else { {i18n::AUTH_SIGNUP_TITLE} } }
            form {
                onsubmit: move |e| {
                    e.prevent_default();
                    on_submit.call(());
                },
                label { class: "field-label", for: "email", {i18n::AUTH_EMAIL} }
                input {
                    id: "email",
                    r#type: "email",
                    class: "field",
                    value: email,
                    oninput: move |e| email.set(e.value()),
                    autocomplete: "email",
                    placeholder: "voce@exemplo.com",
                }
                label { class: "field-label", for: "password", {i18n::AUTH_PASSWORD} }
                input {
                    id: "password",
                    r#type: "password",
                    class: "field",
                    value: password,
                    oninput: move |e| password.set(e.value()),
                    autocomplete: if is_signin { "current-password" } else { "new-password" },
                }

                if busy() {
                    p { class: "hint", {i18n::AUTH_LOADING} }
                } else {
                    button {
                        class: "primary",
                        {if is_signin { {i18n::AUTH_SIGNIN_TITLE} } else { {i18n::AUTH_SIGNUP_TITLE} } }
                    }
                }

                div { class: "divider", {i18n::AUTH_OR} }
                button {
                    class: "google",
                    disabled: busy(),
                    onclick: move |_| on_google.call(()),
                    if busy() { {i18n::AUTH_GOOGLE_LOADING} } else { {i18n::AUTH_GOOGLE} }
                }
            }

            if let Some(err) = error() {
                p { class: "error", {err} }
            }
            if let Some(msg) = info() {
                p { class: "hint", {msg} }
            }

            div {
                class: "flex align-center gap-3 p-4",
                button {
                    class: "link",
                    onclick: move |_| on_switch.call(AuthMode::SignIn),
                    {i18n::AUTH_FORGOT_PASSWORD}
                }
                button {
                    class: "link",
                    onclick: move |_| {
                        on_switch.call(if is_signin { AuthMode::SignUp } else { AuthMode::SignIn });
                    },
                    {if is_signin { {i18n::AUTH_SWITCH_TO_SIGNUP} } else { {i18n::AUTH_SWITCH_TO_SIGNIN} } }
                }
            }
        }
    }
}
