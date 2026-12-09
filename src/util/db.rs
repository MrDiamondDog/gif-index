use argon2::{Argon2, PasswordHasher};
use cookie::CookieJar;
use rand::distr::{Alphanumeric, SampleString};

use crate::types::users::Session;

pub fn generate_id(len: usize) -> String {
    Alphanumeric.sample_string(&mut rand::rng(), len)
}

pub fn hash_password(password: String) -> String {
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes())
        .unwrap()
        .to_string()
}

pub fn get_session_cookie(session: Session) -> String {
    format!(
        "session={}; Max-Age={}; HttpOnly; Secure; SameSite=Strict; Path=/",
        session.id,
        (session.expires - time::UtcDateTime::now().unix_timestamp() * 1000) / 1000
    )
}

pub fn parse_cookies(cookies: String) -> CookieJar {
    let mut jar = CookieJar::new();

    let cookies_list = cookies
        .split("; ")
        .map(|s| s.to_string())
        .collect::<Vec<String>>();
    for cookie in cookies_list {
        let parts = cookie
            .split("=")
            .map(|s| s.to_string())
            .collect::<Vec<String>>();
        jar.add_original((parts[0].clone(), parts[1].clone()));
    }

    jar
}
