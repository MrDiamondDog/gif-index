use dioxus::prelude::*;

use crate::components::primitive::*;

#[component]
pub fn Home() -> Element {
    rsx! {
        main { class: "absolute-center bg-surface border-1 border-primary rounded-lg p-2 min-w-[400px]",
            h2 { "Login" }
            Divider {}
            Input { label: "Username" }
            Input { label: "Password", inputtype: "password" }
            Divider {}
            div { class: "flex flex-row justify-end",
                Button { "Login" }
            }
        }
    }
}
