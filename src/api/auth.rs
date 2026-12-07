use axum::response::IntoResponse;
use axum::response::Response;
use dioxus::prelude::*;

use crate::db::*;

#[post("/api/login")]
pub async fn login(username: String, password: String) -> Result<Response> {
    let Ok(user) = get_user(username.clone()) else {
        return Ok((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to get user with username {}", username.clone()),
        )
            .into_response());
    };

    match user {
        Some(user) => Ok((StatusCode::OK, [("Set-Cookie", "session=todo")], ()).into_response()),
        None => Ok((StatusCode::NOT_FOUND, "Incorrect username or password").into_response()),
    }
}

#[post("/api/signup")]
pub async fn signup(username: String, password: String) -> Result<bool> {
    todo!()
}
