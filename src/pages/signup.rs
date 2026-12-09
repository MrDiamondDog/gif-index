use dioxus::prelude::*;

use crate::{api::auth::signup, components::primitive::*, util::api::*};

#[component]
pub fn SignupPage() -> Element {
    let mut username = use_signal(|| "".to_string());
    let mut password = use_signal(|| "".to_string());
    let mut confirm_password = use_signal(|| "".to_string());
    let mut error = use_signal(|| "".to_string());
    let mut loading = use_signal(|| false);

    let nav = navigator();

    let on_signup = move |_| async move {
        loading.set(true);
        error.set("".to_string());
        if password() != confirm_password() {
            error.set("Passwords do not match.".to_string());
            loading.set(false);
            return;
        }
        if username().len() < 8 || username().len() > 32 {
            error.set("Username must be 3-16 characters long".to_string());
            loading.set(false);
            return;
        }
        if password().len() < 8 || password().len() > 32 {
            error.set("Password must be 8-32 characters long".to_string());
            loading.set(false);
            return;
        }
        match signup(username(), password()).await {
            Ok(res) => match res.status() {
                StatusCode::OK => {
                    nav.push("/app");
                    loading.set(false);
                }
                StatusCode::BAD_REQUEST | StatusCode::INTERNAL_SERVER_ERROR => {
                    error.set(res.into_body().to_string().await);
                    loading.set(false);
                }
                _ => (),
            },
            Err(e) => {
                loading.set(false);
                error.set(e.to_string())
            }
        };
    };

    rsx! {
        main { class: "absolute-center bg-surface border-1 border-surface-1 rounded-lg p-3 min-w-[400px]",
            h2 { "Sign Up" }
            Divider {}
            Input { label: "Username", value: username(), onchange: move |v| username.set(v) }
            Input { label: "Password", inputtype: "password", value: password(), onchange: move |v| password.set(v) }
            Input { label: "Confirm Password", inputtype: "password", value: confirm_password(), onchange: move |v| confirm_password.set(v) }
            Divider {}
            div { class: "flex flex-row justify-end",
                Button { onclick: on_signup, loading: loading(), "Sign Up" }
            }
            if error() != "" {
                p { class: "text-danger", {error()}}
            }
            Link { to: "/login", class: "mt-2", "Already have an account?" }
        }
    }
}
