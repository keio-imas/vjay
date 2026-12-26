//! Machine-local preferences. Projects never specify executable paths.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const TOOLS: [(&str, &str); 4] = [
    ("ffmpeg", "FFmpeg"),
    ("ffprobe", "ffprobe"),
    ("yt-dlp", "yt-dlp"),
    ("javascript", "Deno / Node.js"),
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DependencySettings {
    pub automatic: bool,
    pub paths: [String; 4],
}
impl Default for DependencySettings {
    fn default() -> Self {
        Self {
            automatic: true,
            paths: Default::default(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Tool {
    pub path: PathBuf,
    pub fallback: Option<PathBuf>,
    pub found: bool,
    pub from_cli: bool,
}
impl Tool {
    pub fn candidates(&self) -> impl Iterator<Item = &PathBuf> {
        self.found
            .then_some(&self.path)
            .into_iter()
            .chain(&self.fallback)
    }
}
pub type Report = [Tool; 4];

pub trait DependencyResolver: Send + Sync {
    fn resolve(&self, settings: &DependencySettings) -> Report;
}

pub fn missing(report: &Report) -> String {
    TOOLS
        .iter()
        .zip(report)
        .filter_map(|((_, name), tool)| (!tool.found).then_some(*name))
        .collect::<Vec<_>>()
        .join(", ")
}
