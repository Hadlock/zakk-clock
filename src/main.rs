mod logic;
mod models;
mod ui;

use std::io;
use std::time::{Duration, Instant};

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::models::{AppMode, AppState};

const TICK_RATE: Duration = Duration::from_millis(100);
const DEFAULT_COUNTDOWN: Duration = Duration::from_secs(25 * 60);

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut state = AppState::new();
    let res = run_app(&mut terminal, &mut state);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    res
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    state: &mut AppState,
) -> io::Result<()> {
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| ui::draw(f, state))?;

        let timeout = TICK_RATE.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    handle_key(key.code, state);
                }
                Event::Resize(w, h) => {
                    state.terminal_size = (w, h);
                }
                _ => {}
            }
        }

        if last_tick.elapsed() >= TICK_RATE {
            let delta = last_tick.elapsed();
            tick(state, delta);
            last_tick = Instant::now();
        }

        if state.should_quit {
            return Ok(());
        }
    }
}

fn handle_key(code: KeyCode, state: &mut AppState) {
    match code {
        KeyCode::Char('q') | KeyCode::Esc => state.should_quit = true,
        KeyCode::Char('c') => {
            state.mode = AppMode::Clock { show_seconds: true };
        }
        KeyCode::Char('t') => {
            state.mode = AppMode::Countdown {
                target: DEFAULT_COUNTDOWN,
                elapsed: Duration::ZERO,
                is_paused: true,
            };
        }
        KeyCode::Char('s') => {
            if let AppMode::Clock { show_seconds } = &mut state.mode {
                *show_seconds = !*show_seconds;
            }
        }
        KeyCode::Char(' ') => {
            if let AppMode::Countdown {
                is_paused,
                elapsed,
                target,
            } = &mut state.mode
            {
                if *elapsed >= *target {
                    *elapsed = Duration::ZERO;
                    *is_paused = false;
                } else {
                    *is_paused = !*is_paused;
                }
            }
        }
        KeyCode::Char('r') => {
            if let AppMode::Countdown {
                elapsed, is_paused, ..
            } = &mut state.mode
            {
                *elapsed = Duration::ZERO;
                *is_paused = true;
            }
        }
        KeyCode::Up => adjust_target(state, Duration::from_secs(60), true),
        KeyCode::Down => adjust_target(state, Duration::from_secs(60), false),
        KeyCode::Right => adjust_target(state, Duration::from_secs(1), true),
        KeyCode::Left => adjust_target(state, Duration::from_secs(1), false),
        _ => {}
    }
}

fn adjust_target(state: &mut AppState, delta: Duration, up: bool) {
    if let AppMode::Countdown {
        target, elapsed, ..
    } = &mut state.mode
    {
        if up {
            *target = target.saturating_add(delta);
        } else {
            *target = target.saturating_sub(delta);
        }
        if *target == Duration::ZERO {
            *target = Duration::from_secs(1);
        }
        if *elapsed > *target {
            *elapsed = *target;
        }
    }
}

fn tick(state: &mut AppState, delta: Duration) {
    state.last_tick = Instant::now();
    if let AppMode::Countdown {
        elapsed,
        is_paused,
        target,
    } = &mut state.mode
    {
        if !*is_paused && *elapsed < *target {
            *elapsed = (*elapsed + delta).min(*target);
        }
    }
}
