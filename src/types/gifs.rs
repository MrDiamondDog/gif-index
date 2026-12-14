#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct GifType {
    pub id: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct DiscordGif {
    pub src: String,
    pub proxy: String,
    pub width: u32,
    pub height: u32,
}
