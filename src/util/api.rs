use axum::body::Body;

pub trait ToStringForBody {
    fn to_string(self) -> impl std::future::Future<Output = String> + Send;
}

impl ToStringForBody for Body {
    async fn to_string(self) -> String {
        let limit = 4096usize;
        let bytes = axum::body::to_bytes(self, limit).await.unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }
}
