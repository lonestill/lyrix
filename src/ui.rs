use crate::app::{App, AppStatus};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};
use std::time::Duration;

pub fn render(f: &mut Frame, app: &App) {
    let size = f.area();

    match &app.status {
        AppStatus::Loading(msg) => {
            render_loading(f, size, app, msg);
        }
        AppStatus::PromptCookies => {
            render_cookies_prompt(f, size);
        }
        AppStatus::Error(err) => {
            render_error(f, size, err);
        }
        AppStatus::Ready => {
            render_player(f, size, app);
        }
    }
}

fn render_cookies_prompt(f: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Length(9),
            Constraint::Percentage(30),
        ])
        .split(area);

    let center = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(15),
            Constraint::Percentage(70),
            Constraint::Percentage(15),
        ])
        .split(chunks[1]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Rgb(255, 180, 50)))
        .title(" 🛡 YOUTUBE VERIFICATION REQUIRED ")
        .title_alignment(Alignment::Center);

    let text = vec![
        Line::from(Span::styled(
            "YouTube requested verification (bot detection or 18+ limit).",
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Authorize playback using session cookies from Chrome?",
            Style::default().fg(Color::Rgb(80, 220, 255)),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(" [y / Enter] ", Style::default().fg(Color::Black).bg(Color::Rgb(50, 255, 130)).add_modifier(Modifier::BOLD)),
            Span::styled(" Yes, use Chrome   ", Style::default().fg(Color::Rgb(50, 255, 130))),
            Span::styled(" [n / Esc] ", Style::default().fg(Color::Black).bg(Color::DarkGray)),
            Span::styled(" Cancel", Style::default().fg(Color::Gray)),
        ]),
    ];

    let p = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center);

    f.render_widget(Clear, center[1]);
    f.render_widget(p, center[1]);
}

fn render_loading(f: &mut Frame, area: Rect, app: &App, msg: &str) {
    let vinyl_frames = ["◜", "◠", "◝", "◞", "◡", "◟"];
    let vinyl = vinyl_frames[app.spinner_idx % vinyl_frames.len()];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(38),
            Constraint::Length(7),
            Constraint::Percentage(38),
        ])
        .split(area);

    let center = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(60),
            Constraint::Percentage(20),
        ])
        .split(chunks[1]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(0, 230, 255)))
        .title(" ♫ LYRIX ")
        .title_alignment(Alignment::Center);

    let text = vec![
        Line::from(vec![
            Span::styled(format!("{} ", vinyl), Style::default().fg(Color::Rgb(0, 255, 230)).add_modifier(Modifier::BOLD)),
            Span::styled(msg, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Connecting to stream & synchronizing lyrics...",
            Style::default().fg(Color::Rgb(120, 130, 150)),
        )),
    ];

    let p = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center);

    f.render_widget(Clear, center[1]);
    f.render_widget(p, center[1]);
}

fn render_error(f: &mut Frame, area: Rect, err: &str) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Min(10),
            Constraint::Percentage(25),
        ])
        .split(area);

    let center = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(15),
            Constraint::Percentage(70),
            Constraint::Percentage(15),
        ])
        .split(chunks[1]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Rgb(255, 75, 75)))
        .title(" ✖ PLAYBACK ERROR ")
        .title_alignment(Alignment::Center);

    let text = vec![
        Line::from(Span::styled("Playback Failed", Style::default().fg(Color::Rgb(255, 75, 75)).add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(Span::styled(err, Style::default().fg(Color::White))),
        Line::from(""),
        Line::from(Span::styled("Press 'q' or Esc to exit", Style::default().fg(Color::DarkGray))),
    ];

    let p = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center)
        .wrap(ratatui::widgets::Wrap { trim: true });

    f.render_widget(Clear, center[1]);
    f.render_widget(p, center[1]);
}

