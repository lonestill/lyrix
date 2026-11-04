use crate::app::{App, AppStatus};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph},
    Frame,
};
use std::time::Duration;

// ─── Cyberpunk / Teenage Engineering Palette ────────────────────────────────
const C_BORDER_DIM: Color = Color::Rgb(38, 45, 60);
const C_TEXT_MUTED: Color = Color::Rgb(85, 98, 120);
const C_TEXT_BODY: Color = Color::Rgb(140, 155, 180);
const C_TEXT_BRIGHT: Color = Color::Rgb(230, 238, 250);
const C_ACCENT_MINT: Color = Color::Rgb(45, 235, 180);   // Glowing Mint
const C_ACCENT_CYAN: Color = Color::Rgb(56, 189, 248);   // Electric Sky
const C_ACCENT_GOLD: Color = Color::Rgb(255, 205, 55);   // Sunset Amber
const C_ACCENT_ROSE: Color = Color::Rgb(244, 63, 94);    // Warning Rose
const C_ACCENT_PURPLE: Color = Color::Rgb(168, 85, 247); // Bass Harmonic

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
            render_deck(f, size, app);
        }
    }
}

// ─── Loading State ───────────────────────────────────────────────────────────
fn render_loading(f: &mut Frame, area: Rect, app: &App, msg: &str) {
    let spinners = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let spinner = spinners[(app.frame_count as usize / 2) % spinners.len()];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(35),
            Constraint::Length(9),
            Constraint::Percentage(35),
        ])
        .split(area);

    let center = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(18),
            Constraint::Percentage(64),
            Constraint::Percentage(18),
        ])
        .split(chunks[1]);

    // Live pulsing sine wave for loading
    let wave_chars = [" ", " ", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    let mut wave_spans = Vec::new();
    let phase = (app.frame_count as f64) * 0.2;
    for i in 0..42 {
        let val = (((i as f64 * 0.35 + phase).sin() + 1.0) * 0.5 * (wave_chars.len() - 1) as f64).round() as usize;
        let ch = wave_chars[val.min(wave_chars.len() - 1)];
        let color = if i < 14 {
            C_ACCENT_PURPLE
        } else if i < 28 {
            C_ACCENT_CYAN
        } else {
            C_ACCENT_MINT
        };
        wave_spans.push(Span::styled(ch, Style::default().fg(color)));
    }

    let text = vec![
        Line::from(vec![
            Span::styled(format!(" {} ", spinner), Style::default().fg(C_ACCENT_MINT).add_modifier(Modifier::BOLD)),
            Span::styled("LYRIX // HI-FI AUDIO ENGINE", Style::default().fg(C_TEXT_BRIGHT).add_modifier(Modifier::BOLD)),
            Span::styled(" [STREAMING BUFFER]", Style::default().fg(C_TEXT_MUTED)),
        ]),
        Line::from(Span::styled("─".repeat(50), Style::default().fg(C_BORDER_DIM))),
        Line::from(""),
        Line::from(Span::styled(msg, Style::default().fg(Color::White).add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(wave_spans),
        Line::from(""),
        Line::from(Span::styled("establishing low-latency lossless CoreAudio stream...", Style::default().fg(C_TEXT_MUTED))),
    ];

    let p = Paragraph::new(text).alignment(Alignment::Center);
    f.render_widget(Clear, center[1]);
    f.render_widget(p, center[1]);
}

// ─── Cookies Prompt ──────────────────────────────────────────────────────────
fn render_cookies_prompt(f: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(32),
            Constraint::Length(8),
            Constraint::Percentage(32),
        ])
        .split(area);

    let center = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(18),
            Constraint::Percentage(64),
            Constraint::Percentage(18),
        ])
        .split(chunks[1]);

    let text = vec![
        Line::from(vec![
            Span::styled("● ", Style::default().fg(C_ACCENT_GOLD).add_modifier(Modifier::BOLD)),
            Span::styled("YOUTUBE AUTHENTICATION REQUIRED", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(Span::styled("────────────────────────────────────────────────────────", Style::default().fg(C_BORDER_DIM))),
        Line::from(Span::styled(
            "This stream requires authorization (bot check or 18+ restriction).",
            Style::default().fg(C_TEXT_BODY),
        )),
        Line::from(Span::styled(
            "Import existing session cookies from Chrome?",
            Style::default().fg(C_ACCENT_CYAN),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(" [y] Confirm Chrome ", Style::default().fg(Color::Black).bg(C_ACCENT_MINT).add_modifier(Modifier::BOLD)),
            Span::raw("   "),
            Span::styled(" [n] Cancel ", Style::default().fg(Color::White).bg(C_BORDER_DIM)),
        ]),
    ];

    let p = Paragraph::new(text).alignment(Alignment::Center);
    f.render_widget(Clear, center[1]);
    f.render_widget(p, center[1]);
}

// ─── Error Screen ────────────────────────────────────────────────────────────
fn render_error(f: &mut Frame, area: Rect, err: &str) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Min(8),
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

    let text = vec![
        Line::from(vec![
            Span::styled("✕  ", Style::default().fg(C_ACCENT_ROSE).add_modifier(Modifier::BOLD)),
            Span::styled("PLAYBACK ERROR", Style::default().fg(C_ACCENT_ROSE).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(Span::styled("───────────────────────────────────────────────────────", Style::default().fg(C_BORDER_DIM))),
        Line::from(""),
        Line::from(Span::styled(err, Style::default().fg(Color::White))),
        Line::from(""),
        Line::from(Span::styled("press 'q' or Esc to exit", Style::default().fg(C_TEXT_MUTED))),
    ];

    let p = Paragraph::new(text)
        .alignment(Alignment::Center)
        .wrap(ratatui::widgets::Wrap { trim: true });

    f.render_widget(Clear, center[1]);
    f.render_widget(p, center[1]);
}

// ─── Main Studio Deck ────────────────────────────────────────────────────────
fn render_deck(f: &mut Frame, area: Rect, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Top Deck: Metadata + Equalizer Spectrum
            Constraint::Length(1), // Sleek divider
            Constraint::Min(8),    // Center: Lyrics / Stage
            Constraint::Length(1), // Sleek divider
            Constraint::Length(2), // Bottom Dock: Timeline + Keys
        ])
        .split(area);

    render_header_deck(f, layout[0], app);
    render_divider(f, layout[1]);
    render_stage(f, layout[2], app);
    render_divider(f, layout[3]);
    render_bottom_dock(f, layout[4], app);
}

fn render_divider(f: &mut Frame, area: Rect) {
    let w = area.width as usize;
    let rule = "─".repeat(w);
    let p = Paragraph::new(Line::from(Span::styled(rule, Style::default().fg(C_BORDER_DIM))));
    f.render_widget(p, area);
}

// ─── Header Deck (Track Info + Live Equalizer) ───────────────────────────────
fn render_header_deck(f: &mut Frame, area: Rect, app: &App) {
    let (title, artist) = if let Some(ref t) = app.track_info {
        (t.title.as_str(), t.artist.as_str())
    } else {
        ("Unknown Track", "Unknown Artist")
    };

    let is_paused = app.is_paused();
    let pos_secs = app.current_position().as_secs_f64();

    // Line 1: Status Pill + Track Title & Artist + Audio Badges
    let status_pill = if is_paused {
        Span::styled(" ⏸ PAUSE ", Style::default().fg(Color::Black).bg(C_ACCENT_GOLD).add_modifier(Modifier::BOLD))
    } else {
        Span::styled(" ⏵ PLAY ", Style::default().fg(Color::Black).bg(C_ACCENT_MINT).add_modifier(Modifier::BOLD))
    };

    let mode_badge = if app.auto_scroll {
        if app.is_synced_lyrics {
            Span::styled(" [SYNC] ", Style::default().fg(C_ACCENT_MINT).add_modifier(Modifier::BOLD))
        } else {
            Span::styled(" [PACED] ", Style::default().fg(C_ACCENT_CYAN))
        }
    } else {
        Span::styled(" [MANUAL] ", Style::default().fg(C_ACCENT_GOLD))
    };

    let vol_pct = (app.volume() * 100.0).round() as u32;
    let vol_bars = (vol_pct / 20).min(5);
    let vol_str = format!("VOL [{}{}] {:>2}%", "■".repeat(vol_bars as usize), "·".repeat((5 - vol_bars) as usize), vol_pct);
    let vol_span = Span::styled(vol_str, Style::default().fg(C_ACCENT_CYAN));

    let line1 = Line::from(vec![
        status_pill,
        Span::raw("  "),
        Span::styled(title, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled(format!("  —  {}", artist), Style::default().fg(C_TEXT_BODY)),
        Span::raw("   "),
        mode_badge,
        Span::raw(" "),
        vol_span,
        Span::styled("  44.1kHz • CoreAudio", Style::default().fg(C_TEXT_MUTED)),
    ]);

    // Line 2: Stereo VU Meter on Left + Multi-Band Live Spectrum Analyzer across Center
    let mut line2_spans = Vec::new();

    // Stereo dB meters
    let vu_left = if is_paused { 2 } else { (2.0 + (pos_secs * 8.0).sin().abs() * 7.0 + (pos_secs * 16.0).cos().abs() * 3.0) as usize };
    let vu_right = if is_paused { 2 } else { (2.0 + (pos_secs * 9.5).cos().abs() * 7.0 + (pos_secs * 13.0).sin().abs() * 3.0) as usize };

    let l_bars = "▰".repeat(vu_left.min(10));
    let l_empty = "▱".repeat(10_usize.saturating_sub(vu_left));
    let r_bars = "▰".repeat(vu_right.min(10));
    let r_empty = "▱".repeat(10_usize.saturating_sub(vu_right));

    let l_color = if vu_left > 8 { C_ACCENT_ROSE } else if vu_left > 6 { C_ACCENT_GOLD } else { C_ACCENT_MINT };
    let r_color = if vu_right > 8 { C_ACCENT_ROSE } else if vu_right > 6 { C_ACCENT_GOLD } else { C_ACCENT_MINT };

    line2_spans.push(Span::styled(" L ", Style::default().fg(C_TEXT_MUTED).add_modifier(Modifier::BOLD)));
    line2_spans.push(Span::styled(l_bars, Style::default().fg(l_color)));
    line2_spans.push(Span::styled(l_empty, Style::default().fg(C_BORDER_DIM)));
    line2_spans.push(Span::styled("   R ", Style::default().fg(C_TEXT_MUTED).add_modifier(Modifier::BOLD)));
    line2_spans.push(Span::styled(r_bars, Style::default().fg(r_color)));
    line2_spans.push(Span::styled(r_empty, Style::default().fg(C_BORDER_DIM)));
    line2_spans.push(Span::styled("   │  ", Style::default().fg(C_BORDER_DIM)));

    // Live 36-band Multi-Frequency Spectrum Analyzer
    let wave_chars = [" ", " ", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    let num_bands = (area.width as usize).saturating_sub(44).clamp(16, 56);
    let frame_t = app.frame_count as f64 * 0.12;

    for i in 0..num_bands {
        let val = if is_paused {
            1
        } else {
            let fi = i as f64;
            // Bass thump (low bands)
            let bass = if i < 8 {
                ((pos_secs * 4.2).sin().powi(4) * 5.0) as usize
            } else {
                0
            };
            // Vocal / Harmonic wave (mid bands)
            let mid = ((fi * 0.35 + frame_t).sin() * 2.5 + (fi * 0.6 - frame_t * 1.5).cos() * 2.0 + 3.0) as usize;
            // Shimmer (high bands)
            let high = if i > 24 {
                ((frame_t * 3.0 + fi * 0.8).sin().abs() * 3.0) as usize
            } else {
                0
            };
            (bass + mid + high).min(wave_chars.len() - 1)
        };

        let ch = wave_chars[val];
        // Spectral gradient from Bass (purple) -> Mids (gold) -> Highs (cyan/mint)
        let ratio = i as f64 / num_bands as f64;
        let color = if ratio < 0.25 {
            C_ACCENT_PURPLE
        } else if ratio < 0.50 {
            C_ACCENT_ROSE
        } else if ratio < 0.75 {
            C_ACCENT_GOLD
        } else {
            C_ACCENT_MINT
        };

        line2_spans.push(Span::styled(ch, Style::default().fg(color)));
    }

    let p = Paragraph::new(vec![line1, Line::from(line2_spans)]);
    f.render_widget(p, area);
}

// ─── Center Stage (Karaoke Lyrics Canvas) ────────────────────────────────────
fn render_stage(f: &mut Frame, area: Rect, app: &App) {
    if app.lyrics.is_empty() {
        render_fullscreen_visualizer(f, area, app);
        return;
    }

    let h = area.height as usize;
    if h == 0 {
        return;
    }

    let active_idx = app.current_line_idx.unwrap_or(0);
    let scroll_base = (active_idx as i32 + app.manual_scroll).max(0) as usize;

    // Calculate micro-progress within active line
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

    // Use breathing room if height permits
    let use_breathing_room = h >= 14;
    let step = if use_breathing_room { 2 } else { 1 };
    let center_row = h / 2;

    let mut lines_to_draw: Vec<Line> = vec![Line::from(""); h];

    // Draw active line and underline runner
    if center_row < h && scroll_base < app.lyrics.len() {
        let lyric = &app.lyrics[scroll_base];
        let is_current = Some(scroll_base) == app.current_line_idx;

        if is_current {
            // ACTIVE LINE: Fluid Progressive Character Illumination
            let chars: Vec<char> = lyric.text.chars().collect();
            let char_count = chars.len();
            let sung_count = ((char_count as f64 * line_progress).floor() as usize).min(char_count);

            let sung_text: String = chars[..sung_count].iter().collect();
            let current_char: String = if sung_count < char_count {
                chars[sung_count].to_string()
            } else {
                String::new()
            };
            let unsung_text: String = if sung_count < char_count {
                chars[(sung_count + 1)..].iter().collect()
            } else {
                String::new()
            };

            // Flanking micro-equalizer pips
            let left_pip = " ▃▅█ ";
            let right_pip = " █▅▃ ";

            lines_to_draw[center_row] = Line::from(vec![
                Span::styled(left_pip, Style::default().fg(C_ACCENT_MINT).add_modifier(Modifier::BOLD)),
                Span::styled(sung_text, Style::default().fg(C_ACCENT_MINT).add_modifier(Modifier::BOLD)),
                Span::styled(current_char, Style::default().fg(Color::White).add_modifier(Modifier::BOLD | Modifier::UNDERLINED)),
                Span::styled(unsung_text, Style::default().fg(C_TEXT_BODY)),
                Span::styled(right_pip, Style::default().fg(C_ACCENT_MINT).add_modifier(Modifier::BOLD)),
            ]);

            // Vocal line progress track directly below active line
            if use_breathing_room && center_row + 1 < h {
                let track_width = (char_count.clamp(14, 40)) as usize;
                let bead_pos = ((track_width as f64 * line_progress).round() as usize).min(track_width);
                let mut track = String::new();
                for i in 0..track_width {
                    if i == bead_pos {
                        track.push('●');
                    } else if i < bead_pos {
                        track.push('━');
                    } else {
                        track.push('─');
                    }
                }
                lines_to_draw[center_row + 1] = Line::from(Span::styled(
                    format!("  {}  ", track),
                    Style::default().fg(if is_current { C_ACCENT_CYAN } else { C_BORDER_DIM }),
                ));
            }
        } else {
            lines_to_draw[center_row] = Line::from(Span::styled(&lyric.text, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)));
        }
    }

    // Draw past lines (above center)
    let mut current_r = center_row as i32 - step;
    let mut dist = 1;
    while current_r >= 0 {
        let target_idx = scroll_base as i32 - dist;
        if target_idx >= 0 && (target_idx as usize) < app.lyrics.len() {
            let color = match dist {
                1 => Color::Rgb(100, 115, 135),
                2 => Color::Rgb(65, 75, 90),
                3 => Color::Rgb(42, 50, 62),
                _ => Color::Rgb(26, 30, 40),
            };
            lines_to_draw[current_r as usize] = Line::from(Span::styled(
                &app.lyrics[target_idx as usize].text,
                Style::default().fg(color),
            ));
        }
        current_r -= step;
        dist += 1;
    }

    // Draw upcoming lines (below center)
    let offset_below = if use_breathing_room { 2 } else { 1 };
    let mut current_r = center_row + offset_below;
    let mut dist = 1;
    while current_r < h {
        let target_idx = scroll_base + dist;
        if target_idx < app.lyrics.len() {
            if dist == 1 {
                // "UP NEXT" line highlighted in crisp readable platinum
                lines_to_draw[current_r] = Line::from(vec![
                    Span::styled("·  ", Style::default().fg(C_TEXT_MUTED)),
                    Span::styled(
                        &app.lyrics[target_idx].text,
                        Style::default().fg(C_TEXT_BRIGHT),
                    ),
                ]);
            } else {
                let color = match dist {
                    2 => Color::Rgb(125, 138, 155),
                    3 => Color::Rgb(75, 85, 100),
                    4 => Color::Rgb(45, 52, 64),
                    _ => Color::Rgb(26, 30, 40),
                };
                lines_to_draw[current_r] = Line::from(Span::styled(
                    &app.lyrics[target_idx].text,
                    Style::default().fg(color),
                ));
            }
        }
        current_r += step as usize;
        dist += 1;
    }

    let p = Paragraph::new(lines_to_draw).alignment(Alignment::Center);
    f.render_widget(p, area);
}

// ─── Fullscreen Visualizer (When No Lyrics Found) ─────────────────────────────
fn render_fullscreen_visualizer(f: &mut Frame, area: Rect, app: &App) {
    let pos_secs = app.current_position().as_secs_f64();
    let is_paused = app.is_paused();
    let frame_t = app.frame_count as f64 * 0.15;

    let bars = (area.width as usize).saturating_sub(12).clamp(24, 72);
    let wave_chars = [" ", " ", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    let mut spans = Vec::new();

    for i in 0..bars {
        let val = if is_paused {
            2
        } else {
            let fi = i as f64;
            let a1 = (fi * 0.22) + (pos_secs * 6.5) + frame_t;
            let a2 = (fi * 0.14) - (pos_secs * 3.8);
            let combined = (a1.sin() + a2.cos() + 2.0) / 4.0;
            (combined * (wave_chars.len() - 1) as f64).round() as usize
        };
        let ch = wave_chars[val.min(wave_chars.len() - 1)];

        let ratio = i as f64 / bars as f64;
        let color = if ratio < 0.25 {
            C_ACCENT_PURPLE
        } else if ratio < 0.50 {
            C_ACCENT_ROSE
        } else if ratio < 0.75 {
            C_ACCENT_GOLD
        } else {
            C_ACCENT_MINT
        };

        spans.push(Span::styled(ch, Style::default().fg(color).add_modifier(Modifier::BOLD)));
    }

    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("◈  ", Style::default().fg(C_ACCENT_MINT).add_modifier(Modifier::BOLD)),
            Span::styled("PURE AUDIO STREAM", Style::default().fg(C_TEXT_BRIGHT).add_modifier(Modifier::BOLD)),
            Span::styled("  ◈", Style::default().fg(C_ACCENT_MINT).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(Span::styled("No synchronized lyrics file found for this track", Style::default().fg(C_TEXT_MUTED))),
        Line::from(""),
        Line::from(""),
        Line::from(spans),
        Line::from(""),
        Line::from(Span::styled("Enjoying direct lossless audio stream via CoreAudio", Style::default().fg(C_TEXT_BODY))),
    ];

    let p = Paragraph::new(text).alignment(Alignment::Center);
    f.render_widget(p, area);
}

// ─── Bottom Dock (Scrubber Timeline + Controls) ──────────────────────────────
fn render_bottom_dock(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(area);

    let current = app.current_position();
    let total = app.total_duration();

    let cur_str = format_duration(current);
    let tot_str = format_duration(total);
    let rem_secs = total.as_secs().saturating_sub(current.as_secs());
    let rem_str = format!("-{}", format_duration(Duration::from_secs(rem_secs)));

    let progress_ratio = if total.as_secs_f64() > 0.0 {
        (current.as_secs_f64() / total.as_secs_f64()).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let total_bar_width = (chunks[0].width as usize).saturating_sub(cur_str.len() + tot_str.len() + rem_str.len() + 12);
    let filled_len = (progress_ratio * total_bar_width as f64).round() as usize;

    let mut bar_spans = Vec::new();
    let filled_str = "━".repeat(filled_len.min(total_bar_width));
    let head_str = if filled_len < total_bar_width { "●" } else { "" };
    let empty_str = "─".repeat(total_bar_width.saturating_sub(filled_len + 1));

    bar_spans.push(Span::styled(format!("  {} ", cur_str), Style::default().fg(C_ACCENT_MINT).add_modifier(Modifier::BOLD)));
    bar_spans.push(Span::styled(filled_str, Style::default().fg(C_ACCENT_MINT)));
    bar_spans.push(Span::styled(head_str, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)));
    bar_spans.push(Span::styled(empty_str, Style::default().fg(C_BORDER_DIM)));
    bar_spans.push(Span::styled(format!(" {} ", tot_str), Style::default().fg(C_TEXT_BRIGHT)));
    bar_spans.push(Span::styled(format!("({})  ", rem_str), Style::default().fg(C_TEXT_MUTED)));

    f.render_widget(Paragraph::new(vec![Line::from(bar_spans)]), chunks[0]);

    // Keybindings Legend in modern compact pill style
    let legend = Line::from(vec![
        Span::styled(" [SPACE] ", Style::default().fg(C_TEXT_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled("Pause  •  ", Style::default().fg(C_TEXT_MUTED)),
        Span::styled(" [←/→] ", Style::default().fg(C_TEXT_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled("±5s  •  ", Style::default().fg(C_TEXT_MUTED)),
        Span::styled(" [↑/↓] ", Style::default().fg(C_TEXT_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled("Vol  •  ", Style::default().fg(C_TEXT_MUTED)),
        Span::styled(" [J/K] ", Style::default().fg(C_TEXT_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled("Scroll  •  ", Style::default().fg(C_TEXT_MUTED)),
        Span::styled(" [C] ", Style::default().fg(C_TEXT_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled("Sync  •  ", Style::default().fg(C_TEXT_MUTED)),
        Span::styled(" [R] ", Style::default().fg(C_TEXT_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled("Replay  •  ", Style::default().fg(C_TEXT_MUTED)),
        Span::styled(" [Q] ", Style::default().fg(C_TEXT_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled("Quit", Style::default().fg(C_TEXT_MUTED)),
    ]);

    f.render_widget(Paragraph::new(vec![legend]).alignment(Alignment::Center), chunks[1]);
}

fn format_duration(d: Duration) -> String {
    let secs = d.as_secs();
    let m = secs / 60;
    let s = secs % 60;
    format!("{:02}:{:02}", m, s)
}
