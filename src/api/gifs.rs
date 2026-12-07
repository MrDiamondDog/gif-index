use dioxus::fullstack::*;
use dioxus::prelude::*;

#[cfg(feature = "server")]
use crate::db;
use crate::types::gifs::*;

pub async fn get_gifs() -> Result<GifsResponse> {
    todo!()
}
