use crate::ytdl::TrackInfo;
use anyhow::Result;
use regex::Regex;
use serde::Deserialize;
use std::path::Path;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct LyricLine {
    pub timestamp: Duration,
    pub text: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct LrclibItem {
    id: Option<i64>,
    #[serde(rename = "trackName")]
    track_name: Option<String>,
    #[serde(rename = "artistName")]
    artist_name: Option<String>,
    #[serde(rename = "albumName")]
    album_name: Option<String>,
    duration: Option<f64>,
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
    #[serde(rename = "plainLyrics")]
    plain_lyrics: Option<String>,
}

pub fn clean_title_and_artist(raw_title: &str, raw_artist: &str) -> (String, String) {
    let tag_re = Regex::new(r"(?i)\s*[\(\[](?:official|music|video|audio|lyrics|hd|4k|remaster|remastered|visualizer|clip|prod\.|feat\.|ft\.)[^\)\]]*[\)\]]").unwrap();
    let pipe_re = Regex::new(r"(?i)\s*\|\s*(?:official|music|video|audio|lyrics|hd|4k).*$").unwrap();

    let cleaned = tag_re.replace_all(raw_title, "");
    let cleaned = pipe_re.replace_all(&cleaned, "");
    let cleaned = cleaned.trim();

    // Check if cleaned title is "Artist - Title"
    if let Some((artist_part, title_part)) = cleaned.split_once(" - ") {
        let artist = artist_part.trim().to_string();
        let title = title_part.trim().to_string();
        if !artist.is_empty() && !title.is_empty() {
            return (title, artist);
        }
    }

    let mut artist = raw_artist.trim().to_string();
    if artist.ends_with(" - Topic") {
        artist = artist.trim_end_matches(" - Topic").trim().to_string();
    } else if artist.ends_with("VEVO") {
        artist = artist.trim_end_matches("VEVO").trim().to_string();
    }

    (cleaned.to_string(), artist)
}

pub fn parse_lrc(raw: &str) -> Vec<LyricLine> {
    let re = Regex::new(r"\[(\d{1,2}):(\d{2})(?:\.(\d{1,3}))?\](.*)").unwrap();
    let mut lines = Vec::new();

    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        for cap in re.captures_iter(line) {
            let minutes: u64 = cap.get(1).map_or(0, |m| m.as_str().parse().unwrap_or(0));
            let seconds: u64 = cap.get(2).map_or(0, |m| m.as_str().parse().unwrap_or(0));
            let millis: u64 = cap.get(3).map_or(0, |m| {
                let s = m.as_str();
                match s.len() {
                    1 => s.parse::<u64>().unwrap_or(0) * 100,
                    2 => s.parse::<u64>().unwrap_or(0) * 10,
                    _ => s[..3.min(s.len())].parse::<u64>().unwrap_or(0),
                }
            });

            let timestamp = Duration::from_millis(minutes * 60_000 + seconds * 1_000 + millis);
            let text = cap.get(4).map_or("", |m| m.as_str()).trim().to_string();

            // Skip tag lines like [ar:Artist], [ti:Title] where text is empty or tag-like
            if text.is_empty() && line.starts_with("[ar:") || line.starts_with("[ti:") || line.starts_with("[al:") {
                continue;
            }

            lines.push(LyricLine { timestamp, text });
        }
    }

    lines.sort_by_key(|l| l.timestamp);
    lines
}

pub fn parse_vtt(raw: &str) -> Vec<LyricLine> {
    // WebVTT timestamp format: 00:01:23.456 --> 00:01:25.678 or 01:23.456 --> 01:25.678
    let time_re = Regex::new(r"(?:(\d{1,2}):)?(\d{2}):(\d{2})\.(\d{3})\s*-->").unwrap();
    let tag_re = Regex::new(r"<[^>]+>").unwrap();

    let mut lines = Vec::new();
    let mut current_ts: Option<Duration> = None;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("WEBVTT") || trimmed.starts_with("NOTE") {
            continue;
        }

        if let Some(cap) = time_re.captures(trimmed) {
            let hours: u64 = cap.get(1).map_or(0, |m| m.as_str().parse().unwrap_or(0));
            let minutes: u64 = cap.get(2).map_or(0, |m| m.as_str().parse().unwrap_or(0));
            let seconds: u64 = cap.get(3).map_or(0, |m| m.as_str().parse().unwrap_or(0));
            let millis: u64 = cap.get(4).map_or(0, |m| m.as_str().parse().unwrap_or(0));

            let ts = Duration::from_millis(hours * 3_600_000 + minutes * 60_000 + seconds * 1_000 + millis);
            current_ts = Some(ts);
        } else if let Some(ts) = current_ts {
            let clean_text = tag_re.replace_all(trimmed, "").trim().to_string();
            if !clean_text.is_empty() {
                lines.push(LyricLine {
                    timestamp: ts,
                    text: clean_text,
                });
            }
            current_ts = None;
        }
    }

    lines.sort_by_key(|l| l.timestamp);
    lines.dedup_by(|a, b| a.text == b.text && a.timestamp.abs_diff(b.timestamp) < Duration::from_millis(500));
    lines
}

