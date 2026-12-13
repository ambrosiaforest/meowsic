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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    let url = args.get(1).unwrap();
    let output_dir = "output";
    let audio_path = download_audio(url, output_dir).await?;
    println!("Downloaded autio to {:?}", audio_path);

    Ok(())
}
