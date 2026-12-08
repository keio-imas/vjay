#![cfg(target_os = "macos")]
use std::{path::Path, sync::Arc};
use vjay_application::{ports::*, session::Session};
use vjay_domain::{builtins::registry, graph::Connection};
use vjay_infrastructure::{
    gpu::WgpuRuntimeFactory,
    media::{FfmpegDecoderFactory, macos::MetalMovieFactory},
    storage::JsonProjectStore,
};

fn fixture(path: &Path, codec: &str, rate: &str, frames: u32) {
    let input = format!("color=lime:s=160x90:r={rate}:d=1.01");
    let filter = format!(
        "drawbox=color=red:t=fill:enable='eq(n,0)',drawbox=color=blue:t=fill:enable='eq(n,{})'",
        frames - 1
    );
    let mut command = std::process::Command::new("ffmpeg");
    command.args([
        "-v",
        "error",
        "-f",
        "lavfi",
        "-i",
        &input,
        "-vf",
        &filter,
        "-frames:v",
        &frames.to_string(),
        "-c:v",
        codec,
        "-pix_fmt",
        "yuv420p",
    ]);
    if codec == "libx264" {
        command.args([
            "-x264-params",
            "b-adapt=0:keyint=15:scenecut=0",
            "-bf",
            "3",
            "-threads",
            "1",
        ]);
    } else {
        command.args(["-allow_sw", "0", "-tag:v", "hev1"]);
    }
    let video = path.with_extension("video.mp4");
    let output = command.arg(&video).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let output = std::process::Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-i",
            video.to_str().unwrap(),
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=48000:cl=stereo",
            "-map",
            "0:v:0",
            "-map",
            "1:a:0",
            "-c:v",
            "copy",
            "-c:a",
            "aac",
            "-t",
            "1.4",
        ])
        .arg(path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn pixel(session: &mut Session) -> [u8; 4] {
    session.render_at(0.0).unwrap();
    let frame = session.capture().unwrap();
    frame.rgba[(45 * 160 + 80) * 4..][..4].try_into().unwrap()
}

#[test]
#[ignore = "requires Metal, VideoToolbox and FFmpeg; verifies edit lists and an audio tail with actual pixels"]
fn edit_lists_preserve_first_last_pictures_and_hold_video_through_the_audio_tail() {
    let directory = tempfile::tempdir().unwrap();
    let runtime = WgpuRuntimeFactory::headless(
        Arc::new(FfmpegDecoderFactory::new("ffmpeg".into(), "ffprobe".into())),
        vjay_infrastructure::gpu::programs::builtin_programs(),
    )
    .unwrap()
    .with_gpu_video(Some(Arc::new(MetalMovieFactory::new(
        "ffmpeg".into(),
        "ffprobe".into(),
    ))));
    for (codec, rate, frames) in [
        ("libx264", "30000/1001", 30),
        ("hevc_videotoolbox", "25", 25),
    ] {
        let path = directory.path().join(format!("{codec}.mp4"));
        fixture(&path, codec, rate, frames);
        let mut session = Session::new(
            Box::new(registry()),
            &runtime,
            Box::new(JsonProjectStore::new(directory.path().join("unused.json"))),
            Extent::new(160, 90).unwrap(),
        )
        .unwrap();
        let output = session.project().output.unwrap();
        let video = session.import_video(path, None).unwrap();
        session
            .connect(Connection {
                from: video,
                output: 0,
                to: output,
                input: 0,
            })
            .unwrap();
        for _ in 0..3 {
            session.render_at(0.0).unwrap();
        }
        assert!(
            session.clip_position(video).unwrap().duration > 1.1,
            "transport must retain the longer audio/container duration"
        );
        for _ in 0..4 {
            session.seek_clip(video, 0.0).unwrap();
            let first = pixel(&mut session);
            assert!(
                first[0] > 225 && first[1] < 25 && first[2] < 25,
                "{codec}: the first picture must be red, not the next green picture: {first:?}"
            );
            session.seek_clip(video, 0.4).unwrap();
            let middle = pixel(&mut session);
            assert!(
                middle[1] > 225 && middle[0] < 25 && middle[2] < 25,
                "{codec}: {middle:?}"
            );
            session.seek_clip(video, 0.85).unwrap();
            let last = pixel(&mut session);
            assert!(
                last[2] > 225 && last[0] < 25 && last[1] < 25,
                "{codec}: the actual final picture must be blue: {last:?}"
            );
            let resets = session.media_metrics().seek_resets;
            for fraction in [0.9, 0.95, 0.999999] {
                session.seek_clip(video, fraction).unwrap();
                assert_eq!(pixel(&mut session), last, "{codec}: audio tail {fraction}");
            }
            assert_eq!(
                session.media_metrics().seek_resets,
                resets,
                "holding the audio tail must reuse the cached final picture"
            );
        }
        let metrics = session.media_metrics();
        assert_eq!(metrics.decoder_starts, 1);
        assert_eq!(metrics.cpu_pixel_bytes, 0);
    }
}
