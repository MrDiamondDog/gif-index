use axum::response::{IntoResponse, Response};
use dioxus::prelude::*;

#[cfg(feature = "server")]
use crate::db::*;
#[cfg(feature = "server")]
use crate::{
    types::users::UserInsert,
    util::db::{get_session_cookie, hash_password},
};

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
                        [("Set-Cookie", get_session_cookie(session))],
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
pub async fn signup(username: String, password: String) -> Result<Response> {
    if username.len() < 3 || username.len() > 16 {
        return Ok((
            StatusCode::BAD_REQUEST,
            "Username must be 3-16 characters long",
        )
            .into_response());
    }

    if password.len() < 8 || password.len() > 32 {
        return Ok((
            StatusCode::BAD_REQUEST,
            "Password must be 8-32 characters long",
        )
            .into_response());
    }

    if get_user(username.clone()).unwrap().is_some() {
        return Ok((
            StatusCode::BAD_REQUEST,
            "A user with that username already exists. Did you mean to login?",
        )
            .into_response());
    }

    let new_user = create_user(UserInsert { username, password });

    match new_user {
        Ok(user) => match get_or_create_session(user.id) {
            Ok(session) => Ok((
                StatusCode::OK,
                [("Set-Cookie", get_session_cookie(session))],
                (),
            )
                .into_response()),
            Err(e) => Ok((
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not create session",
            )
                .into_response()),
        },
        Err(e) => Ok((StatusCode::INTERNAL_SERVER_ERROR, "Could not create user").into_response()),
    }
}
