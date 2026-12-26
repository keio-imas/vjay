# Sample projects

[`sample/`](../sample/) contains ten procedural demos and an anime-club two-deck template.
The numbered demos each have six Control Panel items, produce no audio, and require no
external media or sharing SDKs. Previews below are actual 640×360 GPU captures.

## Open a project

Use **Open…** (Cmd / Ctrl + O) and select a `.vjay.json` file. Use **Save As…** before
keeping a variation. From the repository root:

```sh
target/release/vjay --project sample/01-chromatic-fold.vjay.json
# Also open the Program output window
target/release/vjay --project sample/10-dual-projector.vjay.json --output-window
```

Drag controls to adjust values; Shift gives fine adjustment and Cmd / Ctrl snaps values.
Nodes and wires remain editable. Cmd / Ctrl + wheel zooms the Patch; normal wheel input
pans it. Each image node has an independent preview switch in its header.

## Projects

| Project | GPU preview | Controls and structure |
| --- | --- | --- |
| [01 · Chromatic Fold](../sample/01-chromatic-fold.vjay.json) | <img src="images/samples/01-chromatic-fold.png" width="240" alt="Red and violet kaleidoscope"> | Mix two Patterns, then fold, colorize, and add a Screen glow. Adjust Hue, Stripe density, Segments, Turn rate, and Glow. Level = 0 blacks out the image. |
| [02 · Neon Orbits](../sample/02-neon-orbits.vjay.json) | <img src="images/samples/02-neon-orbits.png" width="240" alt="Thin neon rings"> | Two LFOs move GLSL rings. Adjust Speed, Zoom, Ring count, Line width, Palette, and Glow. |
| [03 · Liquid Contours](../sample/03-liquid-contours.vjay.json) | <img src="images/samples/03-liquid-contours.png" width="240" alt="Blue and green liquid contours"> | Five noise octaves generate flowing contours. Adjust Flow speed, Scale, Warp, Contours, Palette, and Highlights. |
| [04 · Tunnel Drive](../sample/04-tunnel-drive.vjay.json) | <img src="images/samples/04-tunnel-drive.png" width="240" alt="Orange checker tunnel"> | Checkerboard → Colorize → 3D Tunnel. Negative Travel speed reverses direction. Adjust Depth repeat, Radius, Twist, Tile density, and Hue. |
| [05 · Orbit Sculpture](../sample/05-orbit-sculpture.vjay.json) | <img src="images/samples/05-orbit-sculpture.png" width="240" alt="Textured torus over a star field"> | Two LFOs rotate a 3D Shape over stars. Shape: 0 Sphere, 1 Cube, 2 Torus, 3 Cylinder. Adjust Object size, Texture, Light, Orbit rate, and Surface hue. |
| [06 · Live Type](../sample/06-live-type.vjay.json) | <img src="images/samples/06-live-type.png" width="240" alt="Japanese and Latin title over ribbons"> | PUNCH or Space enlarges the title; Release seconds controls its return. Edit the EDIT TITLE Text Value node for new text. Font size/Weight and background Hue/Speed are exposed. Weight: 0 Thin, 3 Regular, 6 Bold, 8 Black. |
| [07 · Tempo Prism](../sample/07-tempo-prism.vjay.json) | <img src="images/samples/07-tempo-prism.png" width="240" alt="Beat-driven laser pattern"> | Tempo → Attack/Release → Multiply → Kaleidoscope. BPM sets the beat, Rotation degrees sets excursion, and Release seconds sets the return. HIT triggers manually; tap in the TAP TEMPO node's Inspector. |
| [08 · Mosaic Router](../sample/08-mosaic-router.vjay.json) | <img src="images/samples/08-mosaic-router.png" width="240" alt="Four generated images in a two-by-two grid"> | Four sources feed Grid and Image selector. Focus = 0 shows the grid; 1 shows the selected source. Source index: 0 Orbits, 1 Liquid, 2 Ribbons, 3 Flower. Adjust Grid gap and source motion. |
| [09 · Halftone Print](../sample/09-halftone-print.vjay.json) | <img src="images/samples/09-halftone-print.png" width="240" alt="Red and navy halftone print"> | 3D Transform tilts a halftone over a paper-colored background. Adjust Dot density, Wave mix, Warp, Flow speed, Tilt degrees, and Ink amount. |
| [10 · Dual Projector](../sample/10-dual-projector.vjay.json) | <img src="images/samples/10-dual-projector.png" width="240" alt="Projector A kaleidoscope"> | One shared procedural source branches to A's kaleidoscope and B's tunnel. Shared speed/Warp affect both; A Segments/Rotation and B Travel/Hue are independent. |

