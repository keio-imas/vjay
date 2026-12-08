# macOS movie loop-boundary regression

## Failure and cause

On Apple M2 Pro / Metal, the saved two-video project reproduced
`Requested video sample was not decoded` using the unchanged Release binary.
An exact-delivery run with `--frames 1130` succeeded; `--frames 1131` failed.
The 113-frame / 30 fps source has a duration of 113/30 seconds. At timeline
18.833333333333332 seconds, floating-point modulo leaves a source position of
3.7666666666666657 seconds, immediately before the end. The adapter's frame-boundary
tolerance rounded that position to key 113; the final valid key is 112.

A native decoder probe confirmed that requesting the duration itself reaches the
reader's end without producing a matching image. The Rust worker treats that error
as terminal, so subsequent render ticks repeat the failure.

## Change

The macOS adapter clamps the rounded key to the final frame in the half-open clip
interval. Metadata that is not ready yet permits only the initial frame. Loop and
range semantics remain in application transport; no platform branches were added
to application. The fix adds constant-time arithmetic to the request path and keeps
the existing hardware session, frame cache, and GPU transfer path.

## Automated checks

The new native regression failed before the fix at source position 0.999999999
seconds with the same decoder error. After the fix it passes with H.264 B-frames
and 10-bit HEVC. It covers a cold seek to the final picture, four complete loops,
and repeatedly holding the final picture. Each source keeps one hardware decoder
session and reports zero CPU pixel-transfer bytes.

The existing native seek/cache and asynchronous-delivery tests also pass, together
with the WebGPU graph test, workspace tests, strict Clippy, and formatting checks.

The rebuilt Release binary completed `--frames 1800` on the same project copy at
320×180. A separate 22-second GUI run at 1920×1080, with a 120 Hz render target and
both preview limits set to Follow render rate, recorded zero render failures.

```sh
CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 cargo test --workspace --locked --offline
CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 cargo test -p vjay-infrastructure --locked --offline --test native_movie --test gpu -- --ignored --test-threads=1
CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo fmt --all --check
```

Original videos and the saved project were read without modification. Native Windows
execution was not part of this validation; the code change is specific to the macOS
adapter. These are correctness checks and do not establish a playback FPS guarantee.
