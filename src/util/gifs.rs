use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    process::{Command, Stdio},
    str::FromStr,
    time::Duration,
};

use dioxus::logger::tracing::debug;
use dioxus_fullstack::reqwest::{self, Url};
use regex::Regex;

use crate::{
    db::DB,
    types::gifs::{DiscordGif, GifType},
};

fn calculate_hash<T: Hash>(t: &T) -> String {
    let mut s = DefaultHasher::new();
    t.hash(&mut s);
    s.finish().to_string()
}

async fn download_gif(id: String, url: String) -> Result<(), Box<dyn std::error::Error>> {
    Command::new("curl")
        .arg(url)
        .args(["-o", &format!("data/gifs/{}.gif", id)])
        .spawn()?;

    Ok(())
}

async fn convert_gif(
    id: String,
    url: String,
    gif: DiscordGif,
) -> Result<(), Box<dyn std::error::Error>> {
    Command::new("ffmpeg")
        .arg("-y")
        .args(["-v", "error"])
        .args(["-i", &url])
        .args([
            "-vf",
            &format!(
                "fps=source_fps,scale={}:{}:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse",
                gif.width, gif.height
            ),
        ])
        .arg(&format!("data/gifs/{}.gif", id).to_string())
        // .args(["data/temp.gif"])
        .output()?;

    // Command::new("magick")
    //     // .args(["-delay", "10"])
    //     .arg("data/temp.gif")
    //     .args(["-loop", "0"])
    //     .args(["-layers", "Optimize"])
    //     .arg(&format!("data/gifs/{}.gif", id).to_string())
    //     .output()?;

    // fs::remove_file("data/temp.gif")?;

    Ok(())
}

pub enum GifImportError {
    InvalidUrl,
    AlreadyExists,
    Deleted,
    CouldNotConvert(String),
}

pub async fn import_gif(gif: DiscordGif) -> Result<GifType, GifImportError> {
    let url_regex = Regex::new(
        r"https?:\/\/(www\.)?[-a-zA-Z0-9@:%._\+~#=]{1,256}\.[a-zA-Z0-9()]{1,6}\b([-a-zA-Z0-9()@:%_\+.~#?&//=]*)",
    ).unwrap();

    if !url_regex.is_match(&gif.src) || !url_regex.is_match(&gif.proxy) {
        return Err(GifImportError::InvalidUrl);
    }

    let id = calculate_hash(&gif.src);
    debug!("Importing {} ({})", gif.src, id);

    if fs::exists(format!("data/gifs/{}.gif", id)).unwrap() {
        DB.with(|conn| {
            let mut statement = conn.prepare("INSERT INTO gif VALUES (:id, :tags)").unwrap();
            statement
                .bind::<&[(_, sqlite::Value)]>(
                    &[(":id", id.clone().into()), (":tags", "[]".into())][..],
                )
                .unwrap();
            while statement.next().unwrap_or(sqlite::State::Done) != sqlite::State::Done {}
        });
        return Err(GifImportError::AlreadyExists);
    }

    let mut src_valid;
    let mut src_req = reqwest::get(gif.src.clone()).await;
    while src_req.is_err() {
        debug!("Src request failed, trying again in 1s...");
        std::thread::sleep(Duration::from_secs(1));
        src_req = reqwest::get(gif.src.clone()).await;
    }
    src_valid = !src_req.unwrap().error_for_status().is_err();

    let mut proxy_valid;
    let mut proxy_req = reqwest::get(gif.proxy.clone()).await;
    while proxy_req.is_err() {
        debug!("Proxy request failed, trying again in 1s...");
        std::thread::sleep(Duration::from_secs(1));
        proxy_req = reqwest::get(gif.proxy.clone()).await;
    }
    proxy_valid = !proxy_req.unwrap().error_for_status().is_err();

    if !src_valid && !proxy_valid {
        return Err(GifImportError::Deleted);
    }

    let src_url = Url::from_str(&gif.src).unwrap();
    let proxy_url = Url::from_str(&gif.proxy.replace("format=webp", "format=gif")).unwrap();
    let mut requires_conversion =
        !src_url.path().ends_with(".gif") && !proxy_url.path().ends_with(".gif");

    let download_url = if src_url.path().ends_with(".gif") && src_valid {
        src_url
    } else {
        proxy_url
    };

    debug!("- Requires conversion: {}", requires_conversion);

    if !requires_conversion {
        debug!("- Downloading");
        match download_gif(id.clone(), download_url.to_string()).await {
            Ok(_) => (),
            Err(_) => requires_conversion = true,
        }
    }

    if requires_conversion {
        debug!("- Converting");
        match convert_gif(id.clone(), download_url.to_string(), gif).await {
            Ok(_) => (),
            Err(e) => return Err(GifImportError::CouldNotConvert(e.to_string())),
        }
    }

    DB.with(|conn| {
        let mut statement = conn.prepare("INSERT INTO gif VALUES (:id, :tags)").unwrap();
        statement
            .bind::<&[(_, sqlite::Value)]>(
                &[(":id", id.clone().into()), (":tags", "[]".into())][..],
            )
            .unwrap_or(());
    });

    Ok(GifType { id, tags: vec![] })
}
