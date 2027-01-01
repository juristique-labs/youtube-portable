// Copyright (c) 2026 Pascal FROMAGER
// SPDX-License-Identifier: Apache-2.0

use crate::language::{Language, tr};
use crate::model::{MediaFormat, Output, Preferences, Selection, Video, VideoId};
use crate::windows::{self, Job};
use eframe::egui::ColorImage;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Cursor, Read};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};
use std::{fs, thread};
use tempfile::{NamedTempFile, TempDir};
use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, CREATE_SUSPENDED};

type Result<T> = std::result::Result<T, String>;

const MAX_LINE: u64 = 16 * 1024 * 1024;
const RELEASE_PATH: &str = "/yt-dlp/yt-dlp/releases/latest/download/";

pub enum Outcome {
    Video(Video, Option<ColorImage>),
    Saved(PathBuf),
    Updated(bool),
}

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub fraction: Option<f32>,
    pub bytes_per_second: Option<f64>,
    pub eta: Option<f64>,
}

pub enum Event {
    Phase(&'static str),
    Progress(Progress),
    Warning(String),
    Finished(Result<Outcome>),
}

pub enum Task {
    Probe(VideoId),
    Download {
        id: VideoId,
        title: String,
        duration: Option<f64>,
        output: Output,
        selection: Selection,
        destination: PathBuf,
    },
    Update,
}

pub struct Operation {
    pub cancel: Arc<AtomicBool>,
    pub events: mpsc::Receiver<Event>,
}

#[derive(Clone)]
pub struct Tools {
    pub portable: PathBuf,
    pub folder: PathBuf,
}

impl Tools {
    pub fn locate() -> io::Result<Self> {
        let exe = std::env::current_exe()?;
        let portable = exe
            .parent()
            .ok_or_else(|| {
                io::Error::other(tr(
                    "Dossier de l’application introuvable.",
                    "Application folder not found.",
                    "No se encuentra la carpeta de la aplicación.",
                    "找不到应用程序文件夹。",
                ))
            })?
            .to_path_buf();
        let folder = portable.join("outils");
        Ok(Self { portable, folder })
    }

    pub fn missing(&self) -> Vec<&'static str> {
        ["yt-dlp.exe", "ffmpeg.exe", "ffprobe.exe", "deno.exe"]
            .into_iter()
            .filter(|file| !self.folder.join(file).is_file())
            .collect()
    }

    pub fn preferences(&self) -> Result<Preferences> {
        let path = self.portable.join("preferences.json");
        match fs::File::open(path) {
            Ok(file) => serde_json::from_reader(file.take(64 * 1024)).map_err(|error| {
                match Language::current(){Language::French=>format!("Préférences illisibles ({error}). Valeurs par défaut chargées."),Language::English=>format!("Invalid preferences ({error}). Restored default settings."),Language::Spanish=>format!("Preferencias inválidas ({error}). Se han cargado los valores predeterminados."),Language::SimplifiedChinese=>format!("偏好设置无效 ({error})，已恢复默认设置。"),}
            }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Preferences::default()),
            Err(error) => Err(format!(
                "{} ({error}).",
                tr("Impossible de lire les préférences", "Cannot read preferences", "No se pueden leer las preferencias", "无法读取偏好设置")
            )),
        }
    }

    pub fn save_preferences(&self, preferences: &Preferences) -> Result<()> {
        let save = || -> io::Result<()> {
            let mut file = NamedTempFile::new_in(&self.portable)?;
            serde_json::to_writer_pretty(&mut file, preferences).map_err(io::Error::other)?;
            file.as_file().sync_all()?;
            windows::move_file(
                file.into_temp_path().as_ref(),
                &self.portable.join("preferences.json"),
                true,
            )
        };
        save().map_err(|error| {
            format!(
                "{} ({error}).",
                tr(
                    "Impossible d’enregistrer les préférences",
                    "Cannot save preferences",
                    "No se pueden guardar las preferencias",
                    "无法保存偏好设置"
                )
            )
        })
    }

    pub fn start(&self, context: eframe::egui::Context, task: Task) -> Operation {
        let tools = self.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel);
        let (sender, events) = mpsc::channel();
        let language = Language::current();
        thread::spawn(move || {
            language.activate();
            let worker = Worker {
                tools,
                cancel: worker_cancel,
                sender,
                context,
            };
            let result = worker.run(task);
            worker.emit(Event::Finished(result));
        });
        Operation { cancel, events }
    }

    fn ytdlp(&self, directory: &Path) -> Command {
        let mut command = component(&self.folder.join("yt-dlp.exe"), directory);
        let mut deno = std::ffi::OsString::from("deno:");
        deno.push(self.folder.join("deno.exe"));
        command
            .args([
                "--ignore-config",
                "--no-plugin-dirs",
                "--no-remote-components",
                "--no-update",
                "--no-cache-dir",
                "--no-js-runtimes",
                "--no-playlist",
                "--use-extractors",
                "youtube",
                "--socket-timeout",
                "15",
                "--retries",
                "3",
                "--fragment-retries",
                "3",
                "--encoding",
                "utf-8",
                "--no-color",
                "--js-runtimes",
            ])
            .arg(deno)
            .arg("--ffmpeg-location")
            .arg(&self.folder);
        command
    }
}

