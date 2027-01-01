# ARCHITECTURE: AUDIX

## 1. Module Layout
```
src/
├── main.rs        # Dual dispatcher: no-args/--gui -> ui.rs; list/set/mute -> cli.rs
├── cli.rs         # Headless audio session list/set/mute
├── ui.rs          # eframe::App (per-app sliders, mute buttons, 2s refresh)
└── core/
    ├── mod.rs     # AudioSession & AudioBackend trait
    ├── windows.rs # Persistent WASAPI bridge / COM IAudioSessionManager2
    └── linux.rs   # pactl list sink-inputs parser + set-sink-input-volume/mute
```
