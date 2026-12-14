use axum::{http::StatusCode, routing::post, Router};
use std::env;
use std::path::PathBuf;
use std::process::Command;

fn which(program: &str) -> Option<PathBuf> {
    env::var_os("PATH").and_then(|paths| {
        env::split_paths(&paths)
            .map(|dir| dir.join(program))
            .find(|candidate| candidate.is_file())
    })
}

async fn download_audio(
    url: &str,
    output_dir: &str,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let yt_dlp = which("yt-dlp").unwrap();

    let output = Command::new(yt_dlp)
        .args([
            "-x",
            "--audio-format",
            "mp3",
            "--audio-quality",
            "0",
            "--embed-thumbnail",
            "--add-metadata",
            "--replace-in-metadata",
            "title",
            r"\s*[\(\[][^)\]]*[\)\]]",
            "",
            "-o",
            &format!("{output_dir}/%(track,title)s.%(ext)s"),
            "--print",
            "after_move:filepath",
            "--no-simulate",
            url,
        ])
        .output()?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }

    let path = String::from_utf8(output.stdout)?;

    Ok(PathBuf::from(path.trim()))
}

async fn download(url: String) -> Result<String, (StatusCode, String)> {
    let url = url.trim();

    if !url.starts_with("https://") {
        return Err((StatusCode::BAD_REQUEST, "invalid_url".to_string()));
    }

    let output_dir = "output";
    tokio::fs::create_dir_all(output_dir)
        .await
        .map_err(internal)?;

    let path = download_audio(url, output_dir).await.map_err(internal)?;

    Ok(format!("saved to {}", path.display()))
}

fn internal(e: impl std::fmt::Display) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

#[tokio::main]
async fn main() {
    let addr = env::var("BIND").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let app = Router::new().route("/download", post(download));
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
