use axum::body::Body;
use dioxus_fullstack::Cookie;

#[cfg(feature = "server")]
use crate::{db::get_user_by_session, types::users::User};

pub trait ToStringForBody {
    fn to_string(self) -> impl std::future::Future<Output = String> + Send;
}

impl ToStringForBody for Body {
    async fn to_string(self) -> String {
        let bytes = axum::body::to_bytes(self, usize::MAX).await.unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }
}

#[cfg(feature = "server")]
pub fn check_session(cookie: Cookie) -> Option<User> {
    match cookie.get("session") {
        Some(session_id) => match get_user_by_session(session_id.to_string()) {
            Ok(Some(user)) => Some(user),
            Ok(None) => None,
            Err(_) => None,
        },
        None => None,
    }
}
