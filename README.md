# zakk-clock

A terminal UI desk clock and countdown timer written in Rust, rendered with
large 7-segment-style block numerals. Centers itself in the terminal and
re-centers on resize.

## Features

- **Clock mode** — current local time as `HH:MM:SS` (seconds toggleable).
- **Countdown mode** — default 25-minute Pomodoro. Adjustable on the fly.
- **Responsive layout** — digits re-center on terminal resize.
- **Visual alarm** — flashing red/yellow when the countdown hits zero.

## Build & run

```sh
cargo run --release
```

A prebuilt binary lands at `target/release/zakk-clock`.

## Keys

| Key        | Action                                   |
|------------|------------------------------------------|
| `c`        | Clock mode                               |
| `t`        | Countdown timer mode                     |
| `s`        | Toggle seconds (clock mode)              |
| `space`    | Start / pause countdown (restart if expired) |
| `r`        | Reset countdown                          |
| `↑` / `↓`  | Adjust target by ±1 minute               |
| `→` / `←`  | Adjust target by ±1 second               |
| `q` / Esc  | Quit                                     |

## Architecture

```
src/
  main.rs      App entry, terminal setup, event loop
  ui.rs        Rendering, layout, centering
  logic.rs     Time cells for clock/countdown
  models.rs    AppState, AppMode, digit patterns
```

Digits are 5 rows × 3 columns of ASCII, colons are two dots, joined with a
one-column gap between glyphs. See `PLAN.md` for the original design notes.

## License

MIT. See `LICENSE`.