fn component(binary: &Path, directory: &Path) -> Command {
    let mut command = Command::new(binary);
    command
        .current_dir(directory)
        .creation_flags(CREATE_NO_WINDOW | CREATE_SUSPENDED)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("TMP", directory)
        .env("TEMP", directory)
        .env("DENO_DIR", directory.join("deno-cache"))
        .env("DENO_NO_UPDATE_CHECK", "1")
        .env("DENO_NO_PROMPT", "1")
        .env("OTEL_DENO", "false")
        .env("DO_NOT_TRACK", "1");
    for key in [
        "PYTHONHOME",
        "PYTHONPATH",
        "FFREPORT",
        "SSLKEYLOGFILE",
        "DENO_AUTH_TOKENS",
    ] {
        command.env_remove(key);
    }
    command
}

struct Worker {
    tools: Tools,
    cancel: Arc<AtomicBool>,
    sender: mpsc::Sender<Event>,
    context: eframe::egui::Context,
}

impl Worker {
    fn emit(&self, event: Event) {
        if self.sender.send(event).is_ok() {
            self.context.request_repaint();
        }
    }

    fn check_cancel(&self) -> Result<()> {
        if self.cancel.load(Ordering::Relaxed) {
            Err(tr(
                "Opération annulée.",
                "Operation cancelled.",
                "Operación cancelada.",
                "操作已取消。",
            )
            .into())
        } else {
            Ok(())
        }
    }

    fn in_temporary<T>(
        &self,
        directory: TempDir,
        work: impl FnOnce(&Path) -> Result<T>,
    ) -> Result<T> {
        let outcome = work(directory.path());
        let path = directory.path().to_owned();
        if let Err(mut error) = directory.close() {
            // Windows can briefly retain handles while scanning freshly written files.
            for _ in 0..24 {
                thread::sleep(Duration::from_millis(125));
                match fs::remove_dir_all(&path) {
                    Ok(()) => return outcome,
                    Err(retry) if retry.kind() == io::ErrorKind::NotFound => return outcome,
                    Err(retry) => error = retry,
                }
            }
            self.emit(Event::Warning(match Language::current() {
                Language::French => format!(
                    "Impossible de supprimer le dossier temporaire {} ({error}).",
                    path.display()
                ),
                Language::English => format!(
                    "Cannot remove temporary folder {} ({error}).",
                    path.display()
                ),
                Language::Spanish => format!(
                    "No se puede eliminar la carpeta temporal {} ({error}).",
                    path.display()
                ),
                Language::SimplifiedChinese => {
                    format!("无法删除临时文件夹 {} ({error})。", path.display())
                }
            }));
        }
        outcome
    }

    fn run(&self, task: Task) -> Result<Outcome> {
        self.check_cancel()?;
        match task {
            Task::Probe(id) => self.probe(&id),
            Task::Download {
                id,
                title,
                duration,
                output,
                selection,
                destination,
            } => self.download(&id, &title, duration, output, selection, &destination),
            Task::Update => self.update(),
        }
    }

    fn probe(&self, id: &VideoId) -> Result<Outcome> {
        self.emit(Event::Phase(tr(
            "Lecture des informations YouTube…",
            "Reading video details…",
            "Leyendo los datos del vídeo…",
            "正在读取视频信息…",
        )));
        let directory = TempDir::with_prefix("telechargeur-youtube-").map_err(|error| {
            format!(
                "{} ({error}).",
                tr(
                    "Dossier temporaire inaccessible",
                    "Cannot access the temporary folder",
                    "No se puede acceder a la carpeta temporal",
                    "无法访问临时文件夹"
                )
            )
        })?;
        self.in_temporary(directory, |directory| {
            let mut command = self.tools.ytdlp(directory);
            // A replay's full metadata may list thousands of fragments per format.
            command.args([
                "--skip-download",
                "--print",
                "YTINFO\t%(.{title,duration,is_live})j",
                "--print",
                "YTFORMATS\t%(formats.:.{format_id,ext,width,height,vcodec,acodec,has_drm})j",
                "--",
                &id.url(),
            ]);
            let mut video = None;
            let mut formats = None;
            run_process(
                command,
                &self.cancel,
                Some(Duration::from_secs(90)),
                |line| {
                    if let Some(json) = line.strip_prefix("YTINFO\t") {
                        video = Some(serde_json::from_str::<Video>(json));
                    } else if let Some(json) = line.strip_prefix("YTFORMATS\t") {
                        formats = Some(serde_json::from_str::<Vec<MediaFormat>>(json));
                    }
                },
            )?;
            let mut video = video
                .ok_or(tr(
                    "yt-dlp n’a fourni aucune information vidéo.",
                    "yt-dlp returned no video details.",
                    "yt-dlp no devolvió información del vídeo.",
                    "yt-dlp 未返回视频信息。",
                ))?
                .map_err(|error| {
                    format!(
                        "{} ({error}).",
                        tr(
                            "Les informations de la vidéo sont illisibles",
                            "Cannot read video information",
                            "No se puede leer la información del vídeo",
                            "无法读取视频信息"
                        )
                    )
                })?;
            if video.is_live == Some(true) {
                return Err(tr(
                    "Ce direct est en cours. Attendez la mise à disposition du replay.",
                    "This stream is live. Wait until the replay becomes available.",
                    "La emisión está en directo. Espera a que esté disponible la grabación.",
                    "直播正在进行，请等待回放。",
                )
                .into());
            }
            video.formats = formats
                .ok_or(tr(
                    "yt-dlp n’a fourni aucune liste de formats.",
                    "yt-dlp did not return any formats.",
                    "yt-dlp no devolvió ningún formato.",
                    "yt-dlp 未返回可用格式。",
                ))?
                .map_err(|error| {
                    format!(
                        "{} ({error}).",
                        tr(
                            "La liste des formats est illisible",
                            "Cannot read the format list",
                            "No se puede leer la lista de formatos",
                            "无法读取格式列表"
                        )
                    )
                })?;
            self.check_cancel()?;
            let thumbnail = thumbnail(id, &self.cancel).ok();
            self.check_cancel()?;
            Ok(Outcome::Video(video, thumbnail))
        })
    }

