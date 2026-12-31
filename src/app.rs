// Copyright (c) 2026 Pascal FROMAGER
// SPDX-License-Identifier: Apache-2.0

use crate::engine::{Event, Operation, Outcome, Progress, Task, Tools};
use crate::model::{
    Output, Preferences, RESOLUTIONS, Video, VideoId, duration_label, resolution_label,
};
use crate::windows;
use eframe::egui::{self, Color32, RichText, TextureHandle, Vec2};
use std::path::PathBuf;
use std::sync::{atomic::Ordering, mpsc::TryRecvError};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const BACKGROUND: Color32 = Color32::from_rgb(15, 23, 35);
const SURFACE: Color32 = Color32::from_rgb(26, 37, 53);
const BORDER: Color32 = Color32::from_rgb(52, 69, 90);
const SECONDARY: Color32 = Color32::from_rgb(179, 194, 212);
const ACCENT: Color32 = Color32::from_rgb(126, 212, 255);
const ERROR: Color32 = Color32::from_rgb(255, 170, 161);
const SUCCESS: Color32 = Color32::from_rgb(144, 226, 186);

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([790.0, 765.0])
            .with_min_inner_size([630.0, 540.0])
            .with_drag_and_drop(false),
        ..Default::default()
    };
    eframe::run_native(
        "YouTube Portable",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = BACKGROUND;
            visuals.extreme_bg_color = BACKGROUND;
            visuals.override_text_color = None;
            visuals.widgets.inactive.bg_fill = Color32::from_rgb(43, 61, 83);
            visuals.widgets.inactive.weak_bg_fill = visuals.widgets.inactive.bg_fill;
            visuals.selection.bg_fill = Color32::from_rgb(52, 100, 134);
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(App::new()))
        }),
    )
}

struct App {
    tools: Option<Tools>,
    desktop: Option<PathBuf>,
    preferences: Preferences,
    preference_notice: Option<String>,
    operation_warning: Option<String>,
    url: String,
    probing: Option<VideoId>,
    video: Option<(VideoId, Video, Option<TextureHandle>)>,
    operation: Option<Operation>,
    phase: &'static str,
    progress: Progress,
    notice: Option<(Color32, String)>,
    closing: bool,
}

impl App {
    fn new() -> Self {
        let mut preference_notice = None;
        let tools = match Tools::locate() {
            Ok(tools) => Some(tools),
            Err(error) => {
                preference_notice = Some(error.to_string());
                None
            }
        };
        let preferences = tools
            .as_ref()
            .and_then(|tools| match tools.preferences() {
                Ok(preferences) => Some(preferences),
                Err(error) => {
                    preference_notice = Some(error);
                    None
                }
            })
            .unwrap_or_default();
        let desktop = match windows::desktop() {
            Ok(path) => Some(path),
            Err(error) => {
                preference_notice = Some(format!(
                    "Bureau Windows introuvable. Choisissez un dossier de destination. ({error})"
                ));
                None
            }
        };
        Self {
            tools,
            desktop,
            preferences,
            preference_notice,
            operation_warning: None,
            url: String::new(),
            probing: None,
            video: None,
            operation: None,
            phase: "",
            progress: Progress::default(),
            notice: None,
            closing: false,
        }
    }

    fn destination(&self) -> Option<&PathBuf> {
        self.preferences
            .destination
            .as_ref()
            .or(self.desktop.as_ref())
    }

    fn save_preferences(&mut self) {
        self.preference_notice = self
            .tools
            .as_ref()
            .and_then(|tools| tools.save_preferences(&self.preferences).err());
    }

    fn report_error(&mut self, message: impl Into<String>) {
        self.notice = Some((ERROR, message.into()));
    }