pub async fn fetch_lyrics_online(client: &reqwest::Client, title: &str, artist: &str, query: &str) -> Option<String> {
    // 1. Try search by query
    let search_url = format!(
        "https://lrclib.net/api/search?q={}",
        urlencoding::encode(query)
    );
    if let Ok(resp) = client.get(&search_url).header("User-Agent", "lyrix/0.1.0").send().await {
        if let Ok(items) = resp.json::<Vec<LrclibItem>>().await {
            for item in items {
                if let Some(synced) = item.synced_lyrics {
                    if !synced.trim().is_empty() {
                        return Some(synced);
                    }
                }
            }
        }
    }

    // 2. Try specific track_name and artist_name
    let get_url = format!(
        "https://lrclib.net/api/get?track_name={}&artist_name={}",
        urlencoding::encode(title),
        urlencoding::encode(artist)
    );
    if let Ok(resp) = client.get(&get_url).header("User-Agent", "lyrix/0.1.0").send().await {
        if let Ok(item) = resp.json::<LrclibItem>().await {
            if let Some(synced) = item.synced_lyrics {
                if !synced.trim().is_empty() {
                    return Some(synced);
                }
            }
        }
    }

    None
}

pub async fn load_lyrics(info: &TrackInfo, cache_dir: &Path, opts: &crate::ytdl::YtDlpOptions) -> Result<Vec<LyricLine>> {
    let lyrics_dir = cache_dir.join("lyrics");
    let _ = std::fs::create_dir_all(&lyrics_dir);

    let cached_lrc = lyrics_dir.join(format!("{}.lrc", info.id));
    if cached_lrc.exists() {
        if let Ok(content) = std::fs::read_to_string(&cached_lrc) {
            let lines = parse_lrc(&content);
            if !lines.is_empty() {
                return Ok(lines);
            }
        }
    }

    let (cleaned_title, cleaned_artist) = clean_title_and_artist(&info.title, &info.artist);
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .build()?;

    // Search attempt A: cleaned artist + title
    let combined_query = format!("{} {}", cleaned_artist, cleaned_title);
    if let Some(lrc_text) = fetch_lyrics_online(&client, &cleaned_title, &cleaned_artist, &combined_query).await {
        let _ = std::fs::write(&cached_lrc, &lrc_text);
        let parsed = parse_lrc(&lrc_text);
        if !parsed.is_empty() {
            return Ok(parsed);
        }
    }

    // Search attempt B: raw title
    if let Some(lrc_text) = fetch_lyrics_online(&client, &cleaned_title, &cleaned_artist, &info.title).await {
        let _ = std::fs::write(&cached_lrc, &lrc_text);
        let parsed = parse_lrc(&lrc_text);
        if !parsed.is_empty() {
            return Ok(parsed);
        }
    }

    // Fallback: YouTube subtitles
    if let Some(vtt_text) = crate::ytdl::fetch_youtube_subtitles(info, cache_dir, opts) {
        let parsed = parse_vtt(&vtt_text);
        if !parsed.is_empty() {
            return Ok(parsed);
        }
    }

    Ok(Vec::new())
}

mod urlencoding {
    pub fn encode(s: &str) -> String {
        let mut result = String::new();
        for b in s.as_bytes() {
            match *b {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    result.push(*b as char);
                }
                b' ' => result.push('+'),
                _ => {
                    result.push_str(&format!("%{:02X}", b));
                }
            }
        }
        result
    }
}