    fn download(
        &self,
        id: &VideoId,
        title: &str,
        duration: Option<f64>,
        output: Output,
        selection: Selection,
        destination: &Path,
    ) -> Result<Outcome> {
        let directory = tempfile::Builder::new()
            .prefix(".telechargeur-youtube-")
            .tempdir_in(destination)
            .map_err(|error| {
                format!(
                    "{} ({error}).",
                    tr(
                        "Impossible d’écrire dans le dossier de destination",
                        "Cannot write to the destination folder",
                        "No se puede escribir en la carpeta de destino",
                        "无法写入目标文件夹"
                    )
                )
            })?;
        self.in_temporary(directory, |directory| {
        self.emit(Event::Phase(tr("Téléchargement en cours…", "Downloading…", "Descargando…", "正在下载…")));
        let mut command = self.tools.ytdlp(directory);
        command.args([
            "--no-simulate", "--no-overwrites", "--newline", "--progress", "--progress-delta", "0.35",
            "--progress-template", "download:YT\t%(info.format_id)s\t%(progress.downloaded_bytes)s\t%(progress.total_bytes,progress.total_bytes_estimate)s\t%(progress.speed)s\t%(progress.eta)s",
            "--format", &selection.expression,
            "--merge-output-format", selection.merge, "--output", "source.%(ext)s",
        ]);
        if output == Output::Mp3 {
            command.args([
                "--extract-audio",
                "--audio-format",
                "mp3",
                "--audio-quality",
                "0",
            ]);
        }
        command.args(["--", &id.url()]);
        let mut transfers = BTreeMap::new();
        run_process(command, &self.cancel, None, |line| {
            if let Some(fields) = line.strip_prefix("YT\t") {
                if let Some(progress) =
                    download_progress(fields, &mut transfers, selection.two_streams)
                {
                    self.emit(Event::Progress(progress));
                }
            } else if line.starts_with("[Merger]") || line.starts_with("[ExtractAudio]") {
                self.emit(Event::Phase(tr("Assemblage ou traitement du fichier…", "Merging or processing the file…", "Uniendo o procesando el archivo…", "正在合并或处理文件…")));
            }
        })?;
        self.check_cancel()?;
        let source_name = format!("source.{}", selection.source_extension);
        let final_name = if output == Output::Resolve {
            self.emit(Event::Phase(
                tr("Encodage H.264 et AAC pour DaVinci Resolve Studio…", "Encoding H.264 and AAC for DaVinci Resolve Studio…", "Codificando H.264 y AAC para DaVinci Resolve Studio…", "正在为 DaVinci Resolve Studio 编码 H.264 和 AAC…"),
            ));
            let length = duration.filter(|seconds| seconds.is_finite() && *seconds > 0.0);
            let mut ffmpeg = component(&self.tools.folder.join("ffmpeg.exe"), directory);
            ffmpeg.args([
                "-nostdin",
                "-hide_banner",
                "-loglevel",
                "error",
                "-stats_period",
                "0.5",
                "-progress",
                "pipe:1",
                "-protocol_whitelist",
                "file",
                "-i",
                &source_name,
                "-map",
                "0:v:0",
                "-map",
                "0:a:0",
                "-map_metadata",
                "-1",
                "-c:v",
                "libx264",
                "-preset",
                "fast",
                "-crf",
                "18",
                "-vf",
                "scale=trunc(iw/2)*2:trunc(ih/2)*2",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-b:a",
                "192k",
                "-movflags",
                "+faststart",
                "-n",
                "resolve.mp4",
            ]);
            run_process(ffmpeg, &self.cancel, None, |line| {
                if let Some((elapsed, length)) = line
                    .strip_prefix("out_time_us=")
                    .and_then(number)
                    .zip(length)
                {
                    self.emit(Event::Progress(Progress {
                        fraction: Some((elapsed / (length * 1_000_000.0)).clamp(0.0, 0.999) as f32),
                        ..Progress::default()
                    }));
                }
            })?;
            "resolve.mp4"
        } else {
            &source_name
        };
        self.check_cancel()?;
        let source = directory.join(final_name);
        if !fs::symlink_metadata(&source)
            .is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0)
        {
            return Err(tr("Le moteur n’a pas produit le fichier attendu.", "The download engine did not produce the expected file.", "El motor no generó el archivo esperado.", "下载引擎未生成预期的文件。").into());
        }
        let stem = safe_stem(title, id);
        let path = publish(&source, destination, &stem, output.extension())?;
        Ok(Outcome::Saved(path))
        })
    }

    fn update(&self) -> Result<Outcome> {
        self.emit(Event::Phase(tr(
            "Vérification de la version officielle de yt-dlp…",
            "Checking the official yt-dlp release…",
            "Comprobando la versión oficial de yt-dlp…",
            "正在检查 yt-dlp 官方版本…",
        )));
        let mut checksums = Vec::new();
        windows::https_get(
            "github.com",
            &format!("{RELEASE_PATH}SHA2-256SUMS"),
            true,
            64 * 1024,
            &self.cancel,
            &mut checksums,
        )
        .map_err(|error| self.network_error(error))?;
        let expected = official_checksum(&checksums).ok_or(tr(
            "L’empreinte officielle de yt-dlp.exe est introuvable ou invalide.",
            "The official yt-dlp.exe checksum is missing or invalid.",
            "Falta la suma de comprobación oficial de yt-dlp.exe o no es válida.",
            "yt-dlp.exe 官方校验值缺失或无效。",
        ))?;
        let target = self.tools.folder.join("yt-dlp.exe");
        if fs::File::open(&target)
            .ok()
            .and_then(|mut file| digest_file(&mut file).ok())
            .is_some_and(|digest| digest == expected)
        {
            self.check_cancel()?;
            return Ok(Outcome::Updated(false));
        }
        self.emit(Event::Phase(tr(
            "Téléchargement et vérification de yt-dlp…",
            "Downloading and verifying yt-dlp…",
            "Descargando y verificando yt-dlp…",
            "正在下载并验证 yt-dlp…",
        )));
        let mut file = NamedTempFile::new_in(&self.tools.folder).map_err(|error| {
            format!(
                "{} ({error}).",
                tr(
                    "Dossier des outils inaccessible en écriture",
                    "Cannot write to the tools folder",
                    "No se puede escribir en la carpeta de herramientas",
                    "无法写入工具文件夹"
                )
            )
        })?;
        windows::https_get(
            "github.com",
            &format!("{RELEASE_PATH}yt-dlp.exe"),
            true,
            96 * 1024 * 1024,
            &self.cancel,
            &mut file,
        )
        .map_err(|error| self.network_error(error))?;
        file.as_file().sync_all().map_err(|error| {
            format!(
                "{} ({error}).",
                tr(
                    "Impossible d’enregistrer la mise à jour",
                    "Cannot save the update",
                    "No se puede guardar la actualización",
                    "无法保存更新"
                )
            )
        })?;
        let mut read = file.reopen().map_err(|error| {
            format!(
                "{} ({error}).",
                tr(
                    "Impossible de relire la mise à jour",
                    "Cannot read back the update",
                    "No se puede volver a leer la actualización",
                    "无法重新读取更新"
                )
            )
        })?;
        let digest = digest_file(&mut read).map_err(|error| {
            format!(
                "{} ({error}).",
                tr(
                    "Impossible de vérifier l’empreinte",
                    "Cannot verify the checksum",
                    "No se puede verificar la suma de comprobación",
                    "无法验证校验值"
                )
            )
        })?;
        drop(read);
        if digest != expected {
            return Err(tr("L’empreinte SHA-256 du téléchargement diffère de l’empreinte officielle. Mise à jour abandonnée.", "SHA-256 mismatch with the official download. Update aborted.", "El SHA-256 no coincide con el oficial. Actualización interrumpida.", "SHA-256 与官方校验值不符，更新已中止。").into());
        }
        self.check_cancel()?;
        windows::move_file(file.into_temp_path().as_ref(), &target, true).map_err(|error| {
            format!(
                "{} ({error}).",
                tr(
                    "Impossible de remplacer yt-dlp. Fermez les autres instances de l’application",
                    "Cannot replace yt-dlp. Close any other running instances",
                    "No se puede sustituir yt-dlp. Cierra las demás instancias",
                    "无法替换 yt-dlp，请关闭其他运行中的实例"
                )
            )
        })?;
        Ok(Outcome::Updated(true))
    }

    fn network_error(&self, error: io::Error) -> String {
        self.check_cancel().err().unwrap_or_else(|| {
            format!(
                "{} ({error}).",
                tr(
                    "Impossible de joindre les publications officielles de yt-dlp",
                    "Cannot reach the official yt-dlp releases",
                    "No se puede acceder a las versiones oficiales de yt-dlp",
                    "无法访问 yt-dlp 官方发布页"
                )
            )
        })
    }
}

