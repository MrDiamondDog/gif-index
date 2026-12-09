use dioxus::prelude::*;

#[component]
pub fn Spinner() -> Element {
    rsx! { span { class: "w-4 h-4 border-[3px] border-primary border-b-primary-2 rounded-full inline-block box-border
    animate-spin [animation-duration:.75s] relative" }}
}
