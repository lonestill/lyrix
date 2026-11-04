use crate::app::{App, AppStatus};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph},
    Frame,
};
use std::time::Duration;

// ─── Clean, Understated Palette ──────────────────────────────────────────────
const C_DIM: Color = Color::Rgb(50, 55, 65);
const C_MUTED: Color = Color::Rgb(95, 105, 120);
const C_BODY: Color = Color::Rgb(150, 160, 175);
const C_BRIGHT: Color = Color::Rgb(240, 245, 250);
const C_ACCENT: Color = Color::Rgb(130, 200, 160); // Clean subtle sage green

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

// ─── Loading (Clean & Minimal) ───────────────────────────────────────────────
fn render_loading(f: &mut Frame, area: Rect, app: &App, msg: &str) {
    let spinners = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let spinner = spinners[(app.frame_count as usize / 3) % spinners.len()];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(45),
            Constraint::Length(3),
            Constraint::Percentage(45),
        ])
        .split(area);

    let text = vec![
        Line::from(vec![
            Span::styled(format!("{} ", spinner), Style::default().fg(C_ACCENT)),
            Span::styled(msg, Style::default().fg(C_BRIGHT)),
        ]),
        Line::from(Span::styled("fetching audio from YouTube", Style::default().fg(C_MUTED))),
    ];

    let p = Paragraph::new(text).alignment(Alignment::Center);
    f.render_widget(Clear, chunks[1]);
    f.render_widget(p, chunks[1]);
}

// ─── Cookies Prompt ──────────────────────────────────────────────────────────
fn render_cookies_prompt(f: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(40),
            Constraint::Length(5),
            Constraint::Percentage(40),
        ])
        .split(area);

    let text = vec![
        Line::from(Span::styled("YouTube requires sign-in (bot check or 18+).", Style::default().fg(C_BRIGHT))),
        Line::from(Span::styled("Import session cookies from Chrome?", Style::default().fg(C_BODY))),
        Line::from(""),
        Line::from(vec![
            Span::styled("y", Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)),
            Span::styled(" confirm   ", Style::default().fg(C_MUTED)),
            Span::styled("n", Style::default().fg(C_BRIGHT).add_modifier(Modifier::BOLD)),
            Span::styled(" cancel", Style::default().fg(C_MUTED)),
        ]),
    ];

    let p = Paragraph::new(text).alignment(Alignment::Center);
    f.render_widget(Clear, chunks[1]);
    f.render_widget(p, chunks[1]);
}

// ─── Error Screen ────────────────────────────────────────────────────────────
fn render_error(f: &mut Frame, area: Rect, err: &str) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(38),
            Constraint::Min(6),
            Constraint::Percentage(38),
        ])
        .split(area);

    let text = vec![
        Line::from(Span::styled("Playback Error", Style::default().fg(Color::Rgb(240, 90, 100)).add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(Span::styled(err, Style::default().fg(C_BODY))),
        Line::from(""),
        Line::from(Span::styled("press 'q' or Esc to exit", Style::default().fg(C_MUTED))),
    ];

    let p = Paragraph::new(text)
        .alignment(Alignment::Center)
        .wrap(ratatui::widgets::Wrap { trim: true });

    f.render_widget(Clear, chunks[1]);
    f.render_widget(p, chunks[1]);
}

// ─── Main Player ─────────────────────────────────────────────────────────────
fn render_player(f: &mut Frame, area: Rect, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top Header: Status + Track info
            Constraint::Length(1), // Blank separator
            Constraint::Min(6),    // Lyrics Canvas
            Constraint::Length(1), // Blank separator
            Constraint::Length(2), // Bottom Timeline + Keys
        ])
        .split(area);

    render_header(f, layout[0], app);
    render_lyrics(f, layout[2], app);
    render_footer(f, layout[4], app);
}