## Two output windows

Open `10-dual-projector.vjay.json`:

1. Select the **PROJECTOR A** Output node and press **Open output** in the toolbar.
2. Select **PROJECTOR B** and press **Open output** again.
3. Move each window to its display and press **F11** in that window to toggle fullscreen.

Program shows A. The independent B window displays this feed:

<img src="images/samples/10-dual-projector-b.png" width="480" alt="Projector B tunnel">

## Anime-club two-deck template

Open [anime-club.vjay.json](../sample/anime-club.vjay.json), or run:

```sh
target/release/vjay --project sample/anime-club.vjay.json --output-window
```

The template contains no copyrighted media, local media paths, or external service
connections. Each empty deck shows an animated Pattern until its video or image is ready.

Expand Control Panel with its four-corner button. At 100% zoom, the two decks fit the window with the crossfader in the center. Click the zoom percentage to reset pan and zoom.

1. In Settings, choose the headphone audio output. The DJ's floor audio remains the
   reference; this project routes video audio only to Cue / Headphones.
2. Choose each deck's source independently in Control Panel.
   - Leave **YouTube** off to select local videos, images, mixed folders or `.m3u` / `.m3u8` playlists
     with **Load folder or playlist**.
   - Click **A / YouTube URL** or **B / YouTube URL** in Control Panel, paste the link,
     click **Apply**, then enable that deck’s **YouTube** switch.
     The switch routes the picture, headphone audio and transport controls together.
3. Check each deck’s preview above its waveform. Both follow the selected source before
   the crossfader. The waveform shows elapsed and total time, the playhead and estimated BPM.
   Both decks start in **Relative** mode at 0.1×. Drag to move from the current playhead.
   A click alone keeps the current position. Click the mode button to cycle through
   **Relative → Seek off → Absolute**. Adjust the drag multiplier with **−** and **+**
   or click the number to enter a value. Each deck remembers its settings.
   Each deck also has Rate %, Listen,
   Loop, Play/Pause, Set cue, Cue, held Nudge −/+, and Jog buttons for ±10 and ±100 ms.
   The playback button lights up while playing and shows **Playing**, **Paused**
   or **Idle** for the selected source. Press it once to switch playback.
   Set **Nudge %** from 0 to 20. At 4%, holding Nudge + raises 125% playback to 130%.
   Release it to return to 125%. Jog shifts the playhead while playback continues.
4. Enable **Listen A** or **Listen B** to hear that deck in headphones. Both start off.
   Set **A Vol** and **B Vol** independently. **Master · Listen** sets the combined
   headphone level. Click ↺ to restore a level to its starting value.
   Adjust Rate % to remove drift, Nudge to correct phase, and Jog for small position steps.
   You do not need to know the floor track's BPM. Rate changes also change audio pitch.
5. Crossfade moves the Program image between A at 0 and B at 1. Blackout affects Program
   only; headphone selection and deck transports stay independent. Q toggles A playback;
   W toggles B playback when text inputs are unfocused.

### Map a DJ controller

In MIDI Learn, select **Wheel ms/step** on one deck and turn the platter.
Only a CC can teach this control. A separate touch Note is ignored.
Use **2’s comp** for wheels that send 1 forward and 127 backward. Select
Offset 64 or sign magnitude for other relative encoders. Set the wheel sensitivity
from 0.001 to 100 milliseconds per step (default 5). Repeat on the other deck with its own MIDI
channel or CC number. Map Nudge buttons as gates so release restores the base rate.
Map playback as a momentary button and BPM Sync as a toggle.

### Match a deck to the floor