fn render_player(f: &mut Frame, area: Rect, app: &App) {
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Sleek Hi-Fi Header
            Constraint::Min(10),   // Karaoke Stage
            Constraint::Length(4), // Audio Deck & Controls
        ])
        .split(area);

    render_header(f, main_layout[0], app);
    render_stage(f, main_layout[1], app);
    render_footer(f, main_layout[2], app);
}

fn render_header(f: &mut Frame, area: Rect, app: &App) {
    let vinyl_frames = ["◜", "◠", "◝", "◞", "◡", "◟"];
    let vinyl = vinyl_frames[app.spinner_idx % vinyl_frames.len()];

    let (title, artist) = if let Some(ref t) = app.track_info {
        (t.title.as_str(), t.artist.as_str())
    } else {
        ("Unknown Track", "Unknown Artist")
    };

    let status_badge = if app.is_paused() {
        Span::styled(
            " ⏸ PAUSED ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Rgb(255, 190, 40))
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            format!(" {} PLAYING ", vinyl),
            Style::default()
                .fg(Color::Black)
                .bg(Color::Rgb(40, 240, 140))
                .add_modifier(Modifier::BOLD),
        )
    };

    let vol_pct = (app.volume() * 100.0).round() as u32;
    let vol_bars = (vol_pct / 10).min(10);
    let vol_str = format!("VOL [{}{}] {:>3}%", "▮".repeat(vol_bars as usize), "▯".repeat((10 - vol_bars) as usize), vol_pct);
    let vol_span = Span::styled(vol_str, Style::default().fg(Color::Rgb(0, 210, 240)));

    let mode_badge = if app.auto_scroll {
        if app.is_synced_lyrics {
            Span::styled(" [LRC SYNC] ", Style::default().fg(Color::Rgb(60, 255, 150)).add_modifier(Modifier::BOLD))
        } else {
            Span::styled(" [TEXT PACED] ", Style::default().fg(Color::Rgb(0, 220, 255)))
        }
    } else {
        Span::styled(" [MANUAL SCROLL] ", Style::default().fg(Color::Rgb(255, 200, 50)).add_modifier(Modifier::BOLD))
    };

    let header_line = Line::from(vec![
        Span::raw(" "),
        status_badge,
        Span::raw("  "),
        Span::styled("♪ ", Style::default().fg(Color::Rgb(255, 100, 200)).add_modifier(Modifier::BOLD)),
        Span::styled(title, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled(format!("  —  {}", artist), Style::default().fg(Color::Rgb(150, 160, 180))),
        Span::raw("   "),
        mode_badge,
        Span::raw("  "),
        vol_span,
        Span::raw(" "),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(70, 80, 110)));

    let p = Paragraph::new(vec![header_line]).block(block);
    f.render_widget(p, area);
}

fn render_stage(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(50, 60, 85)))
        .title(" KARAOKE STAGE ")
        .title_alignment(Alignment::Center);

    let inner = block.inner(area);
    f.render_widget(block, area);

    if app.lyrics.is_empty() {
        render_visualizer(f, inner, app);
        return;
    }

    let h = inner.height as usize;
    if h == 0 {
        return;
    }

    let center_row = h / 2;
    let active_idx = app.current_line_idx.unwrap_or(0);
    let scroll_base = (active_idx as i32 + app.manual_scroll).max(0) as usize;

    // Calculate progress within the current active line (0.0 to 1.0)
    let line_progress = if let Some(idx) = app.current_line_idx {
        let start = app.lyrics[idx].timestamp.as_secs_f64();
        let end = if idx + 1 < app.lyrics.len() {
            app.lyrics[idx + 1].timestamp.as_secs_f64()
        } else {
            start + 4.5
        };
        let now = app.current_position().as_secs_f64();
        if end > start {
            ((now - start) / (end - start)).clamp(0.0, 1.0)
        } else {
            1.0
        }
    } else {
        0.0
    };

    let mut lines_to_draw = Vec::new();

    for row in 0..h {
        let offset = row as i32 - center_row as i32;
        let line_target = scroll_base as i32 + offset;

        if line_target >= 0 && (line_target as usize) < app.lyrics.len() {
            let idx = line_target as usize;
            let lyric = &app.lyrics[idx];
            let is_current = Some(idx) == app.current_line_idx;

            if is_current {
                // Animated Karaoke Active Line
                let chars: Vec<char> = lyric.text.chars().collect();
                let char_count = chars.len();
                let split_at = ((char_count as f64 * line_progress).round() as usize).min(char_count);

                let sung_text: String = chars[..split_at].iter().collect();
                let unsung_text: String = chars[split_at..].iter().collect();

                let line = Line::from(vec![
                    Span::styled("▸ ", Style::default().fg(Color::Rgb(255, 215, 0)).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        sung_text,
                        Style::default()
                            .fg(Color::Rgb(255, 235, 70))
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        unsung_text,
                        Style::default()
                            .fg(Color::Rgb(0, 240, 255))
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(" ◂", Style::default().fg(Color::Rgb(255, 215, 0)).add_modifier(Modifier::BOLD)),
                ]);
                lines_to_draw.push(line);
            } else if Some(idx) < app.current_line_idx {
                // Past lines with smooth fade-out gradient
                let dist = app.current_line_idx.unwrap() - idx;
                let color = match dist {
                    1 => Color::Rgb(120, 130, 150),
                    2 => Color::Rgb(90, 98, 115),
                    3 => Color::Rgb(65, 72, 85),
                    _ => Color::Rgb(45, 50, 60),
                };
                lines_to_draw.push(Line::from(Span::styled(&lyric.text, Style::default().fg(color))));
            } else {
                // Upcoming lines with gentle soft gradient
                let dist = idx - app.current_line_idx.unwrap_or(0);
                let color = match dist {
                    1 => Color::Rgb(190, 195, 210),
                    2 => Color::Rgb(160, 165, 180),
                    3 => Color::Rgb(130, 135, 150),
                    _ => Color::Rgb(95, 100, 115),
                };
                lines_to_draw.push(Line::from(Span::styled(&lyric.text, Style::default().fg(color))));
            }
        } else {
            lines_to_draw.push(Line::from(""));
        }
    }

    let p = Paragraph::new(lines_to_draw).alignment(Alignment::Center);
    f.render_widget(p, inner);
}

