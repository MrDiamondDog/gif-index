use dioxus::prelude::*;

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
use crate::pages::login::LoginPage;
use crate::pages::notfound::PageNotFound;
use crate::pages::signup::SignupPage;

#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[route("/signup")]
    SignupPage,

    #[route("/login")]
    LoginPage,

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
