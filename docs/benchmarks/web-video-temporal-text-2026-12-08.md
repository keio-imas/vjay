# URL video, temporal images and indexed text validation

Validation on Apple Silicon macOS, 2026-12-08, using the native Metal/VideoToolbox
video adapter, Rust 1.99.1, FFmpeg 8.1.2, yt-dlp 2026.12.06, EJS 0.9.0 and Node.js 25.5.0.
This is a correctness record, not an FPS or throughput benchmark.

## URL video

The reported URL, `https://www.youtube.com/watch?v=NgkXmW7qiCE&list=RDNgkXmW7qiCE`,
passed download, MP4 publication, native GPU decoding and image rendering at a requested
maximum source height of 360. The request downloads one video despite the playlist query.
The regression asserts zero CPU pixel bytes on native platforms and reuses the completed
cache with a missing downloader. Tests do not read browser cookies or credentials, and
temporary downloads are removed after the test.

The previous importer wrote MKV, which the macOS native movie adapter cannot open.
It also did not explicitly enable Node.js: the installed Deno was too old for the EJS
package, leaving YouTube challenge solving unavailable. Imports now select H.264/MP4
and explicitly enable Node.js. The pinned downloader and EJS dependencies were updated.

An isolated loopback HTTP test verifies direct MP4 imports and cache reuse after the
server stops. A legacy-cache fixture verifies H.264/AAC MP4 migration with the original
MKV bytes unchanged and no downloader/network. Cancellation terminates the import's
own child process. The cache retains its existing size, free-space and worker limits.

## Data Mosh

Native GPU tests verify first-frame seeding, Freeze, Reset while frozen, exact Mix=0
bypass including alpha, resizing, motion displacement and feedback decay over equal
elapsed time at different frame intervals. Downstream passes reuse pooled textures,
exercising capture of history before that reuse.

The effect uses two persistent RGBA8 history textures and two GPU copies per rendered
frame. It estimates motion from block brightness gradients, rather than searching for
motion vectors or modifying encoded packets. History storage counts toward the texture
budget. No CPU pixel readback is added to steady playback; explicit test capture still
uses readback to compare pixels.

## Text Stream

Application tests cover scalar-driven indexing in the same tick, LF/CRLF, Unicode,
whitespace, blank and trailing lines, fractional indices, Empty/Clamp/Wrap behavior,
project save/restore and long lyrics within the 256 KiB content limit. Repeated selection
of the same text preserves the prepared image revision. Existing native text-image tests
verify font changes and metadata-driven image updates without preparing the graph again.

## Checks and limits

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo test --workspace`: 161 passed, 54 environment-dependent tests ignored.
- Additional native runs passed for GPU graph rendering, text images, Data Mosh,
  movie edit lists, seeks/loops, aborted-frame recovery, sample outputs and URL caches.
- The supplied public YouTube URL passed the native import/playback regression.
- `cargo build --release --locked` and macOS application bundling passed. Two temporary
  release-mode projects, `Text Stream → Text → Data Mosh → Output`, produced different
  nonempty images for Index 0 and 1 at 320×180. The release binary and signed local app
  were retained; the debug build directory was removed after verification.

Windows runtime validation was not available in this macOS session. The shared shader
and cache code is platform independent; Windows uses its existing native DX12 movie
adapter and recognizes `.venv-web\Scripts\yt-dlp.exe`. YouTube behavior depends on the
site and installed downloader/runtime. Live streams, login-required content and DRM are
unsupported. The first import downloads the video before playback.