fn thumbnail(id: &VideoId, cancel: &AtomicBool) -> io::Result<ColorImage> {
    let mut data = Vec::new();
    windows::https_get(
        "i.ytimg.com",
        &id.thumbnail_path(),
        false,
        2 * 1024 * 1024,
        cancel,
        &mut data,
    )?;
    let mut reader = image::ImageReader::with_format(Cursor::new(data), image::ImageFormat::Jpeg);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(1280);
    limits.max_image_height = Some(1280);
    limits.max_alloc = Some(16 * 1024 * 1024);
    reader.limits(limits);
    let rgba = reader.decode().map_err(io::Error::other)?.into_rgba8();
    Ok(ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    ))
}

fn official_checksum(data: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(data).ok()?;
    let mut matches = text.lines().filter_map(|line| {
        let (hash, name) = line.split_once(char::is_whitespace)?;
        (name.trim_start().trim_start_matches('*') == "yt-dlp.exe").then_some(hash)
    });
    let hash = matches.next()?;
    (hash.len() == 64
        && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        && matches.next().is_none())
    .then(|| hash.to_ascii_lowercase())
}

fn digest_file(reader: &mut impl Read) -> io::Result<String> {
    let mut digest = Sha256::new();
    io::copy(reader, &mut digest)?;
    Ok(format!("{:x}", digest.finalize()))
}

