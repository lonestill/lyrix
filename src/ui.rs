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
        .border_style(Style::default().fg(Color::Yellow))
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
            Style::default().fg(Color::Cyan),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(" [y / Enter] ", Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(" Yes, use Chrome   ", Style::default().fg(Color::Green)),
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
    let spinners = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let spinner = spinners[app.spinner_idx % spinners.len()];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(40),
            Constraint::Length(7),
            Constraint::Percentage(40),
        ])
        .split(area);

    let center_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(50),
            Constraint::Percentage(25),
        ])
        .split(chunks[1]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Cyan))
        .title(" LYRIX ")
        .title_alignment(Alignment::Center);

    let text = vec![
        Line::from(vec![
            Span::styled(format!("{} ", spinner), Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::styled(msg, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Fetching metadata & caching audio stream...",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let p = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center);

    f.render_widget(Clear, center_chunks[1]);
    f.render_widget(p, center_chunks[1]);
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
        .border_style(Style::default().fg(Color::Red))
        .title(" ERROR ")
        .title_alignment(Alignment::Center);

    let text = vec![
        Line::from(Span::styled("Playback Failed", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))),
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
            Constraint::Length(3), // Header
            Constraint::Min(8),    // Lyrics / Visualizer
            Constraint::Length(4), // Progress & Controls
        ])
        .split(area);

    render_header(f, main_layout[0], app);
    render_lyrics_or_visualizer(f, main_layout[1], app);
    render_footer(f, main_layout[2], app);
}

fn render_header(f: &mut Frame, area: Rect, app: &App) {
    let (title, artist) = if let Some(ref t) = app.track_info {
        (t.title.as_str(), t.artist.as_str())
    } else {
        ("Unknown Title", "Unknown Artist")
    };

    let status_span = if app.is_paused() {
        Span::styled(
            " ⏸ PAUSED ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            " ▶ PLAYING ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    };

    let vol_pct = (app.volume() * 100.0).round() as u32;
    let vol_span = Span::styled(
        format!(" 🔊 {:>3}% ", vol_pct),
        Style::default().fg(Color::Cyan),
    );

    let auto_scroll_span = if app.auto_scroll {
        if app.is_synced_lyrics {
            Span::styled(" [SYNC] ", Style::default().fg(Color::Green))
        } else {
            Span::styled(" [TEXT] ", Style::default().fg(Color::Cyan))
        }
    } else {
        Span::styled(" [MANUAL] ", Style::default().fg(Color::Yellow))
    };

    let header_line = Line::from(vec![
        status_span,
        Span::raw(" "),
        Span::styled("♪ ", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
        Span::styled(title, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled(format!(" — {}", artist), Style::default().fg(Color::Gray)),
        Span::raw("  "),
        auto_scroll_span,
        Span::raw(" "),
        vol_span,
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Cyan));

    let p = Paragraph::new(vec![header_line]).block(block);
    f.render_widget(p, area);
}

fn render_lyrics_or_visualizer(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" KARAOKE ")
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

    let mut lines_to_draw = Vec::new();

    for row in 0..h {
        let offset = row as i32 - center_row as i32;
        let line_target = scroll_base as i32 + offset;

        if line_target >= 0 && (line_target as usize) < app.lyrics.len() {
            let idx = line_target as usize;
            let lyric = &app.lyrics[idx];
            let is_current = Some(idx) == app.current_line_idx;

            let line = if is_current {
                Line::from(vec![
                    Span::styled("▶  ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        &lyric.text,
                        Style::default()
                            .fg(Color::Rgb(0, 255, 230))
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled("  ◀", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                ])
            } else if Some(idx) < app.current_line_idx {
                // Past lines: dimmed
                Line::from(vec![Span::styled(
                    &lyric.text,
                    Style::default().fg(Color::DarkGray),
                )])
            } else {
                // Upcoming lines
                Line::from(vec![Span::styled(
                    &lyric.text,
                    Style::default().fg(Color::Rgb(190, 195, 210)),
                )])
            };

            lines_to_draw.push(line);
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

    let bars = 36;
    let wave_chars = [" ", " ", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    let mut wave_str = String::new();

    for i in 0..bars {
        let val = if is_paused {
            2
        } else {
            let angle = (i as f64 * 0.3) + (pos_secs * 6.0);
            let sin_val = (angle.sin() + 1.0) / 2.0; // 0.0 to 1.0
            (sin_val * (wave_chars.len() - 1) as f64).round() as usize
        };
        wave_str.push_str(wave_chars[val.min(wave_chars.len() - 1)]);
    }

    let text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "No synced .lrc found for this track",
            Style::default().fg(Color::Yellow),
        )),
        Line::from(Span::styled(
            "Enjoying YouTube Audio Stream",
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(""),
        Line::from(Span::styled(
            wave_str,
            Style::default()
                .fg(Color::Rgb(0, 220, 255))
                .add_modifier(Modifier::BOLD),
        )),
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

    // 1. Progress Bar
    let current = app.current_position();
    let total = app.total_duration();

    let cur_str = format_duration(current);
    let tot_str = format_duration(total);

    let progress_ratio = if total.as_secs_f64() > 0.0 {
        (current.as_secs_f64() / total.as_secs_f64()).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let total_bar_width = (chunks[0].width as usize).saturating_sub(cur_str.len() + tot_str.len() + 6);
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
        Span::styled(format!(" {} ", cur_str), Style::default().fg(Color::Cyan)),
        Span::styled(bar, Style::default().fg(Color::Rgb(0, 255, 230))),
        Span::styled(format!(" {} ", tot_str), Style::default().fg(Color::DarkGray)),
    ]);

    f.render_widget(Paragraph::new(vec![progress_line]), chunks[0]);

    // 2. Controls Helper
    let controls_line = Line::from(vec![
        Span::styled("[Space]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled(" Play/Pause  ", Style::default().fg(Color::DarkGray)),
        Span::styled("[←/→]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled(" ±5s  ", Style::default().fg(Color::DarkGray)),
        Span::styled("[↑/↓]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled(" Vol  ", Style::default().fg(Color::DarkGray)),
        Span::styled("[k/j]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled(" Scroll  ", Style::default().fg(Color::DarkGray)),
        Span::styled("[c]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled(" Re-Sync  ", Style::default().fg(Color::DarkGray)),
        Span::styled("[r]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled(" Replay  ", Style::default().fg(Color::DarkGray)),
        Span::styled("[q]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled(" Quit", Style::default().fg(Color::DarkGray)),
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
