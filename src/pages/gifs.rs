use dioxus::prelude::*;

use crate::api::gifs::*;
use crate::components::gifs::*;
use crate::components::primitive::*;
use crate::types::gifs::*;

#[component]
pub fn GifsPage() -> Element {
    let mut gifs_list: Signal<Option<Vec<GifType>>> = use_signal(move || None);

    use_future(move || async move {
        gifs_list.set(Some(
            get_gifs()
                .await
                .and_then(|res| Ok(res.gifs))
                .unwrap_or(vec![]),
        ))
    });

    rsx! {
        main { class: "absolute top-0 bottom-0 left-1/2 -translate-x-1/2 h-screen overflow-y-scroll p-2",
            h1 { "Gif Index" }
            Input { placeholder: "Search..." }

            Divider {}

            match gifs_list() {
                Some(gifs) => {
                    let gifs_even = gifs.iter().enumerate().filter(|(i, _)| i % 2 == 0);
                    let gifs_odd = gifs.iter().enumerate().filter(|(i, _)| i % 2 != 0);
                    rsx! {
                        div { class: "flex flex-row gap-2",
                            div { class: "flex flex-col gap-2",
                                {gifs_even.map(move |(i, gif)| {
                                    rsx! { Gif { gif: gif.clone(), onchange: move |newgif| {
                                        let mut list = gifs_list().unwrap_or(vec![]);
                                        list[i] = newgif;
                                        gifs_list.set(Some(list));
                                    } }}
                                })}
                            }
                            div { class: "flex flex-col gap-2",
                                {gifs_odd.map(move |(i, gif)| {
                                    rsx! { Gif { gif: gif.clone(), onchange: move |newgif| {
                                        let mut list = gifs_list().unwrap_or(vec![]);
                                        list[i] = newgif;
                                        gifs_list.set(Some(list));
                                    } }}
                                })}
                            }
                        }
                    }
                }
                None => rsx! { "Loading..." }
            }
        }
    }
}
