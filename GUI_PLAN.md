# GUI_PLAN: AUDIX (`eframe` / `egui` Per-App Audio Mixer)

**Skill Applied:** `rust-gui-architect` (`egui` / `eframe`)

## 1. Threading & Zero-Clone Architecture
- **Worker Thread (`std::thread` + `std::sync::mpsc`):** Hosts the persistent Windows WASAPI bridge / Linux `pactl` runner; receives `SetVolume(id, pct)` / `ToggleMute(id)` commands and emits `Vec<AudioSession>` updates every `2000ms` (or on `Refresh`), calling `ctx.request_repaint()`.
- **Zero Per-Frame Clones:** Sliders mutate local optimistic `u8` state and debounce backend writes (`50ms`), avoiding per-frame allocations.
- **Error Surfacing:** Audio daemon/WASAPI errors render in a non-blocking top alert bar; zero `.unwrap()`.

## 2. Layout & Visual Polish
- **Top Menu Bar:** `View` (Refresh Now, Show Muted Only), `Theme Toggle`.
- **Central `CentralPanel`:** Clean `ScrollArea::vertical().show_rows(...)` list of elevated session cards (`8px` gap, `1px` subtle border): App Icon/Name (with tooltip if truncated), `egui::Slider` (`0..=100%`), numeric `%` badge, and **Mute** toggle button (`[MUTED]` red badge).
- **Empty State:** Friendly `"No active audio streams detected"` placeholder when idle.
- **Bottom Status Bar:** Active stream count, backend (`WASAPI` / `PulseAudio`), sync status.
- **Visuals & Tokens:** `rounding = 4.0`, padding `vec2(10.0, 6.0)`, spacing `4/8/16/24px`, keyboard `Up/Down` + `Left/Right` + `M` + `Esc`.
