use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppMode {
    Clock {
        show_seconds: bool,
    },
    Countdown {
        target: Duration,
        elapsed: Duration,
        is_paused: bool,
    },
}

pub struct AppState {
    pub mode: AppMode,
    pub terminal_size: (u16, u16),
    pub last_tick: Instant,
    pub should_quit: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            mode: AppMode::Clock { show_seconds: true },
            terminal_size: (80, 24),
            last_tick: Instant::now(),
            should_quit: false,
        }
    }
}

pub const DIGIT_HEIGHT: usize = 5;

pub fn digit_pattern(d: u8) -> [&'static str; DIGIT_HEIGHT] {
    match d {
        0 => [" _ ", "| |", "| |", "| |", "|_|"],
        1 => ["   ", "  |", "  |", "  |", "  |"],
        2 => [" _ ", "  |", " _ ", "|  ", "|_ "],
        3 => [" _ ", "  |", " _ ", "  |", " _|"],
        4 => ["   ", "| |", "|_|", "  |", "  |"],
        5 => [" _ ", "|  ", " _ ", "  |", " _|"],
        6 => [" _ ", "|  ", " _ ", "| |", "|_|"],
        7 => [" _ ", "  |", "  |", "  |", "  |"],
        8 => [" _ ", "| |", " _ ", "| |", "|_|"],
        9 => [" _ ", "| |", " _ ", "  |", " _|"],
        _ => ["   ", "   ", "   ", "   ", "   "],
    }
}

pub fn colon_pattern() -> [&'static str; DIGIT_HEIGHT] {
    ["   ", " o ", "   ", " o ", "   "]
}
