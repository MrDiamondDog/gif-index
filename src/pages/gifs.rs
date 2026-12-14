use dioxus::prelude::*;
use futures::FutureExt;

use crate::api::gifs::*;
use crate::components::gifs::*;
use crate::components::primitive::*;
use crate::types::gifs::*;
use crate::util::api::ToStringForBody;

#[component]
pub fn GifsPage() -> Element {
    let mut gifs_list: Signal<Option<Vec<GifType>>> = use_signal(move || None);

    use_future(move || async move {
        gifs_list.set(Some(
            get_gifs()
                .then(|res| async move {
                    serde_json::from_str::<Vec<GifType>>(
                        res.unwrap().into_body().to_string().await.as_str(),
                    )
                    .unwrap()
                })
                .await,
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
                                    rsx! { Gif {
                                        gif: gif.clone(),
                                        onchange: move |newgif: GifType| async move {
                                            let mut list = gifs_list().unwrap_or(vec![]);
                                            list[i] = newgif.clone();
                                            gifs_list.set(Some(list));
                                            edit_gif(newgif).await;
                                        },
                                        ondelete: move |_| async move {
                                            let mut list = gifs_list().unwrap_or(vec![]);
                                            let gif = list.remove(i);
                                            gifs_list.set(Some(list));
                                            delete_gif(gif.id).await;
                                        }
                                    }}
                                })}
                            }
                            div { class: "flex flex-col gap-2",
                                {gifs_odd.map(move |(i, gif)| {
                                    rsx! { Gif {
                                        gif: gif.clone(),
                                        onchange: move |newgif: GifType| async move {
                                            let mut list = gifs_list().unwrap_or(vec![]);
                                            list[i] = newgif.clone();
                                            gifs_list.set(Some(list));
                                            edit_gif(newgif).await;
                                        },
                                        ondelete: move |_| async move {
                                            let mut list = gifs_list().unwrap_or(vec![]);
                                            let gif = list.remove(i);
                                            gifs_list.set(Some(list));
                                            delete_gif(gif.id).await;
                                        }
                                    }}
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
