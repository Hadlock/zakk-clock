TUI Desk Clock App Implementation Plan

Core Architecture

Framework: ratatui (TUI) + crossterm (event handling) + chrono (time)
State Management: App state enum for modes, shared time data
Rendering: Custom large numeral renderer using character blocks
Layout: Dynamic centering based on terminal dimensions
Key Components

1. Display System

Large Numerals: 5x3 character block patterns for digits 0-9
Example for "8":
 _ 
| |
 _ 
| |
|_|
Time Formatting: Convert HH:MM:SS to block representation
Centering Logic: Calculate padding based on terminal width/height
Separator Handling: Special rendering for colons between time components
2. Mode Management

enum AppMode {
    Clock { show_seconds: bool },
    Countdown {
        target_time: Duration,
        elapsed: Duration,
        is_paused: bool
    }
}

struct AppState {
    mode: AppMode,
    terminal_size: (u16, u16),
    last_tick: Instant
}
3. Event Handling

Keyboard Input:
c: Switch to clock mode
t: Switch to countdown mode
In countdown: space (start/pause), r (reset), ↑↓←→ (adjust time)
Terminal Resize: Update dimensions and re-center display
Tick Events: Update time display every second
4. Mode-Specific Logic

Clock Mode:

Get current time via chrono::Local::now()
Format as HH:MM:SS (optional seconds toggle)
Render using large numeral system
Countdown Mode:

Store target duration (default: 25 minutes)
Calculate remaining = target - elapsed
Handle start/pause/reset logic
Visual indicator when time expires (flash/color change)
5. Implementation Steps

Project Setup
Confirm dependencies in Cargo.toml (ratatui, crossterm, chrono)
Create basic app structure with event loop
Numeral Rendering
Define digit patterns as 2D character arrays
Implement render_digit(digit: u8) -> Vec<String>
Create render_time(time: &NaiveTime) -> Vec<String>
Layout Engine
Get terminal size from ratatui
Calculate vertical/horizontal padding for centering
Compose final frame with centered time display
Clock Mode Implementation
Integrate chrono for current time
Wire to rendering system
Test basic display and updating
Countdown Mode
Add countdown state to AppState
Implement start/pause/reset logic
Add time adjustment controls
Handle expiration state
Input System
Map keyboard events to mode/actions
Implement state transitions
Add visual feedback for active controls
Polish
Add color/theme support (optional)
Improve numeral aesthetics
Add configuration persistence (optional)
Test resize handling and edge cases
Files Structure

src/
  main.rs        # App entry point, event loop
  ui.rs          # Rendering components, layout logic
  logic.rs       # Time calculations, state transitions
  models.rs      # AppState, AppMode, digit patterns
Open Questions for Refinement

Preferred numeral style: classic block, 7-segment, or custom design?
Countdown default duration and adjustment granularity?
Desired feedback when timer completes (visual/sound)?
Additional modes beyond clock/countdown (stopwatch, alarm)?
This plan provides a foundation that satisfies core requirements: responsive terminal sizing, centered large numerals, and dual-mode functionality. Implementation can begin with the numeral renderer and basic clock display, then incrementally add features.
