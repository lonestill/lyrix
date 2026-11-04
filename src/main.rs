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

    /// Disable auto-using saved browser cookies
    #[arg(long)]
    no_cookies: bool,

    /// Custom proxy URL (e.g. "socks5://127.0.0.1:54000")
    #[arg(long)]
    proxy: Option<String>,
}

enum WorkerMessage {
    Status(String),
    NeedsCookies,
    Loaded {
        info: ytdl::TrackInfo,
        lyrics: Vec<lyrics::LyricLine>,
        is_synced: bool,
        audio_path: PathBuf,
    },
    Error(String),
}

fn get_cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("lyrix")
}

fn spawn_loader(
    tx: mpsc::Sender<WorkerMessage>,
    query: String,
    cache_dir: PathBuf,
    opts: YtDlpOptions,
) {
    tokio::spawn(async move {
        let _ = tx.send(WorkerMessage::Status("Resolving YouTube track...".to_string()));

        let track_info = match ytdl::fetch_track_info(&query, &cache_dir, &opts) {
            Ok(info) => info,
            Err(e) => {
                let err_str = format!("{:#}", e);
                if err_str == "AUTH_NEEDED" && opts.cookies_browser.is_none() && opts.cookies_file.is_none() {
                    let _ = tx.send(WorkerMessage::NeedsCookies);
                } else {
                    let _ = tx.send(WorkerMessage::Error(err_str));
                }
                return;
            }
        };

        let _ = tx.send(WorkerMessage::Status(format!(
            "Buffering '{}'...",
            track_info.title
        )));

        // Run lyrics fetching in parallel with audio download
        let lyrics_task = {
            let info = track_info.clone();
            let q = query.clone();
            let c_dir = cache_dir.clone();
            let o = opts.clone();
            tokio::spawn(async move {
                lyrics::load_lyrics(&info, &q, &c_dir, &o).await.unwrap_or_default()
            })
        };

        let audio_path = match ytdl::download_audio(&track_info, &cache_dir, &opts) {
            Ok(p) => p,
            Err(e) => {
                let err_str = format!("{:#}", e);
                if err_str == "AUTH_NEEDED" && opts.cookies_browser.is_none() && opts.cookies_file.is_none() {
                    let _ = tx.send(WorkerMessage::NeedsCookies);
                } else {
                    let _ = tx.send(WorkerMessage::Error(err_str));
                }
                return;
            }
        };

        let (lyrics, is_synced) = lyrics_task.await.unwrap_or_default();

        let _ = tx.send(WorkerMessage::Loaded {
            info: track_info,
            lyrics,
            is_synced,
            audio_path,
        });
    });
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

    let remember_file = cache_dir.join("use_chrome_cookies");
    let auto_chrome = !cli.no_cookies
        && (remember_file.exists()
            || std::path::Path::new("/Applications/Google Chrome.app").exists()
            || cli.cookies_from_browser.as_deref() == Some("chrome"));

    let initial_browser = if auto_chrome {
        Some("chrome".to_string())
    } else {
        cli.cookies_from_browser
    };

    let (tx, rx) = mpsc::channel::<WorkerMessage>();

    let ytdl_opts = YtDlpOptions {
        cookies_browser: initial_browser,
        cookies_file: cli.cookies,
        proxy: cli.proxy,
    };

    spawn_loader(tx.clone(), query_str.clone(), cache_dir.clone(), ytdl_opts.clone());

    let tick_rate = Duration::from_millis(33);

    // Event Loop
    while !app.should_quit {
        // Handle cookie prompt acceptance
        if app.accept_cookies_requested {
            app.accept_cookies_requested = false;
            let _ = std::fs::write(&remember_file, "1");
            let mut chrome_opts = ytdl_opts.clone();
            chrome_opts.cookies_browser = Some("chrome".to_string());
            spawn_loader(tx.clone(), query_str.clone(), cache_dir.clone(), chrome_opts);
        }

        // Check worker messages
        while let Ok(msg) = rx.try_recv() {
            match msg {
                WorkerMessage::Status(s) => {
                    app.set_loading(&s);
                }
                WorkerMessage::NeedsCookies => {
                    app.set_prompt_cookies();
                }
                WorkerMessage::Loaded {
                    info,
                    lyrics,
                    is_synced,
                    audio_path,
                } => {
                    match AudioEngine::new() {
                        Ok(mut audio) => {
                            audio.set_volume(cli.volume as f32 / 100.0);
                            if let Err(e) = audio.load_and_play(&audio_path) {
                                app.set_error(&format!("Audio play error: {:#}", e));
                            } else {
                                app.set_ready(info, lyrics, is_synced, audio);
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
