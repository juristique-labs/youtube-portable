// Copyright (c) 2026 Pascal FROMAGER
// SPDX-License-Identifier: Apache-2.0

use crate::engine::deps::{Mode, State, catalog};
use crate::engine::{Event, Operation, Outcome, Progress, Task, Tools};
use crate::language::{Language, tr};
use crate::model::{
    Output, Preferences, RESOLUTIONS, Video, VideoId, duration_label, resolution_label,
};
use crate::windows;
use eframe::egui::{self, Color32, RichText, TextureHandle, Vec2};
use std::path::PathBuf;
use std::sync::{atomic::Ordering, mpsc::TryRecvError};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const BACKGROUND: Color32 = Color32::from_rgb(241, 245, 250);
const SURFACE: Color32 = Color32::WHITE;
const BORDER: Color32 = Color32::from_rgb(211, 221, 232);
const INK: Color32 = Color32::from_rgb(20, 40, 65);
const SECONDARY: Color32 = Color32::from_rgb(76, 96, 121);
const ACCENT: Color32 = Color32::from_rgb(0, 100, 148);
const TINT: Color32 = Color32::from_rgb(226, 244, 250);
const ERROR: Color32 = Color32::from_rgb(171, 43, 46);
const SUCCESS: Color32 = Color32::from_rgb(0, 111, 81);

