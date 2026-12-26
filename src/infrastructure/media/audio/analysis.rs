//! Offline analysis runs independently of the output device and realtime mixer.
use super::*;
use std::{
    io::{BufReader, Read},
    path::Path,
    process::{Command, Stdio},
    sync::{OnceLock, Weak},
};
use vjay_application::audio::Analysis;

mod beats;
type Slot = OnceLock<Arc<Analysis>>;
struct Job {
    asset: AssetId,
    path: PathBuf,
    result: Arc<Slot>,
}

#[derive(Default)]
pub(super) struct Cache(Vec<Job>);
impl Cache {
    pub fn get(&self, asset: AssetId) -> Option<&Arc<Analysis>> {
        // An untracked asset (e.g. above the source limit) is unavailable,
        // distinct from a running job that has not published peaks yet.
        static UNAVAILABLE: Slot = Slot::new();
        match self.0.iter().find(|j| j.asset == asset) {
            Some(job) => job.result.get(),
            None => Some(UNAVAILABLE.get_or_init(Arc::default)),
        }
    }
    pub fn prepare(&mut self, plan: &AudioPlan, assets: &[MediaAsset], ffmpeg: &Path) {
        let mut next = Vec::<Job>::new();
        for asset in plan.analysis_assets() {
            if next.iter().any(|j| j.asset == asset) {
                continue;
            }
            let Some(media) = assets.iter().find(|m| m.id == asset) else {
                continue;
            };
            let path = media.path.clone();
            let result = self
                .0
                .iter()
                .chain(&next)
                .find(|j| j.path == path)
                .map(|j| j.result.clone())
                .unwrap_or_else(|| {
                    let slot = Arc::new(Slot::new());
                    if vjay_application::media::is_still_path(&path) {
                        let _ = slot.set(Arc::default());
                    } else {
                        let target = Arc::downgrade(&slot);
                        let file = path.clone();
                        let tool = ffmpeg.to_owned();
                        if std::thread::Builder::new()
                            .name("track-analysis".into())
                            .spawn(move || {
                                let data = decode(&tool, &file, &target).unwrap_or_default();
                                if let Some(slot) = target.upgrade() {
                                    let _ = slot.set(Arc::new(data));
                                }
                            })
                            .is_err()
                        {
                            let _ = slot.set(Arc::default());
                        }
                    }
                    slot
                });
            next.push(Job {
                asset,
                path,
                result,
            });
            if next.len() == 8 {
                break;
            }
        }
        self.0 = next;
    }
}

fn decode(tool: &Path, file: &Path, target: &Weak<Slot>) -> Option<Analysis> {
    if target.strong_count() == 0 {
        return None;
    }
    let mut child = Command::new(tool)
        .args([
            "-v",
            "error",
            "-nostdin",
            "-threads",
            "1",
            "-filter_threads",
            "1",
            "-protocol_whitelist",
            "file,pipe",
            "-i",
        ])
        .arg(file)
        .args([
            "-map", "0:a:0", "-vn", "-sn", "-dn", "-ac", "1", "-ar", "8000", "-f", "s16le",
            "pipe:1",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut reader = BufReader::with_capacity(32768, child.stdout.take()?);
    let mut track = Envelope::default();
    let mut frame = [0u8; 80];
    while target.strong_count() != 0 && reader.read_exact(&mut frame).is_ok() {
        track.push(
            frame
                .as_chunks::<2>()
                .0
                .iter()
                .map(|s| i16::from_le_bytes(*s) as f32 / 32768.),
        );
    }
    drop(reader);
    if target.strong_count() == 0 {
        let _ = child.kill();
    }
    let status = child.wait().ok()?;
    (status.success() && target.strong_count() != 0).then(|| track.finish())
}

// A 5 ms envelope, progressively merged for long sets. Never retain raw PCM.
#[derive(Default)]
struct Envelope {
    frames: usize,
    peaks: Vec<f32>,
    stride: usize,
    lead: usize,
    onsets: Vec<f32>,
    bass: f32,
    previous: [f32; 2],
}
impl Envelope {
    fn push(&mut self, frame: impl Iterator<Item = f32>) {
        let (mut peak, mut full, mut low) = (0.0_f32, 0., 0.);
        for sample in frame {
            self.bass += 0.13 * (sample - self.bass);
            peak = peak.max(sample.abs());
            full += sample * sample;
            low += self.bass * self.bass;
        }
        if self.onsets.is_empty() {
            self.lead = self.frames;
        }
        if self.onsets.len() < 200 * 120 && (!self.onsets.is_empty() || peak > 0.002) {
            let energy = [full, low].map(|e| (1. + 30. * e).ln());
            let flux =
                (energy[0] - self.previous[0]).max(0.) + (energy[1] - self.previous[1]).max(0.);
            self.onsets.push(flux);
            self.previous = energy;
        }
        self.stride = self.stride.max(1);
        if self.frames.is_multiple_of(self.stride) {
            if self.peaks.len() == 65536 {
                for i in 0..32768 {
                    self.peaks[i] = self.peaks[2 * i].max(self.peaks[2 * i + 1]);
                }
                self.peaks.truncate(32768);
                self.stride *= 2;
            }
            self.peaks.push(peak);
        } else if let Some(p) = self.peaks.last_mut() {
            *p = p.max(peak);
        }
        self.frames += 1;
    }

    fn finish(self) -> Analysis {
        let (bpm, offset, confidence) = beats::estimate(&self.onsets);
        let high = self.peaks.iter().copied().fold(0.001, f32::max);
        Analysis {
            bpm,
            confidence,
            offset: if bpm > 0. {
                (offset + self.lead as f32 / 200.).rem_euclid(60. / bpm)
            } else {
                0.
            },
            seconds: self.frames as f64 / 200.,
            peaks: self
                .peaks
                .iter()
                .map(|p| (255. * (p / high).sqrt()) as u8)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests;