fn number(input: &str) -> Option<f64> {
    input
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite() && *value >= 0.0)
}

fn download_progress(
    fields: &str,
    transfers: &mut BTreeMap<String, f64>,
    two_streams: bool,
) -> Option<Progress> {
    let [id, downloaded, total, speed, eta] =
        fields.split('\t').collect::<Vec<_>>().try_into().ok()?;
    let fraction = number(downloaded)
        .zip(number(total))
        .and_then(|(bytes, total)| (total > 0.0).then(|| (bytes / total).clamp(0.0, 1.0)));
    if let Some(fraction) = fraction {
        let entry = transfers.entry(id.to_owned()).or_default();
        *entry = entry.max(fraction);
    }
    let streams = if two_streams { 2.0 } else { 1.0 };
    Some(Progress {
        fraction: (!transfers.is_empty())
            .then(|| (transfers.values().sum::<f64>() / streams).clamp(0.0, 0.999) as f32),
        bytes_per_second: number(speed),
        eta: number(eta),
    })
}

fn safe_stem(title: &str, id: &VideoId) -> String {
    let mut name = String::new();
    let mut units = 0;
    for character in title.chars() {
        let character = if character.is_control()
            || matches!(character, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        {
            '_'
        } else {
            character
        };
        units += character.len_utf16();
        if units > 95 {
            break;
        }
        name.push(character);
    }
    let name = name.trim_matches([' ', '.']);
    let name = if name.is_empty() {
        tr(
            "Vidéo YouTube",
            "YouTube video",
            "Vídeo de YouTube",
            "YouTube 视频",
        )
    } else {
        name
    };
    // The suffix also prevents names such as NUL and CON. Prefix names with a
    // dot after the reserved base, as Windows treats them as device names too.
    let name = if name.contains('.') {
        name.replace('.', "_")
    } else {
        name.to_owned()
    };
    format!("{name} [{}]", id.as_str())
}

fn publish(source: &Path, destination: &Path, stem: &str, extension: &str) -> Result<PathBuf> {
    for suffix in 0..1000 {
        let file = if suffix == 0 {
            format!("{stem}.{extension}")
        } else {
            format!("{stem} ({suffix}).{extension}")
        };
        let target = destination.join(file);
        match windows::move_file(source, &target, false) {
            Ok(()) => return Ok(target),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!(
                    "{} ({error}).",
                    tr(
                        "Impossible d’enregistrer le fichier final",
                        "Cannot save the final file",
                        "No se puede guardar el archivo final",
                        "无法保存最终文件"
                    )
                ));
            }
        }
    }
    Err(tr(
        "Trop de fichiers portent déjà ce nom dans le dossier choisi.",
        "Too many files with the same name in the selected folder.",
        "Hay demasiados archivos con este nombre en la carpeta seleccionada.",
        "所选文件夹中同名文件过多。",
    )
    .into())
}

enum Pipe {
    Stdout(String),
    Stderr(String),
    TooLong,
    ReadError(io::Error),
}

fn read_pipe(pipe: impl Read, sender: mpsc::SyncSender<Pipe>, wrap: fn(String) -> Pipe) {
    let mut reader = BufReader::new(pipe);
    let mut line = Vec::new();
    loop {
        line.clear();
        match (&mut reader)
            .take(MAX_LINE + 1)
            .read_until(b'\n', &mut line)
        {
            Ok(0) => break,
            Ok(size) if size as u64 <= MAX_LINE => {
                let string = String::from_utf8_lossy(&line)
                    .trim_end_matches(['\r', '\n'])
                    .to_owned();
                if sender.send(wrap(string)).is_err() {
                    break;
                }
            }
            Ok(_) => {
                let _ = sender.send(Pipe::TooLong);
                break;
            }
            Err(error) => {
                let _ = sender.send(Pipe::ReadError(error));
                break;
            }
        }
    }
}

