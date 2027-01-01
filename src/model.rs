// Copyright (c) 2026 Pascal FROMAGER
// SPDX-License-Identifier: Apache-2.0

use crate::language::{Language, tr};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use url::Url;

pub const RESOLUTIONS: [u32; 5] = [480, 720, 1080, 1440, 2160];

pub fn resolution_label(resolution: u32) -> &'static str {
    match resolution {
        480 => "480p",
        720 => "720p",
        1080 => "1080p",
        1440 => "1440p",
        2160 => "4K",
        _ => "—",
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum Output {
    #[default]
    Mp4,
    WebM,
    Mp3,
    Resolve,
}

impl Output {
    pub const ALL: [Self; 4] = [Self::Mp4, Self::WebM, Self::Mp3, Self::Resolve];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::WebM => "WebM",
            Self::Mp3 => tr(
                "MP3 · Audio seul",
                "MP3 · Audio only",
                "MP3 · Solo audio",
                "MP3 · 仅音频",
            ),
            Self::Resolve => "MP4 · DaVinci Resolve",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Mp4 | Self::Resolve => "mp4",
            Self::WebM => "webm",
            Self::Mp3 => "mp3",
        }
    }
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Preferences {
    pub destination: Option<PathBuf>,
    pub language: Language,
    // Preserve the destination and resolution, but always start in standard MP4.
    #[serde(skip)]
    pub output: Output,
    pub resolution: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoId(String);

impl VideoId {
    pub fn parse(input: &str) -> Option<Self> {
        let input = input.trim();
        if input.len() > 4096 || input.contains(['\\', '\r', '\n', '\t', '\0']) {
            return None;
        }
        let url = Url::parse(input).ok()?;
        if url.scheme() != "https"
            || !url.username().is_empty()
            || url.password().is_some()
            || url.port().is_some()
        {
            return None;
        }
        let path: Vec<_> = url.path_segments()?.collect();
        let id = match (url.host_str()?, path.as_slice()) {
            ("youtu.be", [id]) => (*id).to_owned(),
            ("youtube.com" | "www.youtube.com" | "m.youtube.com", ["watch"]) => {
                let mut ids = url.query_pairs().filter(|(key, _)| key == "v");
                let id = ids.next()?.1.into_owned();
                if ids.next().is_some() {
                    return None;
                }
                id
            }
            (
                "youtube.com" | "www.youtube.com" | "m.youtube.com",
                ["shorts" | "live" | "embed", id],
            ) => (*id).to_owned(),
            _ => return None,
        };
        (id.len() == 11
            && id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')))
        .then_some(Self(id))
    }

    pub fn url(&self) -> String {
        format!("https://www.youtube.com/watch?v={}", self.0)
    }

    pub fn thumbnail_path(&self) -> String {
        format!("/vi/{}/hqdefault.jpg", self.0)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Deserialize)]
pub struct Video {
    pub title: String,
    pub duration: Option<f64>,
    #[serde(default)]
    pub is_live: Option<bool>,
    #[serde(default)]
    pub formats: Vec<MediaFormat>,
}

#[derive(Deserialize)]
pub struct MediaFormat {
    format_id: String,
    ext: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    vcodec: Option<String>,
    acodec: Option<String>,
    has_drm: Option<serde_json::Value>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Selection {
    pub expression: String,
    pub merge: &'static str,
    pub source_extension: &'static str,
    pub two_streams: bool,
}

impl MediaFormat {
    fn eligible(&self) -> bool {
        let mut bytes = self.format_id.bytes();
        matches!(&self.has_drm, None | Some(serde_json::Value::Bool(false)))
            && self.format_id.len() <= 64
            && bytes
                .next()
                .is_some_and(|byte| byte.is_ascii_alphanumeric())
            && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    }

    fn video(&self) -> bool {
        self.vcodec.as_deref().is_some_and(|value| value != "none")
    }

    fn audio(&self) -> bool {
        self.acodec.as_deref().is_some_and(|value| value != "none")
    }

    fn resolution(&self) -> Option<u32> {
        match (self.width, self.height) {
            (Some(width), Some(height)) => Some(width.min(height)),
            (None, height) => height,
            (_, None) => None,
        }
    }
}

impl Video {
    pub fn available(&self, output: Output) -> Vec<u32> {
        RESOLUTIONS
            .into_iter()
            .filter(|&value| self.select(output, Some(value)).is_some())
            .collect()
    }

    pub fn select(&self, output: Output, resolution: Option<u32>) -> Option<Selection> {
        if output == Output::Mp3 {
            let format = self
                .formats
                .iter()
                .rev()
                .filter(|entry| entry.eligible() && entry.audio());
            let audio = format
                .clone()
                .find(|entry| !entry.video())
                .or_else(|| format.clone().next())?;
            return Some(Selection {
                expression: audio.format_id.clone(),
                merge: "mp4",
                source_extension: "mp3",
                two_streams: false,
            });
        }

        // yt-dlp returns formats in ascending preference order.
        let formats = self.formats.iter().rev().filter(|entry| entry.eligible());
        let (video_ext, audio_ext, merge) = match output {
            Output::Mp4 => (Some("mp4"), Some("m4a"), "mp4"),
            Output::WebM => (Some("webm"), Some("webm"), "webm"),
            Output::Resolve => (None, None, "mkv"),
            Output::Mp3 => unreachable!(),
        };
        let audio = formats.clone().find(|entry| {
            entry.audio()
                && !entry.video()
                && audio_ext.is_none_or(|ext| entry.ext.as_deref() == Some(ext))
        });
        let video = formats.clone().find(|entry| {
            entry.video()
                && entry.resolution() == resolution
                && video_ext.is_none_or(|ext| entry.ext.as_deref() == Some(ext))
                && (entry.audio() || audio.is_some())
        })?;
        let (expression, source_extension, two_streams) = if video.audio() {
            let ext = match video.ext.as_deref()? {
                "mp4" => "mp4",
                "webm" => "webm",
                "mkv" => "mkv",
                "mov" => "mov",
                "3gp" => "3gp",
                _ => return None,
            };
            (video.format_id.clone(), ext, false)
        } else {
            (
                format!("{}+{}", video.format_id, audio?.format_id),
                merge,
                true,
            )
        };
        Some(Selection {
            expression,
            merge,
            source_extension,
            two_streams,
        })
    }
}

pub fn duration_label(seconds: f64) -> String {
    let seconds = seconds.max(0.0) as u64;
    if seconds >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_preferences_keep_quality_and_folder_but_start_in_mp4() {
        for format in ["Resolve", "WebM", "Mp3", "Mp4"] {
            let json =
                format!(r#"{{"output":"{format}","resolution":1080,"destination":"Videos"}}"#);
            let mut prefs: Preferences = serde_json::from_str(&json).unwrap();
            assert_eq!(prefs.output, Output::Mp4);
            assert_eq!(prefs.language, Language::French);
            prefs.output = Output::Resolve;
            prefs.language = Language::English;
            let stored = serde_json::to_string(&prefs).unwrap();
            let next: Preferences = serde_json::from_str(&stored).unwrap();
            assert_eq!(next.output, Output::Mp4);
            assert_eq!(next.language, Language::English);
            assert_eq!(next.resolution, Some(1080));
            assert_eq!(next.destination, Some(PathBuf::from("Videos")));
        }
    }

    #[test]
    fn limits_urls_to_one_canonical_youtube_video() {
        let canonical = "https://www.youtube.com/watch?v=aB_-0123456";
        for input in [
            canonical,
            " https://youtu.be/aB_-0123456?si=abc ",
            "https://m.youtube.com/shorts/aB_-0123456",
            "https://youtube.com/watch?v=aB_-0123456&list=PLx",
        ] {
            assert_eq!(VideoId::parse(input).unwrap().url(), canonical);
        }
        for input in [
            "file:///C:/Windows",
            "--exec=calc",
            "https://youtube.com.evil.test/watch?v=aB_-0123456",
            "https://youtu.be@evil.test/aB_-0123456",
            "https://x@youtu.be/aB_-0123456",
            "https://youtu.be:1234/aB_-0123456",
            "https://youtu.be/aB_-0123456/extra",
            "https://youtu.be/aB_-0123456%22",
            "https://youtube.com/watch?v=aB_-0123456&v=aaaaaaaaaaa",
            "https://youtube.com/playlist?list=PLx",
            "https://youtu.be/aB_-0123456\n?x=3",
            "http://youtu.be/aB_-0123456",
        ] {
            assert!(VideoId::parse(input).is_none(), "{input}");
        }
    }

    #[test]
    fn chooses_only_available_exact_formats_and_filters_untrusted_ids() {
        let video: Video = serde_json::from_str(r#"{"title":"Démo","formats":[
            {"format_id":"140","ext":"m4a","vcodec":"none","acodec":"mp4a"},
            {"format_id":"251","ext":"webm","vcodec":"none","acodec":"opus"},
            {"format_id":"137","ext":"mp4","width":1080,"height":1920,"vcodec":"avc1","acodec":"none"},
            {"format_id":"248","ext":"webm","width":1920,"height":1080,"vcodec":"vp9","acodec":"none"},
            {"format_id":"h264/best","ext":"mp4","width":2560,"height":1440,"vcodec":"avc1","acodec":"none"},
            {"format_id":"401","has_drm":true,"ext":"mp4","width":3840,"height":2160,"vcodec":"av1","acodec":"none"}
        ]}"#).unwrap();
        assert_eq!(video.available(Output::Mp4), [1080]);
        assert_eq!(
            video.select(Output::Mp4, Some(1080)).unwrap().expression,
            "137+140"
        );
        assert_eq!(
            video.select(Output::WebM, Some(1080)).unwrap().expression,
            "248+251"
        );
        assert_eq!(
            video.select(Output::Resolve, Some(1080)).unwrap().merge,
            "mkv"
        );
        assert_eq!(video.select(Output::Mp3, None).unwrap().expression, "251");
        assert!(video.select(Output::WebM, Some(480)).is_none());
    }
}
