# lyrix

Terminal YouTube audio player with synchronized lyrics.

Streams audio via `yt-dlp` and matches synced `.lrc` lyrics from LRCLIB (with YouTube subtitles as fallback).

## Requirements

- `yt-dlp`
- `ffmpeg`

## Install

```bash
cargo install --path .
```

## Usage

```bash
lyrix "artist song title"
lyrix "https://www.youtube.com/watch?v=..."
lyrix --volume 60 --no-cache "query"
```

## Controls

| Key | Action |
| --- | --- |
| `Space` | Pause / Resume |
| `←` / `→` | Seek ±5s (`H`/`L` for ±15s) |
| `↑` / `↓` | Volume |
| `k` / `j` | Scroll lyrics |
| `c` | Re-sync view to current line |
| `r` | Replay track |
| `q` | Quit |
