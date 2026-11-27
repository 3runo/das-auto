//! Password recovery functionality for the app
//! Adds "Forgot Password" flow to recover lost credentials

use crate::appstate::{AuthMode, supabase_url};
use crate::i18n;

#[component]
pub fn ForgotPasswordForm(
    email: Signal<String>,
    mut error: Signal<Option<String>>,
    mut info: Signal<Option<String>>,
    busy: Signal<bool>,
    on_success: EventHandler<()>,
) -> Element {
    let reset_email = move || {
        let email_val = email();
        let url = format!("https://{}/auth/v1/recover?email={}", supabase_url(), email_val);
        
        error.set(None);
        info.set(Some(i18n::FORGOT_PASSWORD_MSG.to_string()));
        
        if let Some(window) = web_sys::window() {
            let _ = window.open(&url, "_blank");
        }
    };

    rsx! {
        div { class: "card auth-card",
            h2 { i18n::FORGOT_PASSWORD_TITLE }
            
            label { class: "field-label", for: "recovery-email", i18n::ENTER_EMAIL_TO_RESET }
            input {
                id: "recovery-email",
                r#type: "email",
                class: "field",
                value: email,
                oninput: move |e| email.set(e.value()),
                placeholder: "voce@exemplo.com",
                autocomplete: "email",
            }
            
            if busy() {
                p { class: "hint", i18n::FORGOT_PASSWORD_LOADING }
            } else {
                button {
                    class: "primary",
                    onclick: move |_| reset_email(),
                    i18n::SEND_RESET_LINK
                }
            }
            
            if let Some(err) = error() {
                p { class: "error", {err} }
            }
            if let Some(info) = info() {
                p { class: "info", {info} }
            }
            
            // Link back to sign in screen
            button {
                class: "link",
                onclick: move |_| email.set(String::new()),
                i18n::BACK_TO_SIGN_IN
            }
        }
    }
}
