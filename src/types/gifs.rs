#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct GifType {
    pub id: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct GifsResponse {
    pub count: usize,
    pub gifs: Vec<GifType>,
}
