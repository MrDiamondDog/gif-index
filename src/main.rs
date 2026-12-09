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

    #[route("/app")]
    GifsPage,

    #[route("/:..segments")]
    PageNotFound { segments: Vec<String> },
}

fn main() {
    #[cfg(feature = "server")]
    dioxus::serve(|| async move {
        use crate::db::get_session;
        use crate::util::db::parse_cookies;
        use axum::response::IntoResponse;
        use axum::{extract::Request, middleware::Next};

        Ok(dioxus::server::router(App).layer(axum::middleware::from_fn(
            |request: Request, next: Next| async move {
                let path = request.uri().path();

                if path.starts_with("/app") {
                    let cookies = request.headers().get("Cookie");
                    match cookies {
                        Some(cookies) => {
                            let parsed = parse_cookies(cookies.to_str().unwrap().to_string());
                            if parsed.get("session").is_none() {
                                return (StatusCode::FOUND, [("Location", "/login")], ())
                                    .into_response();
                            }

                            let session =
                                parsed.get("session").unwrap().value_trimmed().to_string();
                            if get_session(session).unwrap().is_none() {
                                return (StatusCode::FOUND, [("Location", "/login")], ())
                                    .into_response();
                            }
                        }
                        None => {
                            return (StatusCode::FOUND, [("Location", "/login")], ())
                                .into_response()
                        }
                    }
                }

                next.run(request).await
            },
        )))
    });

    #[cfg(not(feature = "server"))]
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
