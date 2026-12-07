use dioxus::prelude::*;

#[derive(Clone, Props, PartialEq)]
pub struct InputProps {
    value: Option<String>,
    onchange: Option<Callback<String>>,
    onenter: Option<Callback>,
    placeholder: Option<String>,
    label: Option<String>,
    inputtype: Option<String>,
    name: Option<String>,
    #[props(default)]
    required: bool,
    #[props(default)]
    multiline: bool,
}

#[component]
pub fn Input(props: InputProps) -> Element {
    let class = "bg-surface-1 px-2 py-1 rounded-lg border-2 border-surface-2 focus:border-primary outline-none w-full";
    rsx! {
        div { class: if !props.label.clone().is_none() { "flex flex-col gap-1" },
            if !props.label.is_none() { p { {props.label.clone().unwrap()} } }

            if !props.multiline {
                input {
                    value: props.value,
                    oninput: move |e| { props.onchange.unwrap_or_default()(e.value()) },
                    onkeydown: move |e| { if e.key() == Key::Enter { props.onenter.unwrap_or_default()(()) }},
                    placeholder: props.placeholder,
                    type: props.inputtype,
                    name: props.name,
                    required: props.required,
                    class: class
                }
             } else {
                textarea {
                    value: props.value,
                    onchange: move |e| { props.onchange.unwrap_or_default()(e.value()) },
                    placeholder: props.placeholder,
                    name: props.name,
                    required: props.required,
                    class: class
                }
            }
        }
    }
}
