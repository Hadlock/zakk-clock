use chrono::{Local, Timelike};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cell {
    Digit(u8),
    Colon,
}

pub fn current_time_cells(show_seconds: bool) -> Vec<Cell> {
    let now = Local::now();
    let h = now.hour() as u8;
    let m = now.minute() as u8;
    let s = now.second() as u8;

    let mut cells = vec![
        Cell::Digit(h / 10),
        Cell::Digit(h % 10),
        Cell::Colon,
        Cell::Digit(m / 10),
        Cell::Digit(m % 10),
    ];

    if show_seconds {
        cells.push(Cell::Colon);
        cells.push(Cell::Digit(s / 10));
        cells.push(Cell::Digit(s % 10));
    }

    cells
}

pub fn countdown_cells(target: Duration, elapsed: Duration) -> Vec<Cell> {
    let remaining = target.saturating_sub(elapsed);
    let total_secs = remaining.as_secs();
    let h = (total_secs / 3600) as u8;
    let m = ((total_secs % 3600) / 60) as u8;
    let s = (total_secs % 60) as u8;

    if h > 0 {
        vec![
            Cell::Digit(h / 10),
            Cell::Digit(h % 10),
            Cell::Colon,
            Cell::Digit(m / 10),
            Cell::Digit(m % 10),
            Cell::Colon,
            Cell::Digit(s / 10),
            Cell::Digit(s % 10),
        ]
    } else {
        vec![
            Cell::Digit(m / 10),
            Cell::Digit(m % 10),
            Cell::Colon,
            Cell::Digit(s / 10),
            Cell::Digit(s % 10),
        ]
    }
}

pub fn countdown_expired(target: Duration, elapsed: Duration) -> bool {
    elapsed >= target
}
