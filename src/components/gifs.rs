use dioxus::prelude::*;

use crate::assets::TRASH_ICON;
use crate::components::primitive::*;
use crate::types::gifs::*;

#[component]
pub fn Gif(gif: GifType, onchange: Callback<GifType>, ondelete: Callback) -> Element {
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

    let gif_id = gif.clone().id;
    let gif_tags = gif.clone().tags;
    let delete_tag = use_callback(move |tag: String| {
        let mut new_tags = gif_tags.clone();
        new_tags = new_tags
            .iter()
            .filter(|t| &&tag != t)
            .map(|t| (*t).clone())
            .collect::<Vec<_>>();
        onchange(GifType {
            id: gif_id.clone(),
            tags: new_tags,
        });
    });

    rsx! {
        div { class: "relative group/parent w-[300px] min-h-[200px]",
            img { class: "rounded-lg h-full", src: "/api/gifs/{gif.id}", loading: "lazy", width: 300 }

            div { class: "absolute top-0 right-0 mx-2 mt-3 opacity-0 group-hover/parent:opacity-100 transition-opacity bg-surface border-1 border-surface-1",
                class: "cursor-pointer p-2 rounded-full",
                onclick: move |_| ondelete(()),
                img { src: TRASH_ICON, width: 20 }
            }

            div { class: "absolute bottom-0 left-0 right-0 px-2 pt-5 pb-3 opacity-0 group-hover/parent:opacity-100 transition-opacity bg-linear-to-t from-black to-transparent",
                div {
                    class: "flex flex-row gap-1 flex-wrap items-center rounded-lg pb-2",
                    for tag in gif.tags {
                        div {
                           class: "px-3 py-1 rounded-full border-1 border-surface-1 bg-surface group/tag flex flex-row gap-2 items-center overflow-hidden w-fit",
                           p { class: "text-nowrap overflow-hidden text-ellipsis", {tag.clone()} }
                           div { class: "hidden group-hover/tag:block text-foreground-1 cursor-pointer", onclick: move |_| delete_tag.call(tag.to_string()), "x"}
                        }
                    }
                }
                Input { placeholder: "Add tags...", class: "w-full", inner_class: "w-full", value: tag_value(), onchange: move |v| tag_value.set(v), onenter: move |_| add_tag.call(()) }
            }
        }
    }
}
