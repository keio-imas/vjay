# macOS edit-list and audio-tail video regression

## Reproduction

The supplied `error_proj.json` has a complete output graph. Its Files control selects
media from a local folder; its saved video asset is `09_Light_Colors.mp4`.
The media uses H.264 at 30000/1001 fps, 5,084 video pictures, and longer AAC audio.
AVFoundation reports a 169.637-second video track and a 169.666328798-second asset.
FFprobe reports different container/audio endpoints because AAC trimming is interpreted
differently; the video sample count and frame rate agree.

The unchanged v0.5.0 Release binary reproduced `Requested video sample was not decoded`
using a temporary copy of this project with the video playhead set to 99%.
The original project and media were read without modification.

## Cause and change

The MP4 edit list maps the first media PTS, 0.033366667 seconds, onto track time zero.
The last compressed sample has media PTS 169.636133333, but VideoToolbox emits its image
at output PTS 169.602766667. Matching that callback against media PTS discards a valid
image and eventually reports the reader's end as a decoder failure.
The previous duration-based clamp did not fix this distinction, and also inferred frame
bounds from the longer audio/container timeline.

The PAL now caches edit-list mappings and actual video sample bounds, maps requests and
reader resets to the correct clock, and matches callbacks against output PTS. HEVC
sample normalization retains output PTS. A native frame-key bound reuses the final video
picture throughout the audio tail while preserving the full transport duration.

[Apple's output timestamp documentation](https://developer.apple.com/documentation/coremedia/cmsamplebuffergetoutputpresentationtimestamp(_:))
describes its role after trimming and time mapping.

Decode errors now identify the original filename and requested frame. Background media
loading no longer replaces an existing patch-validation diagnostic with `Loading video…`.
Messages such as `Blend #17: connect Layer` remain valid connection diagnostics during
editing; the test does not remove required-input validation or create connections.

## Automated regression

The native pixel test uses a red first picture, green middle pictures, a blue last picture,
and an AAC tail longer than the video. It checks H.264 B-frames at 30000/1001 fps and HEVC
at 25 fps with `hev1` sample normalization. Four repeated first/middle/end seeks return
the correct colors; multiple positions in the audio tail reuse the cached final picture
without reader resets. Each source retains one hardware decoder and reports zero CPU
pixel-transfer bytes. Explicit test capture is separate from normal GPU playback.

Existing native seek/cache, asynchronous-delivery, and loop-boundary regressions pass.
A portable session regression checks that a pending file job cannot hide an incomplete
patch diagnostic, and that ordinary loading remains a status after reconnection.

The rebuilt Release app was then checked with copies of the supplied project at 320×180:

- Original state: 240 exact-delivery frames.
- Playhead starting at 99%: 720 frames through the end and loop restart. The unchanged
  binary failed the same setup within 240 frames.
- Playhead starting at 99%, speed set to 8×: 3,600 frames spanning multiple complete loops.

All runs completed. A separate 22-second 1920×1080 GUI run starting near the end, with
both preview limits set to Follow render rate and a 120 Hz scheduling target, recorded
zero render failures. Audio monitoring was muted. These runs changed temporary copies;
the supplied project and source media remained untouched.

```sh
CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 cargo test -p vjay-infrastructure --locked --offline --test movie_timing --test native_movie -- --ignored --test-threads=1
CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 cargo test -p vjay-application --locked --offline background_loading_does_not_replace
```

Validation uses Apple M2 Pro / Metal. Native Windows execution was not performed for this
macOS PAL change. These correctness checks do not establish a playback FPS guarantee.
