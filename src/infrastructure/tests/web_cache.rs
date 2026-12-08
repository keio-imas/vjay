use std::{
    hash::{Hash, Hasher},
    io::{Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use vjay_application::{asset_sources::AssetSourceFactory, media::FrameDelivery};
use vjay_domain::execution::AssetRequest;
use vjay_infrastructure::web_media::{YtdlpAssetFactory, default_executable};

fn request(url: String) -> AssetRequest {
    AssetRequest {
        provider: "web-video",
        selection_parameter: None,
        file_output: false,
        location: url,
        options: Default::default(),
    }
}
fn fixture(path: &Path) {
    let result = std::process::Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=blue:s=160x90:r=24:d=0.5",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=0.5",
            "-c:v",
            "libx264",
            "-threads",
            "1",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
        ])
        .arg(path)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
fn codecs(path: &Path) -> String {
    let output = std::process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_name",
            "-of",
            "csv=p=0",
        ])
        .arg(path)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}
struct Server {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
    url: String,
}
impl Server {
    fn new(file: &Path) -> Self {
        let bytes = std::fs::read(file).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/test.mp4", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::spawn(move || {
            while !flag.load(Ordering::Acquire) {
                let Ok((mut socket, _)) = listener.accept() else {
                    std::thread::sleep(Duration::from_millis(10));
                    continue;
                };
                socket
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                socket
                    .set_write_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut request = [0u8; 8192];
                let Ok(size) = socket.read(&mut request) else {
                    continue;
                };
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    bytes.len()
                );
                let _ = socket.write_all(header.as_bytes());
                if !request[..size].starts_with(b"HEAD ") {
                    let _ = socket.write_all(&bytes);
                }
            }
        });
        Self {
            stop,
            thread: Some(thread),
            url,
        }
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.thread.take().unwrap().join().unwrap();
    }
}
#[test]
#[ignore = "requires FFmpeg, yt-dlp, loopback networking and cache space; no external network"]
fn direct_http_mp4_imports_and_cached_playback_needs_no_downloader() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("fixture.mp4");
    fixture(&source);
    let server = Server::new(&source);
    let request = request(server.url.clone());
    let executable = default_executable(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let cache = directory.path().join("cache");
    let factory = YtdlpAssetFactory::new(executable, "ffmpeg".into()).with_cache(cache.clone());
    let asset = factory
        .start(&request)
        .unwrap()
        .poll(FrameDelivery::Exact)
        .unwrap()
        .unwrap();
    assert_eq!(asset.path().extension().unwrap(), "mp4");
    assert_eq!(
        std::fs::read(asset.path()).unwrap(),
        std::fs::read(&source).unwrap()
    );
    assert!(codecs(asset.path()).contains("h264"));
    drop(server);
    let cached =
        YtdlpAssetFactory::new("missing-downloader".into(), "ffmpeg".into()).with_cache(cache);
    let reused = cached
        .start(&request)
        .unwrap()
        .poll(FrameDelivery::Exact)
        .unwrap()
        .unwrap();
    assert_eq!(reused.path(), asset.path());
}

#[test]
#[ignore = "requires FFmpeg and cache space; no network or downloader"]
fn legacy_mkv_cache_is_remuxed_without_touching_the_original_or_downloading_again() {
    let directory = tempfile::tempdir().unwrap();
    let request = request("https://example.invalid/legacy".into());
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    request.hash(&mut hash);
    let cache_entry = directory.path().join(format!("{:016x}", hash.finish()));
    std::fs::create_dir(&cache_entry).unwrap();
    let original = cache_entry.join("source.mkv");
    fixture(&original);
    let before = std::fs::read(&original).unwrap();
    let factory = YtdlpAssetFactory::new("missing-downloader".into(), "ffmpeg".into())
        .with_cache(directory.path().into());
    let asset = factory
        .start(&request)
        .unwrap()
        .poll(FrameDelivery::Exact)
        .unwrap()
        .unwrap();
    assert_eq!(asset.path(), cache_entry.join("source.mp4"));
    let codecs = codecs(asset.path());
    assert!(
        codecs.contains("h264") && codecs.contains("aac"),
        "{codecs}"
    );
    assert_eq!(std::fs::read(original).unwrap(), before);
}
