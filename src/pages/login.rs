use dioxus::prelude::*;

use crate::{api::auth::login, components::primitive::*, util::api::*};

#[component]
pub fn LoginPage() -> Element {
    let mut username = use_signal(|| "".to_string());
    let mut password = use_signal(|| "".to_string());
    let mut error = use_signal(|| "".to_string());
    let mut loading = use_signal(|| false);

    let nav = navigator();

    let on_login = move |_| async move {
        loading.set(true);
        error.set("".to_string());
        match login(username(), password()).await {
            Ok(res) => match res.status() {
                StatusCode::OK => {
                    nav.push("/app");
                    loading.set(false);
                }
                StatusCode::UNAUTHORIZED | StatusCode::INTERNAL_SERVER_ERROR => {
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
            h2 { "Login" }
            Divider {}
            Input { label: "Username", value: username(), onchange: move |v| username.set(v) }
            Input { label: "Password", inputtype: "password", value: password(), onchange: move |v| password.set(v) }
            Divider {}
            div { class: "flex flex-row justify-end",
                Button { onclick: on_login, loading: loading(), "Login" }
            }
            if error() != "" {
                p { class: "text-danger", {error()}}
            }
            Link { to: "/signup", class: "mt-2", "Don't have an account?" }
        }
    }
}
