use axum::response::{IntoResponse, Response};
use dioxus::prelude::*;

#[cfg(feature = "server")]
use crate::db::*;

#[post("/api/login")]
pub async fn login(username: String, password: String) -> Result<Response> {
    let user = get_user(username.clone());

    match user {
        Ok(Some(user)) => match password_matches(username, password) {
            Ok(true) => {
                let session = get_or_create_session(user.id);
                match session {
                    Ok(session) => Ok((
                        StatusCode::OK,
                        [(
                            "Set-Cookie",
                            format!(
                                "session={}; Max-Age={}; HttpOnly; Secure; SameSite=Strict",
                                session.id,
                                (session.expires
                                    - time::UtcDateTime::now().unix_timestamp() * 1000)
                                    / 1000
                            )
                            .as_str(),
                        )],
                        (),
                    )
                        .into_response()),
                    Err(e) => Ok((
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Could not create session",
                    )
                        .into_response()),
                }
            }
            Ok(false) => {
                Ok((StatusCode::UNAUTHORIZED, "Incorrect username or password").into_response())
            }
            Err(e) => {
                Ok((StatusCode::INTERNAL_SERVER_ERROR, "Could not fetch user").into_response())
            }
        },
        Ok(None) => {
            Ok((StatusCode::UNAUTHORIZED, "Incorrect username or password").into_response())
        }
        Err(e) => Ok((StatusCode::INTERNAL_SERVER_ERROR, "Could not fetch user").into_response()),
    }
}

#[post("/api/signup")]
pub async fn signup(username: String, password: String) -> Result<bool> {
    todo!()
}