1. Start playback with **BPM Sync** off and **Rate %** at 100. Enable **Listen** for that deck.
2. **Clip BPM source** defaults to **Auto**. Wait for analysis to finish and check the
   estimate against the clip. Listen volume and headphone mute have no effect on detection.
   If the estimate is missing or off by a factor of two, choose **Tap** and press **Tap clip**
   on several consecutive beats in the video.
   If you know the original BPM, choose **Manual**, enter it and press **Tap clip** once on a beat.
   Each deck measures intervals in media seconds. Files and YouTube keep separate
   tapped tempos and beat origins on each deck. Manual BPM is shared within a deck.
   For YouTube, wait for the URL to finish loading and start playback before tapping.
3. Press **TAP DJ** to the floor beat. Both decks share this clock. If you know the DJ tempo,
   choose **Manual** under **DJ source**, set the BPM and press **Phase zero** on a beat.
   **Phase zero** also lets you correct the beat without changing a tapped BPM.
4. Enable the deck's **BPM Sync** to use DJ BPM divided by clip BPM.
   A 100 BPM clip follows a 125 BPM floor track at 125% speed. **Sync trim %** adjusts this ratio.
5. Press **Align** once to jog to the nearest matching beat. This can jump up to half a clip beat.
   Use headphones and Nudge or Jog to compensate for latency. Align matches beat position only.
   Choose the correct bar or lyric with Seek or Cue. Re-mark the beat when changing clips.

### Program FX

Hold a pad below the crossfader to apply an effect to the mixed picture. Release it
to return to the original picture. Blackout follows the effects. Headphone audio
is independent of the pads.

| Mosaic | Duplicate Grid | Kaleidoscope | Punch Zoom |
| --- | --- | --- | --- |
| Square pixels | 3 × 3 tiles | Rotating mirrored wedges | Center crop |
| **RGB Split** | **Glitch** | **Duotone** | **Invert** |
| Offset color channels | Moving horizontal slices | Indigo and pink | Negative colors |
| **Mirror** | **Flip** | **Ripple** | **Posterize** |
| Horizontal reflection | Vertical flip | Horizontal waves | Six levels per channel |
| **Mono** | **Scanlines** | **Pulse** | **Strobe** |
| Grayscale | Horizontal bands | Zoom on DJ beats | Gate on DJ beats |

The 16 Button gates feed **PROGRAM / FX**. Hold multiple pads to combine effects.
Shift-click a pad to keep it on and Shift-click again to release it.
**FX · Beat** sets the duration of one Pulse or Strobe cycle as a fraction of a DJ beat.
At 1/1 the cycle repeats once per beat. At 1/4 it repeats four times per beat.
**FX · Dry / Wet** blends the original picture with the combined effects.
Click ↺ on either control to restore 1/1 or fully wet.
**Transition** sets the crossfader style. Choose Mix, dip to black or white, three wipe
directions, Iris, Dissolve or Blinds. Both endpoints always show the corresponding deck.

Choose a file, folder or playlist in **Watermark image** and turn on **Watermark**.
Adjust **Size** and drag on **Position**. The overlay follows FX and precedes Blackout.

### Control Panel navigation

Use Cmd or Ctrl and the mouse wheel over Control Panel to zoom around the pointer
from 25% to 400%. Scroll or drag with the middle mouse button to pan. Click the percentage to reset
the view. The project saves the zoom level separately from the patch zoom.
To add URL controls in other projects, use **Pin** next to **Video URL** in Inspector.

Perform view gives the controls more space. Each deck switches between Files → Loadable Video and Internal Browser.
The patch wiring is editable, and Keyboard/MIDI/OSC nodes can replace or extend
the transport buttons. Empty decks do not disable the other deck's headphone route.

See [readout settings](PATCHING_AND_TRANSPORT.md#choose-numeric-or-time-display) to switch
between numeric and time display or apply timecode to other controls.

## Replace sources or processing

- Replace Pattern or GLSL image outputs with Video, Image, or Loadable Video and reuse
  the downstream processing.
- Edit GLSL code and named uniforms in each node's Inspector. Shader sources are embedded
  in the project and do not require separate files.
- Connect rekordbox Title to Live Type's Text input to replace the constant title source.
- Add the required NDI/Syphon OUT, connect an image, and enable Send for external sharing.

Regression tests check Metal rendering, animation, all outputs, and the Live Type PUNCH
signal route at 640×360. These macOS tests do not establish Windows/Linux presentation
support or guarantee a performance frame rate. See [verification](BUILD.md#verification).
