# audix

<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="audix: Per-app audio mixer: CLI and native GUI for Windows and Linux" width="100%">
</p>
<!-- visual:end -->

Dual CLI + GUI Per-App WASAPI/PulseAudio Mixer.

[![licence](https://img.shields.io/badge/licence-MIT-blue)](LICENSE) [![rust](https://img.shields.io/badge/rust-2021-orange)](Cargo.toml) [![platform](https://img.shields.io/badge/platform-windows%2010%20%2F%2011%20%C2%B7%20linux-lightgrey)](#build) [![mode](https://img.shields.io/badge/mode-CLI%20%2B%20GUI-informational)](#what-it-does)

**Page:** https://drsamonline.github.io/audix/

## What it does

- **GUI Mode (`audix` or `audix --gui`):** Native `eframe`/`egui` mini-mixer window with smooth horizontal volume sliders (`0..100%`), per-app mute toggle buttons, and live session refresh.
- **CLI Mode:**
  - `audix list` — Prints active audio sessions, volume %, and mute state.
  - `audix set <app> <0..100>` — Sets volume for matching application stream.
  - `audix mute <app>` / `audix unmute <app>` — Toggles/sets mute headlessly.

## Build

```
cargo build --release
cargo test
```

Release profile: `opt-level = "z"`, LTO, one codegen unit, `panic = "abort"`, stripped. Budgets: Binary `< 5 MB` | Peak RAM: CLI `< 3 MB`, GUI `< 20 MB`.

**Linux:** the same source builds on Ubuntu — CI runs check, test and a release build on `ubuntu-latest`, and the release carries a `audix-linux-x64.tar.gz`.

**Tests:** 2 passed — `cargo test`, run in CI on Windows and Linux.

## Docs

| File | Contents |
|---|---|
| [`SPEC.md`](SPEC.md) | Specification and acceptance criteria |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Module layout |
| [`GUI_PLAN.md`](GUI_PLAN.md) | Window and screen plan |
| [`ROADMAP.md`](ROADMAP.md) | Phases |
| [`TASKS.md`](TASKS.md) | Task checklist |

## Licence

MIT. © 2026 Dr Sohil Momin.

---

## Support

**Sponsor:** [GitHub Sponsors](https://github.com/sponsors/drsamonline) · [Ko-fi](https://ko-fi.com/matneo) · [PayPal](https://paypal.me/drsohilmomin?locale.x=en_GB&country.x=IN) · [books](https://www.amazon.com/stores/author/B08ZT331LY/allbooks) · UPI `drsohilboi@ybl` — free, offline, no account

Nothing is gated behind it: no accounts, no tracking.