fn style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = BACKGROUND;
    visuals.extreme_bg_color = SURFACE;
    visuals.widgets.noninteractive.fg_stroke.color = INK;
    visuals.widgets.noninteractive.bg_stroke.color = BORDER;
    visuals.widgets.inactive.bg_stroke.color = BORDER;
    visuals.widgets.inactive.fg_stroke.color = INK;
    visuals.widgets.hovered.bg_stroke.color = ACCENT;
    visuals.widgets.hovered.weak_bg_fill = TINT;
    visuals.selection.bg_fill = Color32::from_rgb(161, 219, 242);
    visuals.selection.stroke.color = INK;
    visuals.hyperlink_color = ACCENT;
    ctx.set_visuals(visuals);
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "cjk".into(),
        egui::FontData::from_static(include_bytes!(
            "../licences/fonts/NotoSansCJKsc-Regular.otf"
        ))
        .into(),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .push("cjk".into());
    ctx.set_fonts(fonts);
}
pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([770.0, 596.0])
            .with_min_inner_size([610.0, 500.0])
            .with_drag_and_drop(false),
        ..Default::default()
    };
    eframe::run_native(
        "YouTube Portable",
        options,
        Box::new(|cc| {
            style(&cc.egui_ctx);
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
    states: [State; 4],
    first_check: bool,
    show_setup: bool,
    current_tool: Option<usize>,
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
        preferences.language.activate();
        let desktop = match windows::desktop() {
            Ok(path) => Some(path),
            Err(error) => {
                preference_notice = Some(match Language::current() {
                    Language::French => format!(
                        "Bureau Windows introuvable. Choisissez un dossier de destination. ({error})"
                    ),
                    Language::English => format!(
                        "Windows desktop unavailable. Choose a destination folder. ({error})"
                    ),
                    Language::Spanish => format!(
                        "Escritorio de Windows no disponible. Elige una carpeta de destino. ({error})"
                    ),
                    Language::SimplifiedChinese => {
                        format!("无法访问 Windows 桌面。请选择保存文件夹。({error})")
                    }
                });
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
            states: [State::Pending; 4],
            first_check: true,
            show_setup: false,
            current_tool: None,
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
            Err(_) => self.report_error(tr(
                "Impossible de lire une adresse dans le presse-papiers.",
                "Cannot read an address from the clipboard.",
                "No se puede leer el enlace del portapapeles.",
                "无法读取剪贴板中的链接。",
            )),
        }
    }

    fn paste_url(&mut self, text: &str) {
        let text = text.trim();
        if text.len() > 4096 {
            self.report_error(tr(
                "Le texte du presse-papiers est trop long pour être une URL YouTube.",
                "The clipboard text is too long to be a YouTube URL.",
                "El texto del portapapeles es demasiado largo para ser una URL de YouTube.",
                "剪贴板中的文字过长，无法作为 YouTube 链接。",
            ));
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

    fn can_edit_url(&self) -> bool {
        !self.show_setup && (self.first_check || self.operation.is_none())
    }

    fn component_status(&mut self, states: [State; 4]) {
        self.states = states;
        // Pending entries describe an unfinished scan, not missing files.
        // A failed guard before a video task invalidates the entire set.
        if states == [State::Pending; 4]
            || states.contains(&State::Absent)
            || states.contains(&State::Rejected)
        {
            self.show_setup = true;
        }
    }

    fn start(&mut self, context: &egui::Context, task: Task) {
        if let Some(tools) = &self.tools {
            self.operation = Some(tools.start(context.clone(), task));
            self.notice = None;
            self.operation_warning = None;
            self.phase = tr("Préparation…", "Preparing…", "Preparando…", "正在准备…");
            self.progress = Progress::default();
        }
    }

    fn read_events(&mut self, context: &egui::Context) {
        while let Some(operation) = &self.operation {
            match operation.events.try_recv() {
                Ok(Event::Current(i)) => self.current_tool = Some(i),
                Ok(Event::Checked(states)) => self.component_status(states),
                Ok(Event::Phase(phase)) => {
                    self.phase = phase;
                    self.progress = Progress::default();
                }
                Ok(Event::Progress(progress)) => self.progress = progress,
                Ok(Event::Warning(warning)) => self.operation_warning = Some(warning),
                Ok(Event::Finished(result)) => {
                    self.operation = None;
                    if self.first_check && result.is_err() {
                        self.show_setup = true;
                    }
                    self.first_check = false;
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
                            self.notice = Some((
                                SUCCESS,
                                match Language::current() {
                                    Language::French => {
                                        format!("Fichier enregistré\n{}", path.display())
                                    }
                                    Language::English => format!("File saved\n{}", path.display()),
                                    Language::Spanish => {
                                        format!("Archivo guardado\n{}", path.display())
                                    }
                                    Language::SimplifiedChinese => {
                                        format!("文件已保存\n{}", path.display())
                                    }
                                },
                            ))
                        }
                        Ok(Outcome::Checked(states)) => {
                            self.component_status(states);
                            self.current_tool = None;
                        }
                        Err(error)
                            if error
                                == tr(
                                    "Opération annulée.",
                                    "Operation cancelled.",
                                    "Operación cancelada.",
                                    "操作已取消。",
                                ) =>
                        {
                            self.notice = Some((SECONDARY, error))
                        }
                        Err(error) => self.report_error(error),
                    }
                }
                Err(TryRecvError::Disconnected) => {
                    self.operation = None;
                    self.show_setup |= self.first_check;
                    self.first_check = false;
                    self.probing = None;
                    self.report_error(tr(
                        "Le traitement s’est arrêté de manière inattendue.",
                        "Processing stopped unexpectedly.",
                        "El proceso se ha detenido de forma inesperada.",
                        "处理意外终止。",
                    ));
                }
                Err(TryRecvError::Empty) => break,
            }
        }
    }

    fn video_panel(&self, ui: &mut egui::Ui) {
        let video = self.video.as_ref();
        ui.horizontal(|ui| {
            if let Some((_, _, Some(texture))) = video {
                ui.add(
                    egui::Image::new(texture)
                        .fit_to_exact_size(Vec2::new(136.0, 76.0))
                        .maintain_aspect_ratio(true)
                        .corner_radius(8),
                );
            } else {
                preview(ui);
            }
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                if let Some((_, video, thumbnail)) = video {
                    ui.add(
                        egui::Label::new(RichText::new(&video.title).size(17.0).strong()).wrap(),
                    );
                    let duration = video
                        .duration
                        .map(duration_label)
                        .unwrap_or_else(|| tr("inconnue", "unknown", "desconocida", "未知").into());
                    ui.label(
                        RichText::new(match Language::current() {
                            Language::French => format!("Durée : {duration}"),
                            Language::English => format!("Duration: {duration}"),
                            Language::Spanish => format!("Duración: {duration}"),
                            Language::SimplifiedChinese => format!("时长：{duration}"),
                        })
                        .color(SECONDARY),
                    );
                    if thumbnail.is_none() {
                        ui.label(
                            RichText::new(tr(
                                "Miniature indisponible",
                                "Thumbnail unavailable",
                                "Miniatura no disponible",
                                "无法显示缩略图",
                            ))
                            .color(SECONDARY),
                        );
                    }
                } else if self.probing.is_some() {
                    heading(
                        ui,
                        tr(
                            "Analyse de la vidéo…",
                            "Analyzing video…",
                            "Analizando el vídeo…",
                            "正在分析视频…",
                        ),
                    );
                } else {
                    heading(
                        ui,
                        tr(
                            "Aperçu de la vidéo",
                            "Video preview",
                            "Vista previa del vídeo",
                            "视频预览",
                        ),
                    );
                    ui.label(
                        RichText::new(tr(
                            "Le titre, la durée et la miniature apparaîtront après l’analyse.",
                            "The title, duration and thumbnail will appear after analysis.",
                            "El título, la duración y la miniatura aparecerán tras el análisis.",
                            "分析后将显示标题、时长和缩略图。",
                        ))
                        .color(SECONDARY),
                    );
                }
            });
        });
    }

    fn settings_panel(&mut self, ui: &mut egui::Ui, idle: bool) {
        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add_enabled_ui(idle, |ui| {
                self.format_row(ui);
                ui.add_space(6.);
                self.format_hint(ui);
                self.quality(ui);
                ui.add_space(7.);
                ui.separator();
                ui.add_space(7.);
                self.destination_row(ui);
            });
        });
    }

    fn format_row(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            heading(
                ui,
                tr(
                    "Options de téléchargement",
                    "Download options",
                    "Opciones de descarga",
                    "下载选项",
                ),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().interact_size.y = 32.;
                ui.visuals_mut().widgets.inactive.weak_bg_fill = TINT;
                egui::ComboBox::from_id_salt("format")
                    .width(198.)
                    .selected_text(
                        RichText::new(self.preferences.output.label())
                            .strong()
                            .color(ACCENT),
                    )
                    .show_ui(ui, |ui| {
                        for item in Output::ALL {
                            ui.selectable_value(&mut self.preferences.output, item, item.label());
                        }
                    })
                    .response
                    .on_hover_text(tr(
                        "Autres formats et profils",
                        "Other formats and profiles",
                        "Otros formatos y perfiles",
                        "更多格式与配置",
                    ));

                ui.label(RichText::new(tr("Format", "Format", "Formato", "格式")).color(SECONDARY));
            });
        });
    }

    fn format_hint(&self, ui: &mut egui::Ui) {
        let hint = match self.preferences.output {
            Output::Resolve => tr(
                "Réencodage H.264 et AAC pour DaVinci Resolve Studio. Le traitement peut être long.",
                "Re-encoding to H.264 and AAC for DaVinci Resolve Studio. This may take a while.",
                "Recodificación en H.264 y AAC para DaVinci Resolve Studio. Puede tardar bastante.",
                "为 DaVinci Resolve Studio 重新编码为 H.264 和 AAC，可能需要较长时间。",
            ),
            Output::Mp3 => tr(
                "Extraction de la piste audio seule, sans vidéo.",
                "Extract audio only, without video.",
                "Extraer solo el audio, sin vídeo.",
                "仅提取音频，不包含视频。",
            ),
            _ => return,
        };
        ui.label(RichText::new(hint).color(SECONDARY));
    }

    fn quality(&mut self, ui: &mut egui::Ui) {
        if self.preferences.output != Output::Mp3 {
            let available = self
                .video
                .as_ref()
                .map(|(_, video, _)| video.available(self.preferences.output))
                .unwrap_or_default();
            let selected = self.resolution(&available);
            ui.horizontal_wrapped(|ui| {
                ui.set_min_height(34.);
                ui.label(tr("Résolution", "Resolution", "Resolución", "分辨率"));
                ui.add_space(6.);
                if self.video.is_none() {
                    ui.label(
                        RichText::new(tr(
                            "Meilleure qualité disponible après analyse",
                            "Best available quality after analysis",
                            "La mejor calidad disponible tras el análisis",
                            "分析后自动选择最佳画质",
                        ))
                        .color(SECONDARY),
                    );
                } else if available.is_empty() {
                    ui.label(
                        RichText::new(tr(
                            "Aucune résolution disponible pour ce format.",
                            "No resolution available for this format.",
                            "No hay resoluciones disponibles para este formato.",
                            "此格式没有可用的分辨率。",
                        ))
                        .color(ERROR),
                    );
                } else {
                    for value in RESOLUTIONS {
                        let active = selected == Some(value);
                        let label = RichText::new(resolution_label(value)).color(if active {
                            ACCENT
                        } else {
                            INK
                        });
                        let chip = egui::Button::selectable(active, label)
                            .min_size(Vec2::new(64., 32.))
                            .corner_radius(7)
                            .fill(if active { TINT } else { SURFACE })
                            .stroke(egui::Stroke::new(1., if active { ACCENT } else { BORDER }));
                        if ui.add_enabled(available.contains(&value), chip).clicked() {
                            self.preferences.resolution = Some(value);
                            self.save_preferences();
                        }
                    }
                }
            });
        }
    }

    fn destination_row(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() - 118.).max(190.));
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(
                            "Dossier de destination",
                            "Destination folder",
                            "Carpeta de destino",
                            "保存位置",
                        ))
                        .strong(),
                    );
                    if self.preferences.destination.is_some()
                        && self.desktop.is_some()
                        && ui
                            .link(tr(
                                "Rétablir le Bureau",
                                "Reset to Desktop",
                                "Restablecer el escritorio",
                                "恢复为桌面",
                            ))
                            .clicked()
                    {
                        self.preferences.destination = None;
                        self.save_preferences();
                    }
                });
                if let Some(path) = self.destination() {
                    let path_label = if self.preferences.destination.is_none() {
                        tr("Bureau", "Desktop", "Escritorio", "桌面").into()
                    } else {
                        path.display().to_string()
                    };
                    ui.add(egui::Label::new(RichText::new(path_label).color(SECONDARY)).truncate())
                        .on_hover_text(path.display().to_string());
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if button(
                    ui,
                    tr("Choisir…", "Browse…", "Elegir…", "选择…"),
                    true,
                    false,
                )
                .clicked()
                {
                    match windows::choose_folder() {
                        Ok(Some(path)) => {
                            self.preferences.destination = Some(path);
                            self.save_preferences();
                        }
                        Ok(None) => (),
                        Err(error) => self.report_error(error.to_string()),
                    }
                }
            });
        });
    }

    fn header(&mut self, ui: &mut egui::Ui, idle: bool) {
        egui::Frame::new()
            .fill(INK)
            .inner_margin(egui::Margin::symmetric(22, 14))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    logo(ui);
                    ui.add_space(3.);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.;
                        ui.label(
                            RichText::new("YouTube Portable")
                                .color(SURFACE)
                                .size(23.)
                                .strong(),
                        );
                        ui.label(
                            RichText::new("Juristique®")
                                .size(13.)
                                .color(Color32::from_rgb(146, 226, 228)),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().interact_size.y = 30.;
                        let mut language = self.preferences.language;
                        ui.add_enabled_ui(idle, |ui| {
                            egui::ComboBox::from_id_salt("language")
                                .width(100.)
                                .selected_text(language.name())
                                .show_ui(ui, |ui| {
                                    for item in Language::ALL {
                                        ui.selectable_value(&mut language, item, item.name());
                                    }
                                });
                        });
                        if language != self.preferences.language {
                            self.preferences.language = language;
                            language.activate();
                            self.save_preferences();
                            self.notice = None;
                            self.operation_warning = None;
                            ui.ctx().request_repaint();
                        }
                        ui.add_space(6.);
                        ui.label(
                            RichText::new(format!("v{VERSION}"))
                                .color(Color32::from_rgb(197, 218, 237)),
                        )
                        .on_hover_text(include_str!("../NOTICE"));
                    });
                });
            });
    }

    fn source_card(
        &mut self,
        ui: &mut egui::Ui,
        editable: bool,
        ready: bool,
        context: &egui::Context,
    ) {
        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            heading(
                ui,
                tr(
                    "Adresse de la vidéo",
                    "Video URL",
                    "Enlace del vídeo",
                    "视频地址",
                ),
            );
            ui.add_space(5.);
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 198.).max(140.);
                let response = ui.add_enabled(
                    editable,
                    egui::TextEdit::singleline(&mut self.url)
                        .hint_text(tr(
                            "Collez un lien YouTube ici",
                            "Paste a YouTube link here",
                            "Pega aquí un enlace de YouTube",
                            "请在此粘贴 YouTube 链接",
                        ))
                        .desired_width(width - 22.)
                        .margin(egui::Margin::symmetric(10, 9))
                        .char_limit(4096),
                );
                ui.painter().rect_stroke(
                    response.rect.expand(1.),
                    7,
                    egui::Stroke::new(1.0, if response.has_focus() { ACCENT } else { BORDER }),
                    egui::StrokeKind::Inside,
                );
                if editable {
                    response.context_menu(|ui| {
                        if ui.button(tr("Coller", "Paste", "Pegar", "粘贴")).clicked() {
                            self.paste();
                            ui.close();
                        }
                    });
                }
                if response.changed() {
                    self.notice = None;
                    self.refresh_url();
                }
                if button(ui, tr("Coller", "Paste", "Pegar", "粘贴"), editable, false).clicked() {
                    self.paste();
                }
                if button(
                    ui,
                    tr("Analyser", "Analyze", "Analizar", "分析"),
                    ready && !self.url.trim().is_empty(),
                    true,
                )
                .clicked()
                    || (ready
                        && response.lost_focus()
                        && ui.input(|input| input.key_pressed(egui::Key::Enter)))
                {
                    if let Some(id) = VideoId::parse(&self.url) {
                        self.probing = Some(id.clone());
                        self.start(context, Task::Probe(id));
                    } else {
                        self.report_error(tr(
                            "Saisissez une adresse HTTPS vers une vidéo YouTube individuelle.",
                            "Enter an HTTPS link to a single YouTube video.",
                            "Introduce un enlace HTTPS a un solo vídeo de YouTube.",
                            "请输入单个 YouTube 视频的 HTTPS 链接。",
                        ));
                    }
                }
            });
            ui.add_space(11.);
            self.video_panel(ui);
        });
    }

    fn setup(&mut self, ui: &mut egui::Ui, idle: bool, ctx: &egui::Context) {
        let ready = idle && self.states == [State::Verified; 4];
        card().show(ui,|ui|{
            ui.set_min_width(ui.available_width());
            if ready {
                heading(ui, tr("Tout est prêt", "All set", "Todo listo", "一切就绪"));
                ui.add_space(5.);
                if button(
                    ui,
                    tr(
                        "Continuer vers les téléchargements",
                        "Continue to downloads",
                        "Continuar a las descargas",
                        "继续前往下载页面",
                    ),
                    true,
                    true,
                ).clicked() {
                    self.show_setup = false;
                }
            } else {
                heading(ui, tr("Vérification des outils", "Tool check", "Verificación de herramientas", "检查工具"));
                if idle {
                    ui.label(tr(
                        "Un outil manque ou n’a pas pu être vérifié. Réparez les outils depuis GitHub ou choisissez un dossier local.",
                        "A tool is missing or could not be verified. Repair the tools from GitHub or choose a local folder.",
                        "Falta una herramienta o no se ha podido verificar. Repara las herramientas desde GitHub o elige una carpeta local.",
                        "工具缺失或未通过验证。请通过 GitHub 修复工具或选择本地文件夹。",
                    ));
                }
            }
            ui.add_space(6.);
            for (i,t) in catalog().iter().enumerate(){
                let purpose=match i{
                0=>tr("Analyse et téléchargement","Analysis and download","Análisis y descarga","分析与下载"),
                1=>tr("Assemblage et conversion","Merging and conversion","Unión y conversión","合并与转换"),
                2=>tr("Contrôle des flux","Stream inspection","Inspección de flujos","检查媒体流"),
                _=>tr("Moteur JavaScript","JavaScript runtime","Motor JavaScript","JavaScript 运行时"),
                };
                let (label,color)=match self.states[i]{
                 State::Pending=>(tr("À vérifier","Pending","Pendiente","待验证"),SECONDARY),
                 State::Verified=>(tr("Vérifié","Verified","Verificado","已验证"),SUCCESS),
                 State::Absent=>(tr("Absent","Missing","Ausente","缺失"),SECONDARY),
                 State::Rejected=>(tr("À réparer","Repair needed","Reparar","需修复"),ERROR),
                };
                ui.separator();
                ui.horizontal(|ui|{
                    ui.vertical(|ui|{
                        ui.set_width((ui.available_width()-145.).max(200.));
                        ui.label(RichText::new(format!("{}   ·   {}",t.file,t.version)).strong());
                        ui.label(RichText::new(format!("{purpose}   ·   {}",t.vendor)).color(SECONDARY));
                    });
                    ui.label(RichText::new(label).color(color));
                });
            }
            if idle && !ready {
                ui.add_space(7.);
                ui.label(RichText::new(tr(
                    "Hors ligne, choisissez le dossier contenant les quatre exécutables officiels. Les versions et empreintes de référence figurent dans components.json.",
                    "Offline, choose the folder containing the four official executables. See components.json for reference versions and hashes.",
                    "Sin conexión, elige la carpeta con los cuatro ejecutables oficiales. Consulta las versiones y las huellas de referencia en components.json.",
                    "离线修复时，请选择包含四个官方可执行文件的文件夹。参考版本和哈希值见 components.json。",
                )).color(SECONDARY));
                ui.add_space(5.);
                ui.horizontal_wrapped(|ui|{
                    if button(ui,tr("Réparer depuis GitHub","Repair from GitHub","Reparar desde GitHub","从 GitHub 修复"),self.tools.is_some(),true).clicked(){
                        self.start(ctx,Task::Manage(Mode::Online));
                    }
                    if button(ui,tr("Choisir un dossier…","Choose folder…","Elegir carpeta…","选择文件夹…"),self.tools.is_some(),false).clicked(){
                        match windows::choose_folder(){
                            Ok(Some(folder))=>self.start(ctx,Task::Manage(Mode::Local(folder))),
                            Ok(None)=>(),
                            Err(e)=>self.report_error(e.to_string()),
                        }
                    }
                    if ui.link(tr("Revérifier","Recheck","Volver a verificar","重新检查")).clicked(){
                        self.start(ctx,Task::Manage(Mode::Check));
                    }
                });
            }
        });
        if ready
            && ui
                .link(tr(
                    "Importer une mise à jour yt-dlp signée…",
                    "Import signed yt-dlp update…",
                    "Importar actualización firmada de yt-dlp…",
                    "导入已签名的 yt-dlp 更新…",
                ))
                .on_hover_text("yt-dlp.exe + SHA2-256SUMS + SHA2-256SUMS.sig")
                .clicked()
        {
            match windows::choose_folder() {
                Ok(Some(folder)) => self.start(ctx, Task::Manage(Mode::Upgrade(folder))),
                Ok(None) => (),
                Err(error) => self.report_error(error.to_string()),
            }
        }
        if let Some(i) = self.current_tool
            && self.operation.is_some()
        {
            ui.label(RichText::new(&catalog()[i].file).strong());
        }
        self.feedback(ui);
    }

    fn feedback(&mut self, ui: &mut egui::Ui) {
        if let Some(operation) = &self.operation {
            let cancelling = operation.cancel.load(Ordering::Relaxed);
            ui.horizontal(|ui| {
                if self.progress.fraction.is_none() || cancelling {
                    ui.spinner();
                }
                ui.label(if cancelling {
                    tr(
                        "Annulation en cours…",
                        "Cancelling…",
                        "Cancelando…",
                        "正在取消…",
                    )
                } else {
                    self.phase
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if button(
                        ui,
                        tr("Annuler", "Cancel", "Cancelar", "取消"),
                        !cancelling,
                        false,
                    )
                    .clicked()
                    {
                        operation.cancel.store(true, Ordering::Relaxed);
                    }
                });
            });
            if let Some(fraction) = self.progress.fraction.filter(|_| !cancelling) {
                ui.add(
                    egui::ProgressBar::new(fraction)
                        .show_percentage()
                        .fill(ACCENT),
                );
            }
            ui.horizontal_wrapped(|ui| {
                if let Some(speed) = self.progress.bytes_per_second.filter(|_| !cancelling) {
                    let speed = if speed >= 1_048_576.0 {
                        format!(
                            "{:.1} {}",
                            speed / 1_048_576.0,
                            tr("Mio/s", "MiB/s", "MiB/s", "MiB/s")
                        )
                    } else {
                        format!(
                            "{:.1} {}",
                            speed / 1024.0,
                            tr("Kio/s", "KiB/s", "KiB/s", "KiB/s")
                        )
                    };
                    ui.label(RichText::new(speed).color(SECONDARY));
                }
                if let Some(eta) = self.progress.eta.filter(|_| !cancelling) {
                    ui.label(
                        RichText::new(match Language::current() {
                            Language::French => format!(
                                "Temps restant pour le flux en cours · {}",
                                duration_label(eta)
                            ),
                            Language::English => format!(
                                "Time left for the current stream · {}",
                                duration_label(eta)
                            ),
                            Language::Spanish => format!(
                                "Tiempo restante del flujo actual · {}",
                                duration_label(eta)
                            ),
                            Language::SimplifiedChinese => {
                                format!("当前流剩余时间 · {}", duration_label(eta))
                            }
                        })
                        .color(SECONDARY),
                    );
                }
            });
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
    }

    fn actions(&mut self, ui: &mut egui::Ui, idle: bool, ready: bool, context: &egui::Context) {
        ui.horizontal(|ui| {
            if button(
                ui,
                tr(
                    "Vérifier les outils",
                    "Check tools",
                    "Verificar herramientas",
                    "检查工具",
                ),
                idle,
                false,
            )
            .clicked()
            {
                self.show_setup = true;
                self.start(context, Task::Manage(Mode::Check));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let download = if ready && self.operation.is_none() {
                    self.download_task()
                } else {
                    None
                };
                let caption = match self.preferences.output {
                    Output::Mp4 => tr(
                        "Télécharger en MP4",
                        "Download MP4",
                        "Descargar MP4",
                        "下载 MP4",
                    ),
                    Output::Mp3 => tr("Extraire en MP3", "Extract MP3", "Extraer MP3", "提取 MP3"),
                    Output::WebM => tr(
                        "Télécharger en WebM",
                        "Download WebM",
                        "Descargar WebM",
                        "下载 WebM",
                    ),
                    Output::Resolve => tr(
                        "Réencoder en MP4",
                        "Re-encode MP4",
                        "Recodificar MP4",
                        "重新编码 MP4",
                    ),
                };
                if button(ui, caption, download.is_some(), true).clicked()
                    && let Some(task) = download
                {
                    self.start(context, task);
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
        if self.can_edit_url() {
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
        if self.first_check && self.operation.is_none() && self.tools.is_some() {
            self.start(ctx, Task::Manage(Mode::Check));
        }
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

        let ready = idle && self.tools.is_some() && self.states == [State::Verified; 4];
        ui.painter().rect_filled(ui.max_rect(), 0, BACKGROUND);
        ui.set_min_size(ui.available_size());
        ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER);
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 5.0);
        self.header(ui, idle);
        egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin::symmetric(22,12)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if self.show_setup{
                    self.setup(ui,idle,&context);
                    return;
                }
                self.source_card(ui,self.can_edit_url(),ready,&context);
                ui.add_space(9.);
                self.settings_panel(ui,idle);
                ui.add_space(9.);
                self.feedback(ui);
                self.actions(ui,idle,ready,&context);
                ui.add_space(6.);
                            ui.label(RichText::new(tr("Téléchargez uniquement les vidéos dont vous êtes autorisé à conserver une copie.", "Only download videos you have permission to save.", "Descarga solo vídeos que tengas permiso para guardar.", "请仅下载您获准保存的视频。")).size(12.).color(SECONDARY));
            });
        });
    }
}

fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .corner_radius(12)
        .inner_margin(18)
}

fn button(ui: &mut egui::Ui, text: &str, enabled: bool, primary: bool) -> egui::Response {
    let (fill, ink, line) = match (primary, enabled) {
        (true, true) => (ACCENT, SURFACE, ACCENT),
        (true, false) => (Color32::from_rgb(200, 215, 229), INK, BORDER),
        _ => (SURFACE, INK, BORDER),
    };
    let width = if primary { 96.0 } else { 80.0 };
    let action = egui::Button::new(RichText::new(text).size(14.0).strong().color(ink))
        .min_size(Vec2::new(width, 36.0))
        .corner_radius(7)
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, line));
    let response = ui.add_enabled(enabled, action);
    if enabled && response.hovered() {
        ui.painter()
            .rect_filled(response.rect, 7, Color32::from_black_alpha(14));
    }
    response
}

fn heading(ui: &mut egui::Ui, title: &str) {
    ui.label(RichText::new(title).size(17.0).strong().color(INK));
}

// A small vector placeholder keeps the preview stable without an image asset.
fn preview(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(136.0, 76.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let at = |x, y| rect.min + egui::vec2(x, y);
    p.rect_filled(rect, 8, Color32::from_rgb(190, 228, 238));
    p.circle_filled(at(102.0, 20.0), 10.0, Color32::from_rgb(255, 215, 143));
    for (x, y, w, c) in [
        (46., 19., 54., Color32::from_rgb(105, 181, 196)),
        (92., 32., 44., Color32::from_rgb(61, 147, 168)),
        (12., 44., 53., Color32::from_rgb(33, 117, 153)),
        (136., 43., 86., Color32::from_rgb(23, 86, 126)),
    ] {
        p.add(egui::Shape::convex_polygon(
            vec![at(x - w, 76.), at(x, y), at(x + w, 76.)],
            c,
            egui::Stroke::NONE,
        ));
    }
    p.circle_filled(rect.center(), 16.0, SURFACE);
    p.add(egui::Shape::convex_polygon(
        vec![at(64., 31.), at(75., 38.), at(64., 45.)],
        ACCENT,
        egui::Stroke::NONE,
    ));
}

fn logo(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(40.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 10, Color32::from_rgb(76, 213, 214));
    let at = |x, y| r.min + egui::vec2(x, y);
    let stroke = egui::Stroke::new(2.6, INK);
    p.line_segment([at(20., 8.), at(20., 23.)], stroke);
    p.add(egui::Shape::line(
        vec![at(13., 17.), at(20., 24.), at(27., 17.)],
        stroke,
    ));
    p.add(egui::Shape::line(
        vec![at(9., 24.), at(9., 30.), at(31., 30.), at(31., 24.)],
        stroke,
    ));
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_stays_on_the_url_until_a_fault_is_found() {
        let mut app = App::new();
        assert!(app.can_edit_url());
        for i in 0..4 {
            let mut states = app.states;
            states[i] = State::Verified;
            app.component_status(states);
            assert!(!app.show_setup);
        }
        app.first_check = false;
        app.component_status([State::Pending; 4]);
        assert!(app.show_setup);
        app.show_setup = false;
        for issue in [State::Absent, State::Rejected] {
            app.component_status([State::Verified, issue, State::Pending, State::Pending]);
            assert!(app.show_setup);
            app.component_status([State::Verified; 4]);
            assert!(app.show_setup);
            app.show_setup = false;
        }
    }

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

    #[test]
    fn all_languages_keep_the_same_stream_selection_and_download_options() {
        let mut app = App::new();
        app.desktop = Some(PathBuf::from("Videos"));
        let id = VideoId::parse("https://youtu.be/ExampleID01").unwrap();
        app.url = id.url();
        let data = r#"{"title":"Test","duration":120,"formats":[
            {"format_id":"18","ext":"mp4","width":854,"height":480,"vcodec":"avc1","acodec":"mp4a"},
            {"format_id":"22","ext":"mp4","width":1920,"height":1080,"vcodec":"avc1","acodec":"mp4a"},
            {"format_id":"43","ext":"webm","width":854,"height":480,"vcodec":"vp9","acodec":"opus"}
        ]}"#;
        app.video = Some((id, serde_json::from_str(data).unwrap(), None));
        let initial = Language::current();
        for language in Language::ALL {
            language.activate();
            app.preferences = Preferences::default();
            assert_eq!(app.resolution(&[480, 1080]), Some(1080));
            app.preferences.resolution = Some(480);
            for item in Output::ALL {
                app.preferences.output = item;
                let Some(Task::Download {
                    output, selection, ..
                }) = app.download_task()
                else {
                    panic!("{}", item.label())
                };
                assert_eq!(output, item);
                if item == Output::Mp4 {
                    assert_eq!(selection.expression, "18");
                }
            }
        }
        Language::French.activate();
        app.paste_url("https://youtu.be/ExampleID02");
        assert!(app.video.is_none());
        assert!(app.download_task().is_none());
        initial.activate();
    }
}
