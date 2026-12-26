use super::cache;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use vjay_application::ports::PortResult;
pub(super) fn terminate(child: &mut Child) {
    if child.try_wait().ok().flatten().is_some() {
        return;
    }
    #[cfg(unix)]
    // SAFETY: this process group was created for this downloader only.
    unsafe {
        libc::kill(-(child.id() as i32), libc::SIGTERM);
    }
    let _ = child.kill();
}
fn javascript_args(command: &mut Command, paths: &[PathBuf]) {
    if paths.is_empty() {
        command.args(["--js-runtimes", "node"]);
        return;
    }
    // Reset the default Deno entry once, before registering either candidate.
    command.arg("--no-js-runtimes");
    for path in paths {
        let engine = if path
            .file_stem()
            .is_some_and(|n| n.eq_ignore_ascii_case("deno"))
        {
            "deno"
        } else {
            "node"
        };
        let mut spec = std::ffi::OsString::from(format!("{engine}:"));
        spec.push(path);
        command.arg("--js-runtimes").arg(spec);
    }
}
pub(super) fn run(
    tools: &super::YtdlpAssetFactory,
    url: &str,
    height: u32,
    root: &Path,
    cancel: &AtomicBool,
    process: &Arc<Mutex<Option<Child>>>,
) -> PortResult<()> {
    let ffmpeg = &tools.ffmpeg;
    let mut command = Command::new(&tools.executable);
    javascript_args(&mut command, &tools.javascript);
    command
        .args([
            "--ignore-config",
            "--no-cache-dir",
            "--no-playlist",
            "--playlist-items",
            "1",
            "--no-progress",
            "--no-plugin-dirs",
            "--socket-timeout",
            "15",
            "--retries",
            "2",
            "--fragment-retries",
            "2",
            "--max-filesize",
            "2G",
            "--match-filter",
            "!is_live",
            "--merge-output-format",
            "mp4",
            "--remux-video",
            "mp4",
        ])
        .arg("-f")
        .arg(format!(
            "bv*[height<={height}][vcodec^=avc1]+ba[ext=m4a]/b[height<=?{height}][ext=mp4][vcodec^=?avc1]/bv*[height<={height}][vcodec^=avc1]+ba"
        ))
        .arg("-o")
        .arg(root.join("source.%(ext)s"))
        .env("DENO_DIR", root.join("deno-cache"));
    if ffmpeg.is_absolute() || ffmpeg.components().count() > 1 {
        command.arg("--ffmpeg-location").arg(ffmpeg);
    }
    command.arg("--").arg(url);
    execute(command, root, cancel, process)
}
pub(super) fn remux(
    ffmpeg: &Path,
    source: &Path,
    root: &Path,
    cancel: &AtomicBool,
    process: &Arc<Mutex<Option<Child>>>,
) -> PortResult<()> {
    let mut command = Command::new(ffmpeg);
    command
        .args(["-v", "error", "-nostdin", "-i"])
        .arg(source)
        .args([
            "-map",
            "0:v:0",
            "-map",
            "0:a:0?",
            "-c:v",
            "copy",
            "-tag:v",
            "avc1",
            "-c:a",
            "aac",
            "-movflags",
            "+faststart",
        ])
        .arg(root.join(cache::MEDIA_FILE));
    execute(command, root, cancel, process)
}
fn execute(
    mut command: Command,
    root: &Path,
    cancel: &AtomicBool,
    process: &Arc<Mutex<Option<Child>>>,
) -> PortResult<()> {
    let log = root.join("download.log");
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(File::create(&log).map_err(|e| e.to_string())?));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut slot = process
        .lock()
        .map_err(|_| "Downloader process is unavailable")?;
    if cancel.load(Ordering::Acquire) {
        return Err("URL import cancelled".into());
    }
    let child = command.spawn().map_err(|e| {
        #[cfg(windows)]
        if e.kind() == std::io::ErrorKind::NotFound && command.get_program() == "yt-dlp.exe" {
            return "yt-dlp.exe not found. Put it beside vjay.exe or use --yt-dlp PATH.".into();
        }
        format!(
            "Cannot start {}: {e}. Check the URL video dependencies in docs/BUILD.md",
            command.get_program().to_string_lossy()
        )
    })?;
    *slot = Some(child);
    drop(slot);
    let start = Instant::now();
    let mut next_budget = Instant::now();
    let result = loop {
        let failure = if cancel.load(Ordering::Acquire) {
            Some("URL import cancelled".to_string())
        } else if start.elapsed() > Duration::from_secs(900) {
            Some("URL import timed out after 15 minutes".into())
        } else if Instant::now() >= next_budget {
            next_budget = Instant::now() + Duration::from_millis(500);
            if cache::staging_size(root) > cache::CLIP_LIMIT * 2 {
                Some("URL import exceeds the file size limit".into())
            } else {
                cache::disk_space(root).err()
            }
        } else {
            None
        };
        let mut guard = process
            .lock()
            .map_err(|_| "Downloader process is unavailable")?;
        let child = guard.as_mut().ok_or("Downloader process is unavailable")?;
        if let Some(error) = failure {
            terminate(child);
            let _ = child.wait();
            break Err(error);
        }
        let status = child.try_wait().map_err(|e| e.to_string())?;
        drop(guard);
        if let Some(status) = status {
            break if status.success() {
                Ok(())
            } else {
                Err(format!("URL video import failed: {}", tail(&log)))
            };
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    process
        .lock()
        .map_err(|_| "Downloader process is unavailable")?
        .take();
    result?;
    let bytes = std::fs::metadata(root.join(cache::MEDIA_FILE))
        .map_err(|e| e.to_string())?
        .len();
    if bytes == 0 || bytes > cache::CLIP_LIMIT {
        return Err("URL video is empty or exceeds 2 GiB".into());
    }
    Ok(())
}
fn tail(path: &Path) -> String {
    let Ok(mut f) = File::open(path) else {
        return "See URL and network availability".into();
    };
    let length = f.metadata().map_or(0, |m| m.len());
    let _ = f.seek(SeekFrom::Start(length.saturating_sub(4096)));
    let mut bytes = Vec::new();
    let _ = f.take(4096).read_to_end(&mut bytes);
    failure_summary(&String::from_utf8_lossy(&bytes))
}

fn failure_summary(log: &str) -> String {
    // The status bar fits one line. Keep the actual failure ahead of warnings.
    let mut lines = log.lines().rev().map(str::trim).filter(|s| !s.is_empty());
    let error = lines
        .clone()
        .find_map(|line| line.strip_prefix("ERROR:").map(str::trim));
    if log.contains("No supported JavaScript runtime") {
        let hint = "Select Deno 2.3+ or Node.js 22+ in Settings > Dependencies.";
        return error.map_or_else(|| hint.into(), |message| format!("{message} · {hint}"));
    }
    error
        .or_else(|| lines.next())
        .unwrap_or("Check the URL and network connection")
        .into()
}

#[cfg(test)]
mod tests;
