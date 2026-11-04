use crate::audio::AudioEngine;
use crate::lyrics::LyricLine;
use crate::ytdl::TrackInfo;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub enum AppStatus {
    Loading(String),
    PromptCookies,
    Ready,
    Error(String),
}

pub struct App {
    pub status: AppStatus,
    pub track_info: Option<TrackInfo>,
    pub lyrics: Vec<LyricLine>,
    pub is_synced_lyrics: bool,
    pub current_line_idx: Option<usize>,
    pub audio: Option<AudioEngine>,
    pub should_quit: bool,
    pub spinner_idx: usize,
    pub frame_count: u64,
    pub manual_scroll: i32,
    pub auto_scroll: bool,
    pub accept_cookies_requested: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            status: AppStatus::Loading("Initializing...".to_string()),
            track_info: None,
            lyrics: Vec::new(),
            is_synced_lyrics: false,
            current_line_idx: None,
            audio: None,
            should_quit: false,
            spinner_idx: 0,
            frame_count: 0,
            manual_scroll: 0,
            auto_scroll: true,
            accept_cookies_requested: false,
        }
    }

    pub fn set_loading(&mut self, msg: &str) {
        self.status = AppStatus::Loading(msg.to_string());
    }

    pub fn set_prompt_cookies(&mut self) {
        self.status = AppStatus::PromptCookies;
    }

    pub fn set_ready(&mut self, info: TrackInfo, lyrics: Vec<LyricLine>, is_synced: bool, audio: AudioEngine) {
        self.track_info = Some(info);
        self.lyrics = lyrics;
        self.is_synced_lyrics = is_synced;
        self.audio = Some(audio);
        self.status = AppStatus::Ready;
    }

    pub fn set_error(&mut self, err: &str) {
        self.status = AppStatus::Error(err.to_string());
    }

    pub fn tick(&mut self) {
        self.spinner_idx = (self.spinner_idx + 1) % 10;
        self.frame_count = self.frame_count.wrapping_add(1);

        if let Some(ref audio) = self.audio {
            let current_pos = audio.get_pos();

            if !self.lyrics.is_empty() {
                // Find active line: last line where timestamp <= current_pos
                let mut found = None;
                for (i, line) in self.lyrics.iter().enumerate() {
                    if line.timestamp <= current_pos {
                        found = Some(i);
                    } else {
                        break;
                    }
                }
                self.current_line_idx = found;
            }
        }
    }

    pub fn current_position(&self) -> Duration {
        self.audio.as_ref().map_or(Duration::ZERO, |a| a.get_pos())
    }

    pub fn total_duration(&self) -> Duration {
        self.track_info.as_ref().map_or(Duration::ZERO, |t| t.duration)
    }

    pub fn is_paused(&self) -> bool {
        self.audio.as_ref().map_or(false, |a| a.is_paused())
    }

    pub fn volume(&self) -> f32 {
        self.audio.as_ref().map_or(0.8, |a| a.volume())
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if self.status == AppStatus::PromptCookies {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                    self.accept_cookies_requested = true;
                    self.set_loading("Extracting Chrome cookies to unlock 18+ track...");
                    return;
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.set_error("Age verification canceled by user.");
                    return;
                }
                KeyCode::Char('q') => {
                    self.should_quit = true;
                    return;
                }
                _ => return,
            }
        }

        let total = self.total_duration();

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
            }
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true;
            }
            KeyCode::Char(' ') => {
                if let Some(ref mut audio) = self.audio {
                    audio.toggle_pause();
                }
            }
            KeyCode::Left | KeyCode::Char('h') => {
                if let Some(ref mut audio) = self.audio {
                    audio.seek_relative(-5, total);
                }
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if let Some(ref mut audio) = self.audio {
                    audio.seek_relative(5, total);
                }
            }
            KeyCode::Char('H') => {
                if let Some(ref mut audio) = self.audio {
                    audio.seek_relative(-15, total);
                }
            }
            KeyCode::Char('L') => {
                if let Some(ref mut audio) = self.audio {
                    audio.seek_relative(15, total);
                }
            }
            KeyCode::Up => {
                if let Some(ref mut audio) = self.audio {
                    audio.adjust_volume(0.05);
                }
            }
            KeyCode::Down => {
                if let Some(ref mut audio) = self.audio {
                    audio.adjust_volume(-0.05);
                }
            }
            KeyCode::Char('k') => {
                self.manual_scroll -= 1;
                self.auto_scroll = false;
            }
            KeyCode::Char('j') => {
                self.manual_scroll += 1;
                self.auto_scroll = false;
            }
            KeyCode::PageUp => {
                self.manual_scroll -= 5;
                self.auto_scroll = false;
            }
            KeyCode::PageDown => {
                self.manual_scroll += 5;
                self.auto_scroll = false;
            }
            KeyCode::Char('c') => {
                self.manual_scroll = 0;
                self.auto_scroll = true;
            }
            KeyCode::Char('r') => {
                if let Some(ref mut audio) = self.audio {
                    let _ = audio.replay();
                    self.manual_scroll = 0;
                    self.auto_scroll = true;
                }
            }
            _ => {}
        }
    }
}
