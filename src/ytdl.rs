use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct TrackInfo {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration: Duration,
    pub url: String,
}

#[derive(Debug, Clone, Default)]
pub struct YtDlpOptions {
    pub cookies_browser: Option<String>,
    pub cookies_file: Option<PathBuf>,
    pub proxy: Option<String>,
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

pub struct FetchResult {
    pub info: TrackInfo,
    pub audio_path: PathBuf,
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

fn apply_options(cmd: &mut Command, opts: &YtDlpOptions, cache_dir: &Path) {
    if let Some(ref proxy) = opts.proxy {
        cmd.args(["--proxy", proxy]);
    }

    let cached_cookies = cache_dir.join("cookies.txt");
    if let Some(ref file) = opts.cookies_file {
        cmd.args(["--cookies", file.to_str().unwrap_or("")]);
    } else if cached_cookies.exists() {
        cmd.args(["--cookies", cached_cookies.to_str().unwrap()]);
    } else if let Some(ref browser) = opts.cookies_browser {
        cmd.args(["--cookies-from-browser", browser]);
        cmd.args(["--cookies", cached_cookies.to_str().unwrap()]);
    }
}

pub fn is_auth_needed_error(raw_stderr: &str) -> bool {
    let lower = raw_stderr.to_lowercase();
    lower.contains("sign in to confirm")
        || lower.contains("not a bot")
        || lower.contains("age-restricted")
        || lower.contains("requires account age-verification")
        || lower.contains("--cookies-from-browser")
        || lower.contains("bot detection")
        || (lower.contains("requested format is not available") && lower.contains("auth"))
}

pub fn clean_ytdl_error(raw_stderr: &str) -> String {
    let lower = raw_stderr.to_lowercase();
    if is_auth_needed_error(raw_stderr) {
        return "AUTH_NEEDED".to_string();
    }
    if lower.contains("too many requests") || lower.contains("http error 429") {
        return "YouTube HTTP 429: Too Many Requests from this IP.".to_string();
    }
    if lower.contains("video unavailable") {
        return "Video is unavailable or private.".to_string();
    }

    for line in raw_stderr.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("ERROR:") {
            return trimmed.trim_start_matches("ERROR:").trim().to_string();
        }
    }

    raw_stderr.lines().next().unwrap_or("Unknown yt-dlp error").trim().to_string()
}

pub fn fetch_and_download(
    query: &str,
    cache_dir: &Path,
    opts: &YtDlpOptions,
) -> Result<FetchResult> {
    let target = resolve_query(query);
    let audio_dir = cache_dir.join("audio");
    std::fs::create_dir_all(&audio_dir)?;

    let output_template = audio_dir.join("%(id)s.%(ext)s");

    let mut cmd = Command::new("yt-dlp");
    cmd.args([
        "--no-playlist",
        "-f",
        "ba[ext=m4a]/ba/b[height<=360]/b",
        "--extract-audio",
        "--audio-format",
        "mp3",
        "--audio-quality",
        "5",
        "--print-json",
        "--no-warnings",
        "--quiet",
        "-o",
        output_template.to_str().unwrap(),
        &target,
    ]);
    apply_options(&mut cmd, opts, cache_dir);

    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let output = cmd
        .output()
        .context("Failed to execute yt-dlp. Make sure yt-dlp is installed and in PATH.")?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        if is_auth_needed_error(&err) && opts.cookies_browser.is_none() && opts.cookies_file.is_none() {
            let mut retry_opts = opts.clone();
            retry_opts.cookies_browser = Some("chrome".to_string());
            return fetch_and_download(query, cache_dir, &retry_opts);
        }
        return Err(anyhow!(clean_ytdl_error(&err)));
    }

    let stdout_str = String::from_utf8_lossy(&output.stdout);
    let first_line = match stdout_str.lines().find(|line| !line.trim().is_empty()) {
        Some(line) => line,
        None => {
            if opts.cookies_browser.is_none() && opts.cookies_file.is_none() {
                let mut retry_opts = opts.clone();
                retry_opts.cookies_browser = Some("chrome".to_string());
                if let Ok(res) = fetch_and_download(query, cache_dir, &retry_opts) {
                    return Ok(res);
                }
            }
            return Err(anyhow!("No videos found on YouTube for '{}'. Check spelling or keywords.", query));
        }
    };

    let parsed: YtDlpJson = serde_json::from_str(first_line)
        .context("Failed to parse yt-dlp JSON metadata")?;

    let id = parsed
        .id
        .ok_or_else(|| anyhow!("No video ID returned by yt-dlp"))?;

    let title = parsed.title.unwrap_or_else(|| "Unknown Title".to_string());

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

    let audio_path = audio_dir.join(format!("{}.mp3", id));
    if audio_path.exists() {
        return Ok(FetchResult {
            info: TrackInfo {
                id,
                title,
                artist,
                duration,
                url,
            },
            audio_path,
        });
    }

    for ext in ["mp3", "opus", "ogg", "wav", "m4a", "aac"] {
        let candidate = audio_dir.join(format!("{}.{}", id, ext));
        if candidate.exists() {
            return Ok(FetchResult {
                info: TrackInfo {
                    id,
                    title,
                    artist,
                    duration,
                    url,
                },
                audio_path: candidate,
            });
        }
    }

    Err(anyhow!("Downloaded audio file not found in {}", audio_dir.display()))
}

pub fn fetch_youtube_subtitles(info: &TrackInfo, cache_dir: &Path, opts: &YtDlpOptions) -> Option<String> {
    let sub_dir = cache_dir.join("subs");
    let _ = std::fs::create_dir_all(&sub_dir);

    let output_template = sub_dir.join(format!("{}.%(ext)s", info.id));

    let mut cmd = Command::new("yt-dlp");
    cmd.args([
        "--write-auto-subs",
        "--write-subs",
        "--skip-download",
        "--sub-langs",
        "en,ru",
        "--sub-format",
        "vtt",
        "--no-warnings",
        "--quiet",
        "-o",
        output_template.to_str().unwrap(),
        &info.url,
    ]);
    apply_options(&mut cmd, opts, cache_dir);

    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }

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
