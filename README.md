# Lyrix

Terminal karaoke and YouTube audio player with synchronized lyrics, written in Rust.

Lyrix accepts a YouTube URL or a search query, downloads audio through `yt-dlp`, and displays time-synchronized lyrics in a responsive terminal UI. Lyrics come from LRCLIB, with YouTube subtitles as a fallback.

## Features

- Search YouTube or open a video URL directly
- Synchronized lyrics with automatic scrolling
- Keyboard playback, seeking, volume, and lyric navigation
- Local audio and lyric cache
- Cookie and proxy options for restricted videos
- Terminal restoration after a normal exit or panic

## Requirements

- Rust 1.80 or newer
- [`yt-dlp`](https://github.com/yt-dlp/yt-dlp)
- [`ffmpeg`](https://ffmpeg.org/)
- A working audio output device

Make sure `yt-dlp` and `ffmpeg` are available in `PATH`.

## Install

```bash
git clone https://github.com/lonestill/lyrix.git
cd lyrix
cargo install --path .
```

## Usage

```bash
lyrix "Linkin Park Numb"
lyrix "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
lyrix --volume 60 --no-cache "artist song"
lyrix --cookies-from-browser chrome "restricted video"
lyrix --proxy socks5://127.0.0.1:1080 "artist song"
```

Run `lyrix --help` for the complete command reference.

## Controls

| Key | Action |
| --- | --- |
| `Space` | Pause or resume |
| `Left` / `Right` | Seek 5 seconds |
| `H` / `L` | Seek 15 seconds |
| `Up` / `Down` | Change volume |
| `k` / `j` | Scroll lyrics |
| `c` | Return to the current lyric line |
| `r` | Replay the track |
| `q` | Quit |

## Cache and privacy

Downloaded audio, lyrics, and the remembered cookie preference are stored under the operating system's user cache directory in `lyrix`. Use `--no-cache` to clear cached media and `--no-cookies` to disable automatic browser-cookie use.

Lyrix does not provide or host media. You are responsible for complying with the terms of the services you access.

## Development

```bash
cargo fmt --check
cargo check
cargo test
```

## License

No license has been declared yet.
