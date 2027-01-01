use crate::core::{list_sessions, set_session_mute, set_session_volume, AudioSession};
use eframe::egui;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

const ACCENT_CYAN: egui::Color32 = egui::Color32::from_rgb(0, 183, 195);
const EMERALD: egui::Color32 = egui::Color32::from_rgb(16, 185, 129);
const ROSE: egui::Color32 = egui::Color32::from_rgb(232, 17, 35);

pub struct AudixApp {
    dark_mode: bool,
    visuals_applied: Option<bool>,
    sessions: Vec<AudioSession>,
    last_refresh: Instant,
    rx: Option<Receiver<Result<Vec<AudioSession>, String>>>,
    status_msg: String,
    status_err: bool,
}

impl AudixApp {
    pub fn new(ctx: &egui::Context) -> Self {
        let mut app = Self {
            dark_mode: true,
            visuals_applied: None,
            sessions: Vec::new(),
            last_refresh: Instant::now() - Duration::from_secs(5),
            rx: None,
            status_msg: "Audio mixer ready".to_string(),
            status_err: false,
        };
        app.refresh(ctx);
        app
    }

    fn refresh(&mut self, ctx: &egui::Context) {
        if self.rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx_clone = ctx.clone();
        self.rx = Some(rx);
        self.last_refresh = Instant::now();
        thread::spawn(move || {
            let _ = tx.send(list_sessions());
            ctx_clone.request_repaint();
        });
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        if self.visuals_applied == Some(self.dark_mode) {
            return;
        }
        let mut visuals = if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        let sq = egui::Rounding::same(2.0);
        visuals.window_rounding = sq;
        visuals.widgets.noninteractive.rounding = sq;
        visuals.widgets.inactive.rounding = sq;
        visuals.widgets.hovered.rounding = sq;
        visuals.widgets.active.rounding = sq;
        visuals.widgets.open.rounding = sq;
        if self.dark_mode {
            visuals.panel_fill = egui::Color32::from_rgb(13, 17, 23);
            visuals.extreme_bg_color = egui::Color32::from_rgb(8, 11, 16);
            visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(22, 27, 34);
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(48, 54, 61));
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(31, 41, 55);
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 65, 81));
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 120, 212);
            visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 189, 248));
            visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0, 90, 158);
            visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 212);
        } else {
            visuals.panel_fill = egui::Color32::from_rgb(243, 243, 243);
            visuals.extreme_bg_color = egui::Color32::WHITE;
            visuals.widgets.noninteractive.bg_fill = egui::Color32::WHITE;
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(209, 213, 219));
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(229, 231, 235);
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(209, 213, 219));
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 120, 212);
            visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
            visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 212);
        }
        ctx.set_visuals(visuals);
        let mut style = (*ctx.style()).clone();
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.window_margin = egui::Margin::same(12.0);
        style.spacing.indent = 16.0;
        ctx.set_style(style);
        self.visuals_applied = Some(self.dark_mode);
    }
}

impl eframe::App for AudixApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);

        if let Some(rx) = &self.rx {
            if let Ok(res) = rx.try_recv() {
                match res {
                    Ok(list) => {
                        self.sessions = list;
                        self.status_err = false;
                    }
                    Err(e) => {
                        self.status_msg = e;
                        self.status_err = true;
                    }
                }
                self.rx = None;
            }
        }

        if self.last_refresh.elapsed() >= Duration::from_secs(2) {
            self.refresh(ctx);
        }

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("AUDIX").strong().color(ACCENT_CYAN));
                ui.separator();
                if ui.button("Refresh").clicked() {
                    self.refresh(ctx);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(if self.dark_mode { "Light" } else { "Dark" }).clicked() {
                        self.dark_mode = !self.dark_mode;
                    }
                });
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let c = if self.status_err { ROSE } else { EMERALD };
                ui.colored_label(c, &self.status_msg);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{} active audio stream(s)", self.sessions.len()));
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.sessions.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label("No active audio sessions detected.");
                });
                return;
            }

            egui::ScrollArea::vertical().show(ui, |ui| {
                for s in &mut self.sessions {
                    egui::Frame::group(ui.style())
                        .inner_margin(egui::Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.add_sized([150.0, 20.0], egui::Label::new(egui::RichText::new(&s.app_name).strong()));
                                let mut vol = s.volume_pct;
                                if ui.add(egui::Slider::new(&mut vol, 0..=100).suffix("%")).changed() {
                                    s.volume_pct = vol;
                                    let id = s.id.clone();
                                    thread::spawn(move || {
                                        let _ = set_session_volume(&id, vol);
                                    });
                                }
                                let mute_lbl = if s.muted { "Unmute" } else { "Mute" };
                                let btn = if s.muted {
                                    egui::Button::new(mute_lbl).fill(ROSE)
                                } else {
                                    egui::Button::new(mute_lbl)
                                };
                                if ui.add(btn).clicked() {
                                    s.muted = !s.muted;
                                    let id = s.id.clone();
                                    let m = s.muted;
                                    thread::spawn(move || {
                                        let _ = set_session_mute(&id, m);
                                    });
                                }
                            });
                        });
                    ui.add_space(4.0);
                }
            });
        });
    }
}

pub fn run_gui() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("AUDIX â€” Per-App Audio Mixer")
            .with_inner_size([620.0, 440.0])
            .with_min_inner_size([480.0, 320.0]),
        ..Default::default()
    };
    eframe::run_native(
        "AUDIX",
        options,
        Box::new(|cc| Ok(Box::new(AudixApp::new(&cc.egui_ctx)))),
    )
}
