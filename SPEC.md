# SPEC: AUDIX (Dual CLI + GUI Per-App Audio Mixer)

**Author:** Dr. Sohil Momin  
**Language:** Rust 2021  
**Mode:** **System App — Dual CLI + Native GUI**  
**Targets:** Windows 10/11 & Linux  
**Provenance:** Upgraded from [`IDEAS/AUDIX.md`](file:///G:/Users/Admin/Desktop/APPS/IDEAS/AUDIX.md).  
**Budgets:** Binary `< 5 MB` | Peak RAM: CLI `< 3 MB`, GUI `< 20 MB`

---

## 1. Dual CLI + GUI Architecture
- **GUI Mode (`audix` or `audix --gui`):** Native `eframe`/`egui` mini-mixer window with smooth horizontal volume sliders (`0..100%`), per-app mute toggle buttons, and live session refresh.
- **CLI Mode:**
  - `audix list` — Prints active audio sessions, volume %, and mute state.
  - `audix set <app> <0..100>` — Sets volume for matching application stream.
  - `audix mute <app>` / `audix unmute <app>` — Toggles/sets mute headlessly.

## 2. Cargo Configuration (`Cargo.toml`)
- **Dependencies:** `eframe = "0.29"`.
- **Release Profile:** `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.

## 3. Acceptance Criteria
- Windows uses persistent WASAPI bridge/COM (no per-keypress PowerShell spawn lag); Linux uses `pactl`.
- Unit tests verify `pactl list sink-inputs` parser and `0..=100` volume clamping.