fn render_visualizer(f: &mut Frame, area: Rect, app: &App) {
    let pos_secs = app.current_position().as_secs_f64();
    let is_paused = app.is_paused();

    let bars = 48;
    let wave_chars = [" ", " ", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    let mut spans = Vec::new();

    for i in 0..bars {
        let val = if is_paused {
            2
        } else {
            let angle1 = (i as f64 * 0.28) + (pos_secs * 7.0);
            let angle2 = (i as f64 * 0.12) - (pos_secs * 3.5);
            let combined = (angle1.sin() + angle2.cos() + 2.0) / 4.0;
            (combined * (wave_chars.len() - 1) as f64).round() as usize
        };
        let ch = wave_chars[val.min(wave_chars.len() - 1)];

        // Dynamic gradient across spectrum
        let r = (20.0 + (i as f64 / bars as f64) * 200.0) as u8;
        let g = (220.0 - (i as f64 / bars as f64) * 80.0) as u8;
        let b = 255;
        spans.push(Span::styled(ch, Style::default().fg(Color::Rgb(r, g, b)).add_modifier(Modifier::BOLD)));
    }

    let text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "♫ AUDIO STREAM DECK",
            Style::default().fg(Color::Rgb(0, 220, 255)).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "Direct High-Fidelity Audio Playback",
            Style::default().fg(Color::Rgb(120, 130, 150)),
        )),
        Line::from(""),
        Line::from(spans),
        Line::from(""),
    ];

    let p = Paragraph::new(text).alignment(Alignment::Center);
    f.render_widget(p, area);
}

