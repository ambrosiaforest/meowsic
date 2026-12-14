use axum::{extract::State, http::StatusCode, routing::post, Router};
use std::env;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

fn which(program: &str) -> Option<PathBuf> {
    env::var_os("PATH").and_then(|paths| {
        env::split_paths(&paths)
            .map(|dir| dir.join(program))
            .find(|candidate| candidate.is_file())
    })
}

async fn download_audio(
    url: &str,
    output_dir: &PathBuf,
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
            &format!("{}/%(track,title)s.%(ext)s", output_dir.display()),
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

#[derive(Clone)]
struct AppState {
    output_dir: Arc<PathBuf>,
}

async fn download(
    State(state): State<AppState>,
    url: String,
) -> Result<String, (StatusCode, String)> {
    let url = url.trim();

    if !url.starts_with("https://") {
        return Err((StatusCode::BAD_REQUEST, "invalid_url".to_string()));
    }

    tokio::fs::create_dir_all(&*state.output_dir)
        .await
        .map_err(internal)?;

    let path = download_audio(url, &state.output_dir)
        .await
        .map_err(internal)?;

    Ok(format!("saved to {}", path.display()))
}

fn internal(e: impl std::fmt::Display) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

fn get_output_dir() -> PathBuf {
    std::env::args()
        .nth(1)
        .or_else(|| std::env::var("MEOWSIC_OUTPUT_DIR").ok())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("output"))
}

#[tokio::main]
async fn main() {
    let state = AppState {
        output_dir: Arc::new(get_output_dir()),
    };

    let addr = env::var("BIND").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let app = Router::new()
        .route("/download", post(download))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