    fn paste(&mut self) {
        match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_text()) {
            Ok(text) => self.paste_url(&text),
            Err(_) => self.report_error("Impossible de lire une adresse dans le presse-papiers."),
        }
    }

    fn paste_url(&mut self, text: &str) {
        let text = text.trim();
        if text.len() > 4096 {
            self.report_error(
                "Le texte du presse-papiers est trop long pour être une URL YouTube.",
            );
            return;
        }
        self.url = text.to_owned();
        self.notice = None;
        self.refresh_url();
    }

    fn refresh_url(&mut self) {
        if self
            .video
            .as_ref()
            .is_some_and(|(id, _, _)| VideoId::parse(&self.url).as_ref() != Some(id))
        {
            self.video = None;
        }
    }

    fn start(&mut self, context: &egui::Context, task: Task) {
        if let Some(tools) = &self.tools {
            self.operation = Some(tools.start(context.clone(), task));
            self.notice = None;
            self.operation_warning = None;
            self.phase = "Préparation…";
            self.progress = Progress::default();
        }
    }

    fn read_events(&mut self, context: &egui::Context) {
        while let Some(operation) = &self.operation {
            match operation.events.try_recv() {
                Ok(Event::Phase(phase)) => {
                    self.phase = phase;
                    self.progress = Progress::default();
                }
                Ok(Event::Progress(progress)) => self.progress = progress,
                Ok(Event::Warning(warning)) => self.operation_warning = Some(warning),
                Ok(Event::Finished(result)) => {
                    self.operation = None;
                    let id = self.probing.take();
                    match result {
                        Ok(Outcome::Video(video, thumbnail)) => {
                            if let Some(id) = id {
                                let thumbnail = thumbnail.map(|image| {
                                    context.load_texture(
                                        "Miniature YouTube",
                                        image,
                                        egui::TextureOptions::LINEAR,
                                    )
                                });
                                self.video = Some((id, video, thumbnail));
                            }
                        }
                        Ok(Outcome::Saved(path)) => {
                            self.notice =
                                Some((SUCCESS, format!("Fichier enregistré\n{}", path.display())))
                        }
                        Ok(Outcome::Updated(true)) => {
                            self.notice = Some((
                                SUCCESS,
                                "yt-dlp a été mis à jour. L’empreinte officielle a été vérifiée."
                                    .into(),
                            ))
                        }
                        Ok(Outcome::Updated(false)) => {
                            self.notice = Some((
                                SUCCESS,
                                "yt-dlp est déjà à jour. L’empreinte officielle correspond.".into(),
                            ))
                        }
                        Err(error) if error == "Opération annulée." => {
                            self.notice = Some((SECONDARY, error))
                        }
                        Err(error) => self.report_error(error),
                    }
                }
                Err(TryRecvError::Disconnected) => {
                    self.operation = None;
                    self.probing = None;
                    self.report_error("Le traitement s’est arrêté de manière inattendue.");
                }
                Err(TryRecvError::Empty) => break,
            }
        }
    }

    fn video_panel(&self, ui: &mut egui::Ui) {
        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if let Some((_, video, thumbnail)) = &self.video {
                ui.horizontal(|ui| {
                    if let Some(thumbnail) = thumbnail {
                        let dimensions = thumbnail.resolution_vec2();
                        let width = 158.0;
                        ui.add(egui::Image::new(thumbnail).fit_to_exact_size(Vec2::new(
                            width,
                            width * dimensions.y / dimensions.x,
                        )));
                    } else {
                        egui::Frame::new()
                            .fill(BACKGROUND)
                            .inner_margin(10)
                            .corner_radius(6)
                            .show(ui, |ui| {
                                ui.label(RichText::new("Miniature indisponible").color(SECONDARY));
                            });
                    }
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&video.title).size(19.0).strong());
                        ui.add_space(4.0);
                        let duration = video
                            .duration
                            .map(duration_label)
                            .unwrap_or_else(|| "Durée inconnue".into());
                        ui.label(RichText::new(duration).color(SECONDARY));
                    });
                });
            } else {
                ui.label(RichText::new("Aucune vidéo sélectionnée").strong());
                ui.label(
                    RichText::new("Collez une adresse YouTube, puis cliquez sur Analyser.")
                        .color(SECONDARY),
                );
            }
        });
    }

    fn settings_panel(&mut self, ui: &mut egui::Ui, idle: bool) {
        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add_enabled_ui(idle, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Format");
                    let mut output = self.preferences.output;
                    egui::ComboBox::from_id_salt("format")
                        .width(242.0)
                        .selected_text(output.label())
                        .show_ui(ui, |ui| {
                            for item in Output::ALL {
                                ui.selectable_value(&mut output, item, item.label());
                            }
                        });
                    if output != self.preferences.output {
                        self.preferences.output = output;
                        self.save_preferences();
                    }
                });
                if self.preferences.output == Output::Resolve {
                    ui.label(RichText::new("Vidéo H.264 · Audio AAC").color(SECONDARY));
                }
                if self.preferences.output != Output::Mp3 {
                    ui.add_space(8.0);
                    let available = self
                        .video
                        .as_ref()
                        .map(|(_, video, _)| video.available(self.preferences.output))
                        .unwrap_or_default();
                    let selected = self.resolution(&available);
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Résolution");
                        for value in RESOLUTIONS {
                            let response = ui.add_enabled(
                                available.contains(&value),
                                egui::Button::selectable(
                                    selected == Some(value),
                                    resolution_label(value),
                                ),
                            );
                            if response.clicked() {
                                self.preferences.resolution = Some(value);
                                self.save_preferences();
                            }
                        }
                    });
                    if available.is_empty() && self.video.is_some() {
                        ui.label(
                            RichText::new("Aucune des résolutions proposées pour ce format.")
                                .color(SECONDARY),
                        );
                    }
                }
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label("Dossier de destination");
                    if button(ui, "Choisir…", true, false).clicked() {
                        match windows::choose_folder() {
                            Ok(Some(path)) => {
                                self.preferences.destination = Some(path);
                                self.save_preferences();
                            }
                            Ok(None) => (),
                            Err(error) => self.report_error(error.to_string()),
                        }
                    }
                    if self.preferences.destination.is_some()
                        && self.desktop.is_some()
                        && button(ui, "Rétablir le Bureau", true, false).clicked()
                    {
                        self.preferences.destination = None;
                        self.save_preferences();
                    }
                });
                if let Some(destination) = self.destination() {
                    ui.label(RichText::new(destination.display().to_string()).color(SECONDARY));
                }
            });
        });
    }

    fn resolution(&self, available: &[u32]) -> Option<u32> {
        self.preferences
            .resolution
            .filter(|value| available.contains(value))
            .or_else(|| available.last().copied())
    }

    fn download_task(&self) -> Option<Task> {
        let (id, video, _) = self.video.as_ref()?;
        let output = self.preferences.output;
        let resolution = self.resolution(&video.available(output));
        let selection = video.select(output, resolution)?;
        Some(Task::Download {
            id: id.clone(),
            title: video.title.clone(),
            duration: video.duration,
            output,
            selection,
            destination: self.destination()?.clone(),
        })
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, input: &mut egui::RawInput) {
        if self.operation.is_none() {
            input.events.retain(|event| {
                if let egui::Event::Paste(text) = event {
                    self.paste_url(text);
                    false
                } else {
                    true
                }
            });
        }
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.read_events(ctx);
        if ctx.input(|input| input.viewport().close_requested())
            && let Some(operation) = &self.operation
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.closing = true;
            operation.cancel.store(true, Ordering::Relaxed);
        }
        if self.closing && self.operation.is_none() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let context = ui.ctx().clone();
        let idle = self.operation.is_none();
        let missing = self.tools.as_ref().map(Tools::missing).unwrap_or_default();
        let ready = idle && self.tools.is_some() && missing.is_empty();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().fill(BACKGROUND).inner_margin(23).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.heading(RichText::new("YouTube Portable").size(30.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("v{VERSION}")).color(SECONDARY))
                            .on_hover_text(include_str!("../NOTICE"));
                    });
                });
                ui.label(RichText::new("Réservé aux vidéos dont vous êtes autorisé à télécharger une copie.").color(SECONDARY));
                ui.add_space(18.0);
                ui.label(RichText::new("Adresse de la vidéo").strong());
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 179.0).max(170.0);
                    let response = ui.add_enabled(idle, egui::TextEdit::singleline(&mut self.url)
                        .hint_text("https://www.youtube.com/watch?v=…").desired_width(width).char_limit(4096));
                    if idle {
                        response.context_menu(|ui| {
                            if ui.button("Coller").clicked() {
                                self.paste();
                                ui.close();
                            }
                        });
                    }
                    if response.changed() {
                        self.notice = None;
                        self.refresh_url();
                    }
                    if button(ui, "Coller", idle, false).clicked() { self.paste(); }
                    if button(ui, "Analyser", ready && !self.url.trim().is_empty(), true).clicked()
                        || (ready && response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)))
                    {
                        if let Some(id) = VideoId::parse(&self.url) {
                            self.probing = Some(id.clone());
                            self.start(&context, Task::Probe(id));
                        } else {
                            self.report_error("Saisissez une adresse HTTPS vers une vidéo YouTube individuelle.");
                        }
                    }
                });
                ui.add_space(13.0);
                self.video_panel(ui);
                ui.add_space(13.0);
                self.settings_panel(ui, idle);
                ui.add_space(15.0);
                ui.horizontal(|ui| {
                    let download = if ready { self.download_task() } else { None };
                    if button(ui, "Télécharger", download.is_some(), true).clicked() && let Some(task) = download {
                        self.start(&context, task);
                    }
                    if let Some(operation) = &self.operation {
                        let cancelling = operation.cancel.load(Ordering::Relaxed);
                        if button(ui, "Annuler", !cancelling, false).clicked() {
                            operation.cancel.store(true, Ordering::Relaxed);
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if button(ui, "Mettre à jour yt-dlp", idle && self.tools.as_ref().is_some_and(|tools| tools.folder.is_dir()), false).clicked() {
                            self.start(&context, Task::Update);
                        }
                    });
                });
                ui.add_space(12.0);
                if let Some(operation) = &self.operation {
                    let cancelling = operation.cancel.load(Ordering::Relaxed);
                    ui.horizontal(|ui| {
                        if self.progress.fraction.is_none() || cancelling { ui.spinner(); }
                        ui.label(if cancelling { "Annulation en cours…" } else { self.phase });
                    });
                    if let Some(fraction) = self.progress.fraction.filter(|_| !cancelling) {
                        ui.add(egui::ProgressBar::new(fraction).show_percentage().fill(Color32::from_rgb(43, 114, 156)));
                    }
                    ui.horizontal_wrapped(|ui| {
                        if let Some(speed) = self.progress.bytes_per_second.filter(|_| !cancelling) {
                            let speed = if speed >= 1_048_576.0 { format!("{:.1} Mio/s", speed / 1_048_576.0) } else { format!("{:.1} Kio/s", speed / 1024.0) };
                            ui.label(RichText::new(speed).color(SECONDARY));
                        }
                        if let Some(eta) = self.progress.eta.filter(|_| !cancelling) {
                            ui.label(RichText::new(format!("Temps restant pour le flux en cours · {}", duration_label(eta))).color(SECONDARY));
                        }
                    });
                }
                if !missing.is_empty() {
                    ui.label(RichText::new(format!("Composants absents du dossier outils · {}", missing.join(", "))).color(ERROR));
                }
                if let Some(message) = &self.preference_notice {
                    ui.label(RichText::new(message).color(ERROR));
                }
                if let Some((color, notice)) = &self.notice {
                    ui.label(RichText::new(notice).color(*color));
                }
                if let Some(warning) = &self.operation_warning {
                    ui.label(RichText::new(warning).color(ERROR));
                }
            });
        });
    }
}

fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .corner_radius(9)
        .inner_margin(15)
}

fn button(ui: &mut egui::Ui, text: &str, enabled: bool, primary: bool) -> egui::Response {
    let mut button = egui::Button::new(if primary && enabled {
        RichText::new(text).color(BACKGROUND).strong()
    } else {
        RichText::new(text)
    })
    .min_size(Vec2::new(70.0, 30.0));
    if primary && enabled {
        button = button.fill(ACCENT);
    }
    ui.add_enabled(enabled, button)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipboard_shortcut_replaces_the_address_without_starting_a_download() {
        use eframe::App as _;
        let mut app = App::new();
        app.url = "https://youtu.be/ExampleID01".into();
        let mut input = egui::RawInput::default();
        input.events.push(egui::Event::Paste(
            " https://youtu.be/ExampleID02\r\n".into(),
        ));
        app.raw_input_hook(&egui::Context::default(), &mut input);
        assert_eq!(app.url, "https://youtu.be/ExampleID02");
        assert!(app.operation.is_none());
        assert!(input.events.is_empty());
    }
}