// ─── Header: 1 Clean Line ────────────────────────────────────────────────────
fn render_header(f: &mut Frame, area: Rect, app: &App) {
    let (title, artist) = if let Some(ref t) = app.track_info {
        (t.title.as_str(), t.artist.as_str())
    } else {
        ("Unknown Track", "Unknown Artist")
    };

    let status_icon = if app.is_paused() { "⏸" } else { "▶" };

    let mode_str = if app.auto_scroll {
        if app.is_synced_lyrics { "SYNC" } else { "PACED" }
    } else {
        "MANUAL"
    };

    let vol_pct = (app.volume() * 100.0).round() as u32;

    let line = Line::from(vec![
        Span::styled(format!("  {}  ", status_icon), Style::default().fg(C_ACCENT)),
        Span::styled(title, Style::default().fg(C_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled(format!(" — {}", artist), Style::default().fg(C_BODY)),
        Span::styled(format!("   [{}]   vol {}%", mode_str, vol_pct), Style::default().fg(C_MUTED)),
    ]);

    f.render_widget(Paragraph::new(vec![line]), area);
}

// ─── Lyrics Canvas: Focused, Pure, Zero Clutter ──────────────────────────────
fn render_lyrics(f: &mut Frame, area: Rect, app: &App) {
    if app.lyrics.is_empty() {
        let text = vec![
            Line::from(""),
            Line::from(Span::styled("No lyrics available for this track", Style::default().fg(C_MUTED))),
        ];
        f.render_widget(Paragraph::new(text).alignment(Alignment::Center), area);
        return;
    }

    let h = area.height as usize;
    if h == 0 {
        return;
    }

    let active_idx = app.current_line_idx.unwrap_or(0);
    let scroll_base = (active_idx as i32 + app.manual_scroll).max(0) as usize;

    // Fractional progress of current singing line
    let line_progress = if let Some(idx) = app.current_line_idx {
        let start = app.lyrics[idx].timestamp.as_secs_f64();
        let end = if idx + 1 < app.lyrics.len() {
            app.lyrics[idx + 1].timestamp.as_secs_f64()
        } else {
            start + 4.0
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

    let use_spacing = h >= 12;
    let step = if use_spacing { 2 } else { 1 };
    let center_row = h / 2;

    let mut lines_to_draw: Vec<Line> = vec![Line::from(""); h];

    // Active line
    if center_row < h && scroll_base < app.lyrics.len() {
        let lyric = &app.lyrics[scroll_base];
        let is_current = Some(scroll_base) == app.current_line_idx;

        if is_current {
            let chars: Vec<char> = lyric.text.chars().collect();
            let char_count = chars.len();
            let sung_count = ((char_count as f64 * line_progress).floor() as usize).min(char_count);

            let sung: String = chars[..sung_count].iter().collect();
            let unsung: String = chars[sung_count..].iter().collect();

            // Clean progressive text fill: sung in bold crisp white, unsung in muted gray
            lines_to_draw[center_row] = Line::from(vec![
                Span::styled(sung, Style::default().fg(C_BRIGHT).add_modifier(Modifier::BOLD)),
                Span::styled(unsung, Style::default().fg(C_MUTED)),
            ]);
        } else {
            lines_to_draw[center_row] = Line::from(Span::styled(&lyric.text, Style::default().fg(C_BRIGHT)));
        }
    }

    // Past lines (above center)
    let mut current_r = center_row as i32 - step;
    let mut dist = 1;
    while current_r >= 0 {
        let target_idx = scroll_base as i32 - dist;
        if target_idx >= 0 && (target_idx as usize) < app.lyrics.len() {
            let color = match dist {
                1 => Color::Rgb(90, 100, 115),
                2 => Color::Rgb(60, 68, 78),
                3 => Color::Rgb(40, 46, 54),
                _ => Color::Rgb(25, 30, 36),
            };
            lines_to_draw[current_r as usize] = Line::from(Span::styled(
                &app.lyrics[target_idx as usize].text,
                Style::default().fg(color),
            ));
        }
        current_r -= step;
        dist += 1;
    }

    // Upcoming lines (below center)
    let mut current_r = center_row + step as usize;
    let mut dist = 1;
    while current_r < h {
        let target_idx = scroll_base + dist;
        if target_idx < app.lyrics.len() {
            let color = match dist {
                1 => Color::Rgb(160, 172, 190), // Next line: readable slate
                2 => Color::Rgb(110, 120, 135),
                3 => Color::Rgb(70, 78, 90),
                4 => Color::Rgb(45, 52, 60),
                _ => Color::Rgb(25, 30, 36),
            };
            lines_to_draw[current_r] = Line::from(Span::styled(
                &app.lyrics[target_idx].text,
                Style::default().fg(color),
            ));
        }
        current_r += step as usize;
        dist += 1;
    }

    let p = Paragraph::new(lines_to_draw).alignment(Alignment::Center);
    f.render_widget(p, area);
}

// ─── Footer: Minimal Timeline + Keyboard Legend ──────────────────────────────
fn render_footer(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(area);

    let current = app.current_position();
    let total = app.total_duration();

    let cur_str = format_duration(current);
    let tot_str = format_duration(total);

    let progress_ratio = if total.as_secs_f64() > 0.0 {
        (current.as_secs_f64() / total.as_secs_f64()).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let total_bar_width = (chunks[0].width as usize).saturating_sub(cur_str.len() + tot_str.len() + 8);
    let filled_len = (progress_ratio * total_bar_width as f64).round() as usize;

    let filled_str = "━".repeat(filled_len.min(total_bar_width));
    let head_str = if filled_len < total_bar_width { "●" } else { "" };
    let empty_str = "─".repeat(total_bar_width.saturating_sub(filled_len + 1));

    let timeline = Line::from(vec![
        Span::styled(format!("  {} ", cur_str), Style::default().fg(C_BODY)),
        Span::styled(filled_str, Style::default().fg(C_BRIGHT)),
        Span::styled(head_str, Style::default().fg(C_ACCENT)),
        Span::styled(empty_str, Style::default().fg(C_DIM)),
        Span::styled(format!(" {}  ", tot_str), Style::default().fg(C_MUTED)),
    ]);

    f.render_widget(Paragraph::new(vec![timeline]), chunks[0]);

    // Simple lowercase, dim key legend
    let legend = Line::from(Span::styled(
        "  space: pause   ←/→: seek 5s   ↑/↓: volume   j/k: scroll   c: sync   q: quit",
        Style::default().fg(C_MUTED),
    ));

    f.render_widget(Paragraph::new(vec![legend]), chunks[1]);
}

fn format_duration(d: Duration) -> String {
    let secs = d.as_secs();
    let m = secs / 60;
    let s = secs % 60;
    format!("{:02}:{:02}", m, s)
}
