use std::fs;

use axum::response::IntoResponse;
use axum::response::Response;
use dioxus::fullstack::*;
use dioxus::prelude::*;

#[cfg(feature = "server")]
use crate::db;
use crate::types::gifs::DiscordGif;
use crate::types::gifs::GifType;
#[cfg(feature = "server")]
use crate::util::api::check_session;
#[cfg(feature = "server")]
use crate::util::gifs::import_gif;
#[cfg(feature = "server")]
use crate::util::gifs::GifImportError;
use serde_json::json;

#[get("/api/gifs", cookie: TypedHeader<Cookie>)]
pub async fn get_gifs() -> Result<Response> {
    match check_session(cookie.0) {
        Some(_user) => (),
        None => return Ok((StatusCode::UNAUTHORIZED, "Not authenticated").into_response()),
    };

    match crate::db::get_gifs() {
        Ok(gifs) => Ok((StatusCode::OK, serde_json::to_string(&gifs).unwrap()).into_response()),
        Err(e) => Ok((StatusCode::INTERNAL_SERVER_ERROR, ()).into_response()),
    }
}

#[get("/api/gifs/:id", cookie: TypedHeader<Cookie>)]
pub async fn get_gif(id: String) -> Result<Response> {
    // match check_session(cookie.0) {
    //     Some(_user) => (),
    //     None => return Ok((StatusCode::UNAUTHORIZED, "Not authenticated").into_response()),
    // };

    if !fs::exists(format!("data/gifs/{}.gif", id)).unwrap() {
        return Ok((StatusCode::NOT_FOUND, "Could not find gif").into_response());
    }

    match crate::db::get_gif(id.clone()) {
        Ok(gif) => Ok((
            StatusCode::OK,
            [("Content-Type", "image/gif")],
            fs::read(format!("data/gifs/{}.gif", id)).unwrap(),
        )
            .into_response()),
        Err(e) => Ok((StatusCode::INTERNAL_SERVER_ERROR, ()).into_response()),
    }
}

#[post("/api/gifs/import", cookie: TypedHeader<Cookie>)]
pub async fn import_gifs(discord_gifs: Vec<DiscordGif>) -> Result<Response> {
    match check_session(cookie.0) {
        Some(_user) => (),
        None => return Ok((StatusCode::UNAUTHORIZED, "Not authenticated").into_response()),
    };

    let mut gifs: Vec<GifType> = Vec::new();
    let total = discord_gifs.len();
    let mut already_exists = 0;
    let mut deleted = 0;
    let mut failed = 0;

    let mut i = 0;
    for gif in discord_gifs {
        println!("Progress: {}/{} ({}%)", i + 1, total, i / total * 100);
        match import_gif(gif).await {
            Ok(new_gif) => gifs.push(new_gif),
            Err(GifImportError::AlreadyExists) => already_exists += 1,
            Err(GifImportError::Deleted) => deleted += 1,
            Err(GifImportError::InvalidUrl) => failed += 1,
            Err(GifImportError::CouldNotConvert(e)) => {
                debug!("Could not convert: {}", e);
                failed += 1;
            }
        }
        i += 1;
    }

    Ok((
        StatusCode::OK,
        serde_json::to_string(&json!({
            "total": total,
            "already_exists": already_exists,
            "failed": failed,
            "deleted": deleted,
            "gifs": gifs
        }))
        .unwrap(),
    )
        .into_response())
}

#[post("/api/gifs", cookie: TypedHeader<Cookie>)]
pub async fn edit_gif(new_gif: GifType) -> Result<Response> {
    match check_session(cookie.0) {
        Some(_user) => (),
        None => return Ok((StatusCode::UNAUTHORIZED, "Not authenticated").into_response()),
    };

    let edited_gif = match crate::db::edit_gif(new_gif) {
        Ok(gif) => gif,
        Err(e) => {
            return Ok((
                StatusCode::BAD_REQUEST,
                format!("Something went wrong: {}", e),
            )
                .into_response())
        }
    };

    Ok((StatusCode::OK, serde_json::to_string(&edited_gif).unwrap()).into_response())
}

#[delete("/api/gifs/:id", cookie: TypedHeader<Cookie>)]
pub async fn delete_gif(id: String) -> Result<Response> {
    match check_session(cookie.0) {
        Some(_user) => (),
        None => return Ok((StatusCode::UNAUTHORIZED, "Not authenticated").into_response()),
    };

    match crate::db::delete_gif(id) {
        Ok(_) => Ok((StatusCode::OK, ()).into_response()),
        Err(e) => Ok((
            StatusCode::BAD_REQUEST,
            format!("Something went wrong: {}", e),
        )
            .into_response()),
    }
}
