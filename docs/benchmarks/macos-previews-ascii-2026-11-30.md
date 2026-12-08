# macOS preview pacing and ASCII Art validation

## Workload and method

The desktop comparison used an Apple M2 Pro, macOS 26.4.1, Metal, GPUI 0.3.13 and
wgpu 30.0.2. A copy of the saved 12-node patch used two local H.264 clips at
1920×800 / 30 fps, two generated text sources, transforms, compositors and visible
node previews. The graph extent was 1920×1080 and its configured tick interval was
8.333 ms. Original projects, videos and the read-only rekordbox database were not edited.

The pre-change Release binary was copied before editing. Before and after processes
ran separately for approximately 20 seconds, with `VJAY_FRAME_TRACE` enabled. Each
process was sampled for three seconds starting approximately five seconds after launch.
No compiler or other VJAY GPU test ran during these desktop measurements. Statistics
below use successful ticks in the common monotonic-time window [3, 12] seconds, with
nearest-rank percentiles. There were 871 baseline and 1,069 updated samples in that window.

The measured update used a 60 Hz Program preview limit and 30 Hz node preview limit; the graph
clock and independent output policy retain their configured cadence. This is an
intentional reduction of redundant preview acquisition, not a same-cadence GPU throughput
comparison. The native sample showed substantial main-thread time in
`CAMetalLayer.nextDrawable` before the change; that stack was rarely observed afterward.
[Apple documents that drawable acquisition waits when its pool is exhausted](https://developer.apple.com/documentation/quartzcore/cametallayer/nextdrawable()).

These limits are now configurable under Settings → Video → Editor previews, including
Follow render rate. The measurements above do not characterize that uncapped policy.

## CPU timings

| Trace measure | Before p50 / p95 / p99 (ms) | After p50 / p95 / p99 (ms) |
| --- | --- | --- |
| Tick interval | 8.54 / 16.98 / 25.33 | 8.19 / 11.88 / 15.56 |
| Render call | 4.49 / 9.20 / 16.39 | 0.30 / 0.62 / 0.95 |
| Total tick work | 4.50 / 9.21 / 16.40 | 0.30 / 0.63 / 0.96 |

These are CPU timings, including driver waits inside the render call. They are not GPU
timestamps, newly displayed video frames, or display FPS. The longest updated tick
interval was still 56.24 ms, so UI stalls outside the measured render call remain possible.
A longer performance, physical projector outputs and other Macs were not measured.

The first baseline run recorded failed ticks after approximately 13.2 seconds; its old
error text was not captured. A second baseline run and the updated run recorded none.
This observation does not establish the cause of that intermittent failure. A separate
fault-injection GPU test verifies that a failure after drawable acquisition releases
the frame and permits the next render to succeed.

## The reported green text

The reported `NetRender Gpu:0/0 Slaves:0` and `Rendering: 54.5%` text is present in the
last frame of the supplied army clip, including when FFmpeg decodes the original file
directly. It is part of the video, not a VJAY status overlay. That clip contains 113
frames at 30 fps; the marked frame is frame 112. Excluding the final frame with the
clip's playback range avoids the text without modifying the source file.

Actual VJAY render errors now remain visible for five seconds after successful frames
resume, with Copy error and Dismiss controls. Repeated identical errors are logged once
while retained. Lost/outdated macOS surfaces request reconfiguration, and abandoned
presentations are released on failed frames.

## ASCII Art

The new `Ascii` node implements `Node` and selects its own registered WGSL program.
The shader contains original 5×7 masks for ten ASCII glyphs, samples the source by cell,
and performs luminance selection, tinting, alpha and Mix in a single pass. Steady playback
uses no CPU font rasterization, pixel readback or glyph-atlas allocation. Parameters
expose the ordinary scalar input ports, choices and Control Panel bindings.

GPU assertions cover glyph coverage, source alpha, transparent spaces, green tint,
cell-size changes without preparation, inversion and exact input pixels at Mix = 0.
A temporary copy of the actual video patch was also rendered through ASCII Art at
1280×720 and visually inspected. Its final image capture was an explicit export only.

## Checks

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked`: 155 passed
- Native GPU suites: 6 passed, covering ASCII, presentation-failure recovery, graph
  readback, VideoToolbox playback and all existing sample projects
- Release build and desktop playback trace

Re-run the targeted GPU tests on a native adapter:

```sh
cargo test -p vjay-infrastructure --test ascii --test presentation_failure \
  -- --include-ignored --test-threads=1
```

Windows native execution was not performed for these changes. The shared presentation
contract has a Windows abort adapter. Preview pacing is now shared by the presentation
group, with configurable limits; its native Windows performance has not been measured here.
