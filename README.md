# lyrix ♫

> Terminal Karaoke & YouTube Music Player in Rust.

`lyrix` fetches audio from YouTube via `yt-dlp`, matches studio-synchronized `.lrc` lyrics via the open **LRCLIB API** (with YouTube timed subtitle fallback), and streams audio natively using macOS CoreAudio with an Apple Music / Spotify-style scrolling karaoke interface in Ratatui.

---

## ⚡ Quick Start

```bash
# Play by song title / query
lyrix "linkin park numb"

# Play direct YouTube URL
lyrix "https://www.youtube.com/watch?v=dQw4w9WgXcQ"

# Custom volume & force bypass cache
lyrix --volume 90 --no-cache "queen bohemian rhapsody"
```

The binary is compiled in release mode and symlinked into `~/.local/bin/lyrix`.

---

## 🎹 Keyboard Controls

| Key | Action |
|---|---|
| `Space` | Play / Pause |
| `←` / `→` or `h` / `l` | Seek ±5 seconds |
| `H` / `L` | Seek ±15 seconds |
| `↑` / `↓` | Volume Up / Down (±5%) |
| `k` / `j` or `PgUp` / `PgDn` | Manual lyrics scroll up / down |
| `c` | Re-sync / lock center onto active lyric |
| `r` | Replay track from 00:00 |
| `q` or `Esc` | Quit player |

---

## 🏗 Architecture

- **Audio Engine (`src/audio.rs`):** Pure Rust playback via `rodio` (0.20) on top of macOS CoreAudio (`cpal`). Handles seek, volume, and microsecond-precision playback position without external player daemons.
- **Synced Lyrics (`src/lyrics.rs`):** Queries LRCLIB (`https://lrclib.net`) for millisecond-synced `.lrc` text. If not in the database, falls back to parsing auto-generated or official YouTube subtitles (`.vtt`).
- **YouTube Worker (`src/ytdl.rs`):** Extracts metadata and buffers audio streams via `yt-dlp`. Audio files and `.lrc` lyrics are cached under `~/.cache/lyrix/` for instant subsequent replays.
- **TUI Renderer (`src/ui.rs`):** 30 FPS Ratatui interface with neon-cyan active lyric highlight, auto-centering, smooth progress bar, and dynamic audio visualizer fallback when no lyrics are available.

---

## 🛠 Build from Source

```bash
cd ~/projects/lyrix
cargo build --release
```
