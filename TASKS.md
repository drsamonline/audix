# TASKS: AUDIX

- [x] Initialize `Cargo.toml` (`eframe`, `opt-level = "z"`, `lto = true`, `strip = true`).
- [x] Implement `core/linux.rs` (`pactl` parser + volume/mute) and `core/windows.rs` (persistent WASAPI).
- [x] Implement `cli.rs` (`list`, `set <app> <pct>`, `mute <app>`).
- [x] Implement `ui.rs` (`eframe` horizontal sliders, mute buttons, refresh).
- [x] Write unit tests for `pactl` parsing and `0..=100` clamping.
- [x] Run `cargo test` and `cargo build --release`.
