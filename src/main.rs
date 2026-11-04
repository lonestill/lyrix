mod app;
mod audio;
mod lyrics;
mod ui;
mod ytdl;

use anyhow::Result;
use app::App;
use audio::AudioEngine;
use clap::Parser;
use crossterm::{
    cursor,
    event::{self, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::stdout;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use ytdl::YtDlpOptions;

#[derive(Parser, Debug)]
#[command(name = "lyrix", version = "0.1.0", about = "Terminal Karaoke & YouTube Music Player")]
struct Cli {
    /// YouTube URL or search query (e.g. "linkin park numb" or "https://youtu.be/...")
    #[arg(required = true)]
    query: Vec<String>,

    /// Ignore cached audio & lyrics and force redownload
    #[arg(long)]
    no_cache: bool,

    /// Initial volume percentage (0 - 100)
    #[arg(short, long, default_value_t = 80)]
    volume: u32,

    /// Pass browser name to extract cookies for age-restricted / auth tracks (e.g. "chrome", "safari")
    #[arg(long)]
    cookies_from_browser: Option<String>,

    /// Path to Netscape formatted cookies.txt file
    #[arg(long)]
    cookies: Option<PathBuf>,
}

enum WorkerMessage {
    Status(String),
    Loaded {
        info: ytdl::TrackInfo,
        lyrics: Vec<lyrics::LyricLine>,
        audio_path: PathBuf,
    },
    Error(String),
}

fn get_cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("lyrix")
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let query_str = cli.query.join(" ");

    // Custom panic hook to restore terminal on crash
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen, cursor::Show);
        original_hook(panic_info);
    }));

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen, cursor::Hide)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let cache_dir = get_cache_dir();

    if cli.no_cache {
        let _ = std::fs::remove_dir_all(&cache_dir);
    }
    std::fs::create_dir_all(&cache_dir)?;

    let (tx, rx) = mpsc::channel::<WorkerMessage>();

    let worker_query = query_str.clone();
    let worker_cache_dir = cache_dir.clone();
    let ytdl_opts = YtDlpOptions {
        cookies_browser: cli.cookies_from_browser,
        cookies_file: cli.cookies,
    };

    // Spawn background worker for fetching & downloading
    tokio::spawn(async move {
        let _ = tx.send(WorkerMessage::Status("Resolving YouTube metadata...".to_string()));

        let track_info = match ytdl::fetch_track_info(&worker_query, &ytdl_opts) {
            Ok(info) => info,
            Err(e) => {
                let _ = tx.send(WorkerMessage::Error(format!("{:#}", e)));
                return;
            }
        };

        let _ = tx.send(WorkerMessage::Status(format!(
            "Searching lyrics for '{} - {}'...",
            track_info.artist, track_info.title
        )));

        let lyrics_result = lyrics::load_lyrics(&track_info, &worker_cache_dir, &ytdl_opts).await;
        let lyrics = lyrics_result.unwrap_or_default();

        let _ = tx.send(WorkerMessage::Status("Buffering / downloading audio track...".to_string()));

        let audio_path = match ytdl::download_audio(&track_info, &worker_cache_dir, &ytdl_opts) {
            Ok(p) => p,
            Err(e) => {
                let _ = tx.send(WorkerMessage::Error(format!("{:#}", e)));
                return;
            }
        };

        let _ = tx.send(WorkerMessage::Loaded {
            info: track_info,
            lyrics,
            audio_path,
        });
    });

    let tick_rate = Duration::from_millis(33);

    // Event Loop
    while !app.should_quit {
        // Check worker messages
        while let Ok(msg) = rx.try_recv() {
            match msg {
                WorkerMessage::Status(s) => {
                    app.set_loading(&s);
                }
                WorkerMessage::Loaded {
                    info,
                    lyrics,
                    audio_path,
                } => {
                    match AudioEngine::new() {
                        Ok(mut audio) => {
                            audio.set_volume(cli.volume as f32 / 100.0);
                            if let Err(e) = audio.load_and_play(&audio_path) {
                                app.set_error(&format!("Audio play error: {:#}", e));
                            } else {
                                app.set_ready(info, lyrics, audio);
                            }
                        }
                        Err(e) => {
                            app.set_error(&format!("Audio device init error: {:#}", e));
                        }
                    }
                }
                WorkerMessage::Error(err) => {
                    app.set_error(&err);
                }
            }
        }

        app.tick();
        terminal.draw(|f| ui::render(f, &app))?;

        if event::poll(tick_rate)? {
            if let Event::Key(key) = event::read()? {
                app.handle_key(key);
            }
        }
    }

    // Teardown terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, cursor::Show)?;
    terminal.show_cursor()?;

    Ok(())
}
