use dioxus::prelude::*;

use crate::components::primitive::*;
use crate::types::gifs::*;

#[component]
pub fn Gif(gif: GifType, onchange: Callback<GifType>) -> Element {
    let mut tag_value = use_signal(|| "".to_string());

    let gif_id = gif.clone().id;
    let gif_tags = gif.clone().tags;

    let add_tag = use_callback(move |_| {
        let mut new_tags = gif_tags.clone();
        new_tags.push(tag_value.read().to_string());
        tag_value.set("".to_string());
        onchange(GifType {
            id: gif_id.clone(),
            tags: new_tags,
        });
    });

    rsx! {
        div { class: "relative group w-[300px] min-h-[200px]",
            img { class: "rounded-lg h-full", src: "/api/gifs/{gif.id}", loading: "lazy", width: 300 }

            div { class: "absolute bottom-0 left-0 right-0 px-2 pt-5 pb-3 opacity-0 group-hover:opacity-100 transition-opacity",
                class: "flex flex-row gap-1 flex-wrap items-center bg-linear-to-t from-black to-transparent rounded-lg",
                {gif.clone().tags.iter().map(|tag| rsx! { p { class: "px-2 py-1 rounded-full border-1 border-surface-1 bg-surface text-nowrap", {tag.clone()} } })}
                Input { placeholder: "Add tags...", value: tag_value(), onchange: move |v| tag_value.set(v), onenter: move |_| add_tag.call(()) }
            }
        }
    }
}