fn run_process(
    mut command: Command,
    cancel: &AtomicBool,
    timeout: Option<Duration>,
    mut stdout: impl FnMut(&str),
) -> Result<()> {
    if cancel.load(Ordering::Relaxed) {
        return Err(tr(
            "Opération annulée.",
            "Operation cancelled.",
            "Operación cancelada.",
            "操作已取消。",
        )
        .into());
    }
    let job = Job::new().map_err(|error| {
        format!(
            "{} ({error}).",
            tr(
                "Impossible d’isoler le moteur",
                "Cannot isolate the engine",
                "No se puede aislar el motor",
                "无法隔离下载引擎"
            )
        )
    })?;
    let mut child = command.spawn().map_err(|error| {
        format!(
            "{} ({error}).",
            tr(
                "Impossible de démarrer le moteur",
                "Cannot start the engine",
                "No se puede iniciar el motor",
                "无法启动下载引擎"
            )
        )
    })?;
    if cancel.load(Ordering::Relaxed) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(tr(
            "Opération annulée.",
            "Operation cancelled.",
            "Operación cancelada.",
            "操作已取消。",
        )
        .into());
    }
    if let Err(error) = job.start(&child) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!(
            "{} ({error}).",
            tr(
                "Impossible d’isoler le processus du moteur",
                "Cannot isolate the engine process",
                "No se puede aislar el proceso del motor",
                "无法隔离下载引擎进程"
            )
        ));
    }
    let out = child.stdout.take().expect("sortie configurée");
    let err = child.stderr.take().expect("erreurs configurées");
    let (sender, receiver) = mpsc::sync_channel(8);
    let for_stdout = sender.clone();
    let stdout_thread = thread::spawn(move || read_pipe(out, for_stdout, Pipe::Stdout));
    let stderr_thread = thread::spawn(move || read_pipe(err, sender, Pipe::Stderr));
    let started = Instant::now();
    let mut errors = Vec::new();
    let mut accept = |message| match message {
        Pipe::Stdout(line) => {
            stdout(&line);
            Ok(())
        }
        Pipe::Stderr(line) => {
            let text: String = line
                .chars()
                .filter(|character| !character.is_control())
                .take(700)
                .collect();
            if errors.len() == 5 {
                errors.remove(0);
            }
            errors.push(text);
            Ok(())
        }
        Pipe::TooLong => Err(tr(
            "Une ligne de sortie du moteur dépasse la limite de 16 Mio.",
            "An engine output line exceeds 16 MiB.",
            "Una línea de salida del motor supera los 16 MiB.",
            "引擎输出行超过 16 MiB。",
        )
        .to_owned()),
        Pipe::ReadError(error) => Err(format!(
            "{} ({error}).",
            tr(
                "Impossible de lire la sortie du moteur",
                "Cannot read engine output",
                "No se puede leer la salida del motor",
                "无法读取引擎输出"
            )
        )),
    };
    let result = loop {
        if cancel.load(Ordering::Relaxed) {
            break Err(tr(
                "Opération annulée.",
                "Operation cancelled.",
                "Operación cancelada.",
                "操作已取消。",
            )
            .to_owned());
        }
        if timeout.is_some_and(|limit| started.elapsed() > limit) {
            break Err(tr(
                "Délai d’attente dépassé.",
                "Operation timed out.",
                "Tiempo de espera agotado.",
                "操作超时。",
            )
            .to_owned());
        }
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => (),
            Err(error) => {
                break Err(format!(
                    "{} ({error}).",
                    tr(
                        "Impossible de suivre le moteur",
                        "Cannot monitor the engine",
                        "No se puede supervisar el motor",
                        "无法监控引擎"
                    )
                ));
            }
        }
        match receiver.recv_timeout(Duration::from_millis(75)) {
            Ok(message) => {
                if let Err(error) = accept(message) {
                    break Err(error);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => (),
            Err(mpsc::RecvTimeoutError::Disconnected) => thread::sleep(Duration::from_millis(50)),
        }
    };
    if job.stop().is_ok() {
        let _ = child.wait();
        job.wait_for_exit();
    }
    drop(job);
    let _ = child.wait();
    let mut pipe_error = None;
    for message in receiver {
        if let Err(error) = accept(message) {
            pipe_error.get_or_insert(error);
        }
    }
    let _ = stdout_thread.join();
    let _ = stderr_thread.join();
    let status = result?;
    if let Some(error) = pipe_error {
        return Err(error);
    }
    if status.success() {
        return Ok(());
    }
    let errors = errors.join("\n");
    let lower = errors.to_ascii_lowercase();
    let reason = if lower.contains("sign in")
        || lower.contains("private video")
        || lower.contains("login")
    {
        tr(
            "Cette vidéo nécessite une connexion ou YouTube refuse l’accès.",
            "This video requires sign-in or YouTube denied access.",
            "Este vídeo requiere iniciar sesión o YouTube ha denegado el acceso.",
            "此视频需要登录或 YouTube 拒绝访问。",
        )
    } else if lower.contains("unavailable") || lower.contains("requested format") {
        tr(
            "La vidéo ou le format sélectionné est indisponible sur YouTube.",
            "The video or the requested format is unavailable on YouTube.",
            "El vídeo o el formato solicitado no está disponible en YouTube.",
            "YouTube 上的视频或所选格式不可用。",
        )
    } else {
        tr(
            "Le moteur a interrompu l’opération.",
            "The download engine stopped the operation.",
            "El motor interrumpió la operación.",
            "下载引擎已停止操作。",
        )
    };
    if errors.is_empty() {
        Err(format!("{reason} ({status})"))
    } else {
        Err(match Language::current() {
            Language::French => format!("{reason}\n\nDétail du moteur\n{errors}"),
            Language::English => format!("{reason}\n\nEngine details\n{errors}"),
            Language::Spanish => format!("{reason}\n\nDetalles del motor\n{errors}"),
            Language::SimplifiedChinese => format!("{reason}\n\n引擎详细信息\n{errors}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_unique_exact_official_checksum_is_accepted() {
        let hash = "F1".repeat(32);
        assert_eq!(
            official_checksum(format!("{hash}  yt-dlp.exe\n{hash}  yt-dlp_arm64.exe\n").as_bytes()),
            Some(hash.to_ascii_lowercase())
        );
        for data in [
            format!("{hash}  yt-dlp.exe.bak"),
            format!("{hash}  yt-dlp.exe\n{hash}  yt-dlp.exe"),
            "bad *yt-dlp.exe".to_owned(),
        ] {
            assert!(official_checksum(data.as_bytes()).is_none());
        }
        assert_eq!(
            digest_file(&mut b"abc".as_slice()).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn filenames_and_conflicts_are_safe_on_windows() {
        let directory = TempDir::new().unwrap();
        let id = VideoId::parse("https://youtu.be/aB_-0123456").unwrap();
        let name = safe_stem("../CON.exe\\?", &id);
        assert_eq!(name, "_CON_exe__ [aB_-0123456]");
        let source = directory.path().join("source.mp4");
        fs::write(&source, b"premier").unwrap();
        let first = publish(&source, directory.path(), &name, "mp4").unwrap();
        fs::write(&source, b"second").unwrap();
        let second = publish(&source, directory.path(), &name, "mp4").unwrap();
        assert_ne!(first, second);
        assert_eq!(fs::read(first).unwrap(), b"premier");
        assert_eq!(fs::read(second).unwrap(), b"second");
    }

    #[test]
    fn progress_for_a_pair_of_streams_does_not_restart() {
        let mut transfers = BTreeMap::new();
        assert_eq!(
            download_progress("137\t200\t200\t63\t0", &mut transfers, true)
                .unwrap()
                .fraction,
            Some(0.5)
        );
        assert_eq!(
            download_progress("140\t50\t100\t42\t2", &mut transfers, true)
                .unwrap()
                .fraction,
            Some(0.75)
        );
        assert!(download_progress("incomplet", &mut transfers, true).is_none());
    }

    fn smoke_worker() -> Worker {
        let folder =
            PathBuf::from(std::env::var_os("YOUTUBE_TEST_TOOLS").expect("YOUTUBE_TEST_TOOLS"));
        let (sender, _) = mpsc::channel();
        Worker {
            tools: Tools {
                portable: folder.parent().unwrap().to_path_buf(),
                folder,
            },
            cancel: Arc::new(AtomicBool::new(false)),
            sender,
            context: eframe::egui::Context::default(),
        }
    }

    // Keep real addresses out of the sources and test logs. Network tests
    // use only the individual videos explicitly selected by the contributor.
    fn authorized_video(variable: &str) -> VideoId {
        let url = std::env::var(variable)
            .unwrap_or_else(|_| panic!("Définissez {variable} pour cet essai."));
        VideoId::parse(&url)
            .unwrap_or_else(|| panic!("Adresse YouTube individuelle invalide dans {variable}."))
    }

    #[test]
    #[ignore = "nécessite deux URL de test autorisées, dont un replay de plus de trois heures en 1080p"]
    fn probes_a_long_replay_and_a_regular_video_without_downloading() {
        let worker = smoke_worker();
        let id = authorized_video("YOUTUBE_TEST_REPLAY_URL");
        let Outcome::Video(video, _) = worker.probe(&id).unwrap() else {
            unreachable!()
        };
        assert!(video.duration.is_some_and(|duration| duration > 10_800.0));
        // YouTube can change the lower resolutions while processing a replay.
        let resolutions = video.available(Output::Mp4);
        assert!(
            resolutions.contains(&1080),
            "Résolutions annoncées : {resolutions:?}"
        );
        assert!(video.select(Output::Mp4, Some(1080)).is_some());
        assert!(video.select(Output::Mp3, None).is_some());
        println!("Replay de plus de 3 h, résolutions MP4 : {resolutions:?}");

        let id = authorized_video("YOUTUBE_TEST_VIDEO_URL");
        let Outcome::Video(video, _) = worker.probe(&id).unwrap() else {
            unreachable!()
        };
        assert!(!video.title.is_empty());
        assert!(!video.formats.is_empty());
        println!("Deuxième vidéo analysée.");
    }

    #[test]
    #[ignore = "nécessite les outils et une vidéo de test autorisée avec son, miniature et quatre formats"]
    fn youtube_downloads_and_checks_all_four_formats() {
        let worker = smoke_worker();
        assert!(worker.tools.missing().is_empty());
        let id = authorized_video("YOUTUBE_TEST_VIDEO_URL");
        let Outcome::Video(video, thumbnail) = worker.probe(&id).unwrap() else {
            unreachable!()
        };
        assert!(!video.title.trim().is_empty());
        assert!(video.duration.is_some_and(|duration| duration > 0.0));
        assert!(thumbnail.is_some(), "Miniature injoignable");
        assert!(!video.available(Output::Resolve).is_empty());
        let destination = tempfile::Builder::new()
            .prefix("réception-épreuve-")
            .tempdir()
            .unwrap();
        for output in Output::ALL {
            let resolution = (output != Output::Mp3).then_some(480);
            let selection = video
                .select(output, resolution)
                .unwrap_or_else(|| panic!("{} 480p indisponible", output.label()));
            let Outcome::Saved(path) = worker
                .download(
                    &id,
                    &video.title,
                    video.duration,
                    output,
                    selection,
                    destination.path(),
                )
                .unwrap()
            else {
                unreachable!()
            };
            assert_eq!(path.extension().unwrap(), output.extension());
            let mut probe = component(&worker.tools.folder.join("ffprobe.exe"), destination.path());
            probe
                .args([
                    "-v",
                    "error",
                    "-show_entries",
                    "stream=codec_name,codec_type,width,height:format=format_name",
                    "-of",
                    "json",
                ])
                .arg(path);
            let mut json = String::new();
            run_process(
                probe,
                &worker.cancel,
                Some(Duration::from_secs(30)),
                |line| {
                    json.push_str(line);
                },
            )
            .unwrap();
            let media: serde_json::Value = serde_json::from_str(&json).unwrap();
            let streams = media["streams"].as_array().unwrap();
            let container = media["format"]["format_name"].as_str().unwrap();
            match output {
                Output::Mp3 => {
                    assert_eq!(streams.len(), 1);
                    assert_eq!(streams[0]["codec_name"], "mp3");
                    assert_eq!(container, "mp3");
                }
                _ => {
                    let video = streams
                        .iter()
                        .find(|stream| stream["codec_type"] == "video")
                        .unwrap();
                    let audio = streams
                        .iter()
                        .find(|stream| stream["codec_type"] == "audio")
                        .unwrap();
                    assert_eq!(video["height"], 480);
                    assert!(container.contains(output.extension()));
                    if output == Output::Resolve {
                        assert_eq!(video["codec_name"], "h264");
                        assert_eq!(audio["codec_name"], "aac");
                    }
                }
            }
            println!("{} : fichier et flux vérifiés par FFprobe", output.label());
        }
        let remaining: Vec<_> = fs::read_dir(destination.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(remaining.len(), 4, "Fichiers restants : {remaining:?}");
    }

    #[test]
    #[ignore = "utilise FFmpeg portable et la publication stable officielle sur GitHub"]
    fn cancellation_and_official_update() {
        let worker = smoke_worker();
        let directory = TempDir::new().unwrap();
        let folder = directory.path().join("outils");
        fs::create_dir(&folder).unwrap();
        let copied = Worker {
            tools: Tools {
                portable: directory.path().to_path_buf(),
                folder,
            },
            cancel: Arc::clone(&worker.cancel),
            sender: worker.sender.clone(),
            context: worker.context.clone(),
        };
        let target = copied.tools.folder.join("yt-dlp.exe");
        fs::write(&target, b"ancien binaire de test").unwrap();
        assert!(matches!(copied.update().unwrap(), Outcome::Updated(true)));
        assert!(matches!(copied.update().unwrap(), Outcome::Updated(false)));
        assert_eq!(fs::read_dir(&copied.tools.folder).unwrap().count(), 1);
        let mut ffmpeg = component(&worker.tools.folder.join("ffmpeg.exe"), directory.path());
        ffmpeg.args([
            "-nostdin",
            "-stats_period",
            "0.1",
            "-progress",
            "pipe:1",
            "-re",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=320x240:rate=25",
            "-f",
            "null",
            "-",
        ]);
        let mut signalled = None;
        assert_eq!(
            run_process(
                ffmpeg,
                &worker.cancel,
                Some(Duration::from_secs(30)),
                |line| {
                    if signalled.is_none() && line == "progress=continue" {
                        signalled = Some(Instant::now());
                        worker.cancel.store(true, Ordering::Relaxed);
                    }
                }
            )
            .unwrap_err(),
            "Opération annulée."
        );
        let elapsed = signalled
            .expect("FFmpeg devait signaler un traitement actif")
            .elapsed();
        println!("Arrêt de FFmpeg après demande d’annulation : {elapsed:?}");
        assert!(elapsed < Duration::from_secs(4));
    }
}
