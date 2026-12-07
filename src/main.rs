//! Standalone interactive Win32 preview window for `x3vice-dx12`.
//!
//! Run `cargo run --release` (or `x3vice-preview.exe`) to test every submenu,
//! theme, floating 320x180 Studio Preview PNG card, hotkey, and procedural UI
//! sound cue directly on desktop without attaching to a host game.

fn main() {
    x3vice_dx12::run_preview_window();
}
