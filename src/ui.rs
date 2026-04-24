use ratatui::{
    prelude::*,
    style::{Color, Style},
    widgets::Paragraph,
};

use crate::logic::{countdown_cells, countdown_expired, current_time_cells, Cell};
use crate::models::{colon_pattern, digit_pattern, AppMode, AppState, DIGIT_HEIGHT};

pub fn draw(frame: &mut Frame, state: &AppState) {
    let area = frame.area();

    let (cells, color) = match state.mode {
        AppMode::Clock { show_seconds } => (
            current_time_cells(show_seconds),
            Color::Green,
        ),
        AppMode::Countdown { target, elapsed, is_paused } => {
            let expired = countdown_expired(target, elapsed);
            let color = if expired {
                if (state.last_tick.elapsed().as_millis() / 500) % 2 == 0 {
                    Color::Red
                } else {
                    Color::Yellow
                }
            } else if is_paused {
                Color::Gray
            } else {
                Color::Cyan
            };
            (countdown_cells(target, elapsed), color)
        }
    };

    let lines = render_cells(&cells);
    let text_width = lines
        .iter()
        .map(|l| l.chars().count() as u16)
        .max()
        .unwrap_or(0);
    let text_height = lines.len() as u16;

    let clock_x = area.x + area.width.saturating_sub(text_width) / 2;
    let reserved_below = 2u16;
    let clock_y =
        area.y + area.height.saturating_sub(text_height + reserved_below) / 2;

    let clock_area = Rect {
        x: clock_x,
        y: clock_y,
        width: text_width.min(area.width),
        height: text_height.min(area.height),
    };

    let styled: Vec<Line> = lines
        .into_iter()
        .map(|l| Line::from(Span::styled(l, Style::default().fg(color))))
        .collect();
    frame.render_widget(Paragraph::new(styled), clock_area);

    let status = mode_status(&state.mode);
    let status_area = Rect {
        x: area.x,
        y: area.y + area.height.saturating_sub(1),
        width: area.width,
        height: 1,
    };
    frame.render_widget(
        Paragraph::new(status)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::DarkGray)),
        status_area,
    );
}

fn render_cells(cells: &[Cell]) -> Vec<String> {
    let mut lines = vec![String::new(); DIGIT_HEIGHT];
    for (i, cell) in cells.iter().enumerate() {
        let pattern = match cell {
            Cell::Digit(d) => digit_pattern(*d),
            Cell::Colon => colon_pattern(),
        };
        for (row, seg) in pattern.iter().enumerate() {
            if i > 0 {
                lines[row].push(' ');
            }
            lines[row].push_str(seg);
        }
    }
    lines
}

fn mode_status(mode: &AppMode) -> String {
    match mode {
        AppMode::Clock { show_seconds } => {
            let sec = if *show_seconds { "on" } else { "off" };
            format!(
                "CLOCK   [c]lock  [t]imer  [s]econds:{sec}  [q]uit"
            )
        }
        AppMode::Countdown { is_paused, .. } => {
            let run = if *is_paused { "paused" } else { "running" };
            format!(
                "TIMER ({run})   [space] start/pause  [r]eset  [↑↓] min  [←→] sec  [c]lock  [q]uit"
            )
        }
    }
}