fn render_footer(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(2)])
        .split(area);

    let current = app.current_position();
    let total = app.total_duration();

    let cur_str = format_duration(current);
    let tot_str = format_duration(total);
    let rem_secs = total.as_secs().saturating_sub(current.as_secs());
    let rem_str = format!("(-{})", format_duration(Duration::from_secs(rem_secs)));

    let progress_ratio = if total.as_secs_f64() > 0.0 {
        (current.as_secs_f64() / total.as_secs_f64()).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let total_bar_width = (chunks[0].width as usize).saturating_sub(cur_str.len() + tot_str.len() + rem_str.len() + 8);
    let filled_len = (progress_ratio * total_bar_width as f64).round() as usize;

    let mut bar = String::new();
    for i in 0..total_bar_width {
        if i == filled_len {
            bar.push('●');
        } else if i < filled_len {
            bar.push('━');
        } else {
            bar.push('─');
        }
    }

    let progress_line = Line::from(vec![
        Span::styled(format!(" {} ", cur_str), Style::default().fg(Color::Rgb(0, 255, 230)).add_modifier(Modifier::BOLD)),
        Span::styled(bar, Style::default().fg(Color::Rgb(0, 230, 255))),
        Span::styled(format!(" {} ", tot_str), Style::default().fg(Color::Rgb(160, 170, 190))),
        Span::styled(rem_str, Style::default().fg(Color::Rgb(100, 110, 130))),
    ]);

    f.render_widget(Paragraph::new(vec![progress_line]), chunks[0]);

    // Sleek minimal controls dock
    let controls_line = Line::from(vec![
        Span::styled(" [Space] ", Style::default().fg(Color::Black).bg(Color::Rgb(255, 215, 0)).add_modifier(Modifier::BOLD)),
        Span::styled(" Play/Pause   ", Style::default().fg(Color::Rgb(170, 175, 190))),
        Span::styled(" [←/→] ", Style::default().fg(Color::Black).bg(Color::Rgb(100, 200, 255)).add_modifier(Modifier::BOLD)),
        Span::styled(" ±5s   ", Style::default().fg(Color::Rgb(170, 175, 190))),
        Span::styled(" [↑/↓] ", Style::default().fg(Color::Black).bg(Color::Rgb(100, 200, 255)).add_modifier(Modifier::BOLD)),
        Span::styled(" Vol   ", Style::default().fg(Color::Rgb(170, 175, 190))),
        Span::styled(" [k/j] ", Style::default().fg(Color::Black).bg(Color::Rgb(170, 150, 255)).add_modifier(Modifier::BOLD)),
        Span::styled(" Scroll   ", Style::default().fg(Color::Rgb(170, 175, 190))),
        Span::styled(" [c] ", Style::default().fg(Color::Black).bg(Color::Rgb(50, 255, 140)).add_modifier(Modifier::BOLD)),
        Span::styled(" Re-Sync   ", Style::default().fg(Color::Rgb(170, 175, 190))),
        Span::styled(" [r] ", Style::default().fg(Color::Black).bg(Color::Rgb(255, 140, 50)).add_modifier(Modifier::BOLD)),
        Span::styled(" Replay   ", Style::default().fg(Color::Rgb(170, 175, 190))),
        Span::styled(" [q] ", Style::default().fg(Color::Black).bg(Color::Rgb(255, 70, 70)).add_modifier(Modifier::BOLD)),
        Span::styled(" Quit ", Style::default().fg(Color::Rgb(170, 175, 190))),
    ]);

    f.render_widget(
        Paragraph::new(vec![controls_line]).alignment(Alignment::Center),
        chunks[1],
    );
}

fn format_duration(d: Duration) -> String {
    let secs = d.as_secs();
    let m = secs / 60;
    let s = secs % 60;
    format!("{:02}:{:02}", m, s)
}
