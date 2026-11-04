use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct TrackInfo {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration: Duration,
    pub url: String,
}

#[derive(Deserialize, Debug)]
struct YtDlpJson {
    id: Option<String>,
    title: Option<String>,
    uploader: Option<String>,
    channel: Option<String>,
    artist: Option<String>,
    creator: Option<String>,
    duration: Option<f64>,
    webpage_url: Option<String>,
    url: Option<String>,
}

pub fn resolve_query(query: &str) -> String {
    let trimmed = query.trim();
    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("www.")
        || trimmed.starts_with("youtu.be/")
        || trimmed.starts_with("youtube.com/")
    {
        if trimmed.starts_with("www.") {
            format!("https://{}", trimmed)
        } else {
            trimmed.to_string()
        }
    } else {
        format!("ytsearch1:{}", trimmed)
    }
}

pub fn fetch_track_info(query: &str) -> Result<TrackInfo> {
    let target = resolve_query(query);

    let output = Command::new("yt-dlp")
        .args([
            "--dump-json",
            "--flat-playlist",
            "--no-warnings",
            "--default-search",
            "ytsearch",
            &target,
        ])
        .output()
        .context("Failed to execute yt-dlp. Make sure yt-dlp is installed and in PATH.")?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("yt-dlp failed to resolve track info: {}", err.trim()));
    }

    let stdout_str = String::from_utf8_lossy(&output.stdout);
    // When using ytsearch1:, yt-dlp might output one JSON object per line; take the first
    let first_line = stdout_str
        .lines()
        .find(|line| !line.trim().is_empty())
        .ok_or_else(|| anyhow!("yt-dlp returned empty metadata for '{}'", query))?;

    let parsed: YtDlpJson = serde_json::from_str(first_line)
        .context("Failed to parse yt-dlp JSON metadata")?;

    let id = parsed
        .id
        .ok_or_else(|| anyhow!("No video ID returned by yt-dlp"))?;

    let title = parsed.title.unwrap_or_else(|| "Unknown Title".to_string());

    // Guess artist: parsed.artist -> parsed.creator -> parsed.uploader -> parsed.channel -> guess from title
    let artist = parsed
        .artist
        .or(parsed.creator)
        .or(parsed.uploader)
        .or(parsed.channel)
        .unwrap_or_else(|| "Unknown Artist".to_string());

    let duration_secs = parsed.duration.unwrap_or(0.0).max(0.0);
    let duration = Duration::from_secs_f64(duration_secs);

    let url = parsed
        .webpage_url
        .or(parsed.url)
        .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={}", id));

    Ok(TrackInfo {
        id,
        title,
        artist,
        duration,
        url,
    })
}

pub fn download_audio(info: &TrackInfo, cache_dir: &Path) -> Result<PathBuf> {
    let audio_dir = cache_dir.join("audio");
    std::fs::create_dir_all(&audio_dir)?;

    let target_m4a = audio_dir.join(format!("{}.m4a", info.id));
    if target_m4a.exists() {
        if let Ok(meta) = std::fs::metadata(&target_m4a) {
            if meta.len() > 1024 {
                return Ok(target_m4a);
            }
        }
    }

    let output_template = audio_dir.join(format!("{}.%(ext)s", info.id));

    let status = Command::new("yt-dlp")
        .args([
            "-f",
            "ba[ext=m4a]/ba",
            "--extract-audio",
            "--no-warnings",
            "-o",
            output_template.to_str().unwrap(),
            &info.url,
        ])
        .status()
        .context("Failed to run yt-dlp for audio download")?;

    if !status.success() {
        return Err(anyhow!("yt-dlp failed to download audio stream"));
    }

    // Locate downloaded file (could be .m4a or .opus or .mp3)
    if target_m4a.exists() {
        return Ok(target_m4a);
    }

    for ext in ["opus", "mp3", "webm", "aac", "ogg"] {
        let candidate = audio_dir.join(format!("{}.{}", info.id, ext));
        if candidate.exists() {
            return Ok(candidate);
        }
    }

    Err(anyhow!("Downloaded audio file not found in {}", audio_dir.display()))
}

pub fn fetch_youtube_subtitles(info: &TrackInfo, cache_dir: &Path) -> Option<String> {
    let sub_dir = cache_dir.join("subs");
    let _ = std::fs::create_dir_all(&sub_dir);

    let output_template = sub_dir.join(format!("{}.%(ext)s", info.id));

    let status = Command::new("yt-dlp")
        .args([
            "--write-auto-subs",
            "--write-subs",
            "--skip-download",
            "--sub-langs",
            "en,ru",
            "--sub-format",
            "vtt",
            "--no-warnings",
            "-o",
            output_template.to_str().unwrap(),
            &info.url,
        ])
        .status()
        .ok()?;

    if !status.success() {
        return None;
    }

    // Look for generated vtt files
    let en_vtt = sub_dir.join(format!("{}.en.vtt", info.id));
    if en_vtt.exists() {
        return std::fs::read_to_string(en_vtt).ok();
    }
    let ru_vtt = sub_dir.join(format!("{}.ru.vtt", info.id));
    if ru_vtt.exists() {
        return std::fs::read_to_string(ru_vtt).ok();
    }

    None
}
