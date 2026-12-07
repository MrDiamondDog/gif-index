use argon2::Argon2;
use argon2::PasswordHash;
use argon2::PasswordVerifier;

use crate::types::gifs::*;
use crate::types::users::*;
use crate::util::db::hash_password;

static DB_FILE: &str = "data/sqlite.db";

#[cfg(feature = "server")]
thread_local! {
    pub static DB: sqlite::Connection = {
        let conn = sqlite::open(DB_FILE).expect("Could not open sqlite connection");
        conn.execute("CREATE TABLE IF NOT EXISTS user (id TEXT PRIMARY KEY NOT NULL, username TEXT UNIQUE NOT NULL, password TEXT NOT NULL)")
            .expect("Could not create users table");
        conn.execute("CREATE TABLE IF NOT EXISTS session (id TEXT PRIMARY KEY NOT NULL, userId TEXT UNIQUE NOT NULL, FOREIGN KEY(userId) REFERENCES user(id))")
            .expect("Could not create sessions table");
        conn.execute("CREATE TABLE IF NOT EXISTS gif (id TEXT PRIMARY KEY NOT NULL, tags TEXT NOT NULL DEFAULT \"[]\")")
            .expect("Could not create gifs table");
        conn
    }
}

pub fn get_user(username: String) -> Result<Option<User>, Box<dyn std::error::Error>> {
    DB.with(|db| {
        let mut statement = db
            .prepare("SELECT username, id FROM user WHERE username = ?")
            .unwrap();
        statement.bind::<(_, sqlite::Value)>((1, username.into()))?;

        let res = match statement.next() {
            Ok(sqlite::State::Row) => Ok(Some(User {
                id: statement.read::<String, _>("id")?,
                username: statement.read::<String, _>("username")?,
            })),
            Ok(sqlite::State::Done) => Ok(None),
            Err(e) => Err(e.into()),
        };

        drop(statement);

        res
    })
}

pub fn password_matches(
    username: String,
    password: String,
) -> Result<bool, Box<dyn std::error::Error>> {
    DB.with(|db| {
        let mut statement = db.prepare("SELECT password FROM user WHERE username = ?")?;
        statement.bind::<(_, sqlite::Value)>((1, username.into()))?;

        let res = match statement.next() {
            Ok(sqlite::State::Row) => Ok(Argon2::default()
                .verify_password(
                    password.as_bytes(),
                    &PasswordHash::new(statement.read::<String, _>("password")?.as_str())?,
                )
                .is_ok()),
            Ok(sqlite::State::Done) => Ok(false),
            Err(e) => Err(e.into()),
        };

        drop(statement);

        res
    })
}

pub fn create_user(user: UserInsert) -> Result<User, Box<dyn std::error::Error>> {
    DB.with(|db| {
        let mut statement =
            db.prepare("INSERT INTO user VALUES(:id, :username, :password) RETURNING *")?;

        let id = crate::util::db::generate_id();
        let hashed_password = crate::util::db::hash_password(user.password);

        statement.bind::<&[(_, sqlite::Value)]>(
            &[
                (":id", id.into()),
                (":username", user.username.into()),
                (":password", hashed_password.into()),
            ][..],
        )?;

        let res = match statement.next() {
            Ok(sqlite::State::Row) => Ok(User {
                id: statement.read::<String, _>("id")?.to_string(),
                username: statement.read::<String, _>("username")?.to_string(),
            }),
            Ok(sqlite::State::Done) => Err("Failed to create user".into()),
            Err(e) => Err(e.into()),
        };

        drop(statement);

        res
    })
}

fn create_session(user_id: String) -> Result<String, Box<dyn std::error::Error>> {
    DB.with(|db| {
        let mut statement = db.prepare("INSERT INTO session VALUES (:id, :userId) RETURNING id")?;

        let id = crate::util::db::generate_id();

        statement.bind::<&[(_, sqlite::Value)]>(
            &[(":id", id.into()), (":userId", user_id.into())][..],
        )?;

        let res = match statement.next() {
            Ok(sqlite::State::Row) => Ok(statement.read::<String, _>("id")?.to_string()),
            Ok(sqlite::State::Done) => Err("Could not create session".into()),
            Err(e) => Err(e.into()),
        };

        drop(statement);

        res
    })
}

pub fn get_session_user(id: String) -> Result<Option<String>, Box<dyn std::error::Error>> {
    DB.with(|db| {
        let mut statement = db.prepare("SELECT * FROM session WHERE id = ?")?;

        statement.bind::<(_, sqlite::Value)>((1, id.into()))?;

        let res = match statement.next() {
            Ok(sqlite::State::Row) => Ok(Some(statement.read::<String, _>("userId")?.to_string())),
            Ok(sqlite::State::Done) => Ok(None),
            Err(e) => Err(e.into()),
        };

        drop(statement);

        res
    })
}

pub fn get_or_create_session(user_id: String) -> Result<String, Box<dyn std::error::Error>> {
    DB.with(|db| {
        let mut statement = db.prepare("SELECT * FROM session WHERE userId = ?")?;

        statement.bind::<(_, sqlite::Value)>((1, user_id.clone().into()))?;

        let res = match statement.next() {
            Ok(sqlite::State::Row) => Ok(statement.read::<String, _>("id")?.to_string()),
            Ok(sqlite::State::Done) => create_session(user_id),
            Err(e) => Err(e.into()),
        };

        drop(statement);

        res
    })
}

pub fn get_gifs() -> Result<Vec<GifType>, Box<dyn std::error::Error>> {
    DB.with(|db| {
        let mut statement = db.prepare("SELECT * FROM gif")?;

        let mut gifs: Vec<GifType> = vec![];
        while let Ok(sqlite::State::Row) = statement.next() {
            gifs.push(GifType {
                id: statement.read::<String, _>("id")?,
                tags: serde_json::from_str(&statement.read::<String, _>("tags")?)?,
            })
        }

        drop(statement);

        Ok(gifs)
    })
}

pub fn get_gif(id: String) -> Result<Option<GifType>, Box<dyn std::error::Error>> {
    DB.with(|db| {
        let mut statement = db.prepare("SELECT * FROM gif WHERE id = ?")?;
        statement.bind::<(_, sqlite::Value)>((1, id.into()))?;

        let res = match statement.next() {
            Ok(sqlite::State::Row) => Ok(Some(GifType {
                id: statement.read::<String, _>("id")?,
                tags: serde_json::from_str(&statement.read::<String, _>("tags")?)?,
            })),
            Ok(sqlite::State::Done) => Ok(None),
            Err(e) => Err(e.into()),
        };

        drop(statement);

        res
    })
}

pub fn create_gif(tags: Vec<String>) -> Result<GifType, Box<dyn std::error::Error>> {
    DB.with(|db| {
        let mut statement = db.prepare("INSERT INTO gif VALUES(:id, :tags) RETURNING *")?;

        let id = crate::util::db::generate_id();
        statement.bind::<&[(_, sqlite::Value)]>(
            &[
                (":id", id.into()),
                (
                    ":tags",
                    serde_json::to_value(tags).unwrap().to_string().into(),
                ),
            ][..],
        )?;

        let res = match statement.next() {
            Ok(sqlite::State::Row) => Ok(GifType {
                id: statement.read::<String, _>("id")?.to_string(),
                tags: serde_json::from_str(&statement.read::<String, _>("tags")?)?,
            }),
            Ok(sqlite::State::Done) => Err("Could not create gif".into()),
            Err(e) => Err(e.into()),
        };

        drop(statement);

        res
    })
}
