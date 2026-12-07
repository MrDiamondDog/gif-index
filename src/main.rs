use dioxus::prelude::*;

#[cfg(feature = "server")]
pub mod api;
#[cfg(feature = "server")]
pub mod db;

pub mod assets;
pub mod components;
pub mod pages;
pub mod types;
pub mod util;

#[cfg(test)]
pub mod tests;

use crate::assets::*;

use crate::pages::gifs::GifsPage;
use crate::pages::home::Home;
use crate::pages::notfound::PageNotFound;

#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[route("/")]
    Home,

    #[route("/gifs")]
    GifsPage,

    #[route("/:..segments")]
    PageNotFound { segments: Vec<String> },
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        // document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        Router::<Route> {}
    }
}
