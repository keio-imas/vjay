# VJAY

A node-based VJ application built with Rust, GPUI, and WebGPU through wgpu.
Create visual patches, build custom performance controls, and route multiple video outputs.

![VJAY mixing two GLSL sources into a neon kaleidoscope, with live node previews and custom performance controls](docs/images/vjay-studio.png)

See [docs](docs/INDEX.md) for architecture, usage, and sample projects.

## Build

```sh
cargo build --release
cargo run --release
```

## Dependencies

- Rust 1.95 or later. Cargo manages the Rust dependencies and pins versions in `Cargo.lock`.
- macOS with Metal and Apple Command Line Tools, or Windows with a DirectX 12 GPU.
- Windows source builds: MSVC C++ Build Tools, Windows SDK with FXC, CMake, and Strawberry Perl
  on `PATH` for the bundled SQLCipher/OpenSSL dependency. Windows video playback requires
  Media Foundation and a DXVA-capable codec/driver; camera input is macOS-only.
- Optional video sharing integrations include NDI Runtime, Syphon and the Windows Spout bridge.

## External Dependencies

FFmpeg includes `ffmpeg` for media processing and `ffprobe` for metadata. URL imports
use `yt-dlp`. For YouTube, install [Deno 2.3+ or Node.js 22+](https://github.com/yt-dlp/yt-dlp/wiki/EJS).

**Windows · PowerShell**

```powershell
winget install -e --id Gyan.FFmpeg
winget install -e --id yt-dlp.yt-dlp
winget install -e --id DenoLand.Deno
```

**macOS · Terminal**

```sh
brew install ffmpeg yt-dlp deno
```

### How to use

1. Restart VJAY and open **Settings → Dependencies → Check paths**. Auto-detect is on by default.
2. For a missing tool, click **Browse** to select the executable or paste its folder path.
   Click **Apply** and restart VJAY. With auto-detection off, blank fields use only `PATH`.
3. Add **Internal Browser**, paste a video URL in Inspector and connect **Image** to **Output**.
   Playback starts after the download finishes. For local files, use **Video** instead.

See [build and integration setup](docs/BUILD.md) and [dependency licenses](docs/THIRD_PARTY.md).
