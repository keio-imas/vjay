# User guide

VJAY is a node-based VJ application. Build a visual patch, connect typed ports yourself,
and pin the controls you need for performance. Start with a [sample](SAMPLES.md), or add
nodes to a new project containing an unconnected Output.

## Projects and workspace

Use New / Open / Save / Save As in the toolbar. Shortcuts are Cmd / Ctrl + N / O / S;
Save As is Cmd / Ctrl + Shift + S. New projects start as Untitled and ask for a path on
first save. An asterisk marks unsaved changes. New and Open offer Save / Discard / Cancel
when needed. A failed Open preserves the current project and its location.

Projects store graph wiring, asset references, controls, node positions, panel layout,
and patch zoom. Media files remain external references. Use Save As to keep multiple
sets or variations. A relocated media file can be selected again on its source node.

Drag panel dividers to resize the browser, Inspector, upper panels, and Patch.
Choose the connected nodes icon for Patch mode or the four pads for Perform mode.
Perform expands the control area. Pan with the wheel or middle-button drag. Cmd / Ctrl + wheel
zooms from 25% to 400% around the cursor; Reset view restores 100% and the origin.

## Panel windows

Use the four-corner button on **Program**, **Control Panel**, **Nodes**, or **Project**
to fill the current window with that panel. The studio toolbar and panel header hide.
Move the pointer to the top edge to reveal the header. Click the inward corners
or press Esc to restore the previous layout. Esc dismisses an open menu or dialog first.

**F11** toggles native fullscreen for the focused studio, detached panel, or Output window.
Panel expansion and native fullscreen are independent. For example, expand Control Panel
in a window, then press F11 to fill the display. Press F11 again to keep just Control Panel
in the window, or press Esc to restore the studio layout without leaving native fullscreen.

Use the outward arrow to open a panel in another window. Control Panel, Nodes, and Project share
the same project and playback clock. Click the inward arrow or close the panel window to
return it to the studio. Each detached panel can expand independently.

To place Program on a projector, click the outward arrow in the Program header.
The main output opens in a movable window on the studio display. Drag its title bar
to the projector and press **F11**. Press **F11** again to move it back.
If the feed is already fullscreen, the arrow restores its existing window.
These actions leave the saved video settings unchanged.

## Patch editing

| Action | Operation |
| --- | --- |
| Add a node | Search/filter the browser; choose a result; the node appears in the visible canvas center |
| Open the palette | Tab at the pointer; Enter or click to add; Esc/Tab/outside click closes |
| Select | Click; Shift / Cmd / Ctrl + click toggles membership |
| Select a region | Drag empty space; modifier keys add to the selection |
| Select all | Cmd / Ctrl + A |
| Move | Drag a selected header; Esc cancels |
| Delete | Backspace / Delete removes selected nodes, wires, and their control references |
| Duplicate | Alt / Option + header drag, or Cmd / Ctrl + D |
| Copy / paste / cut | Cmd / Ctrl + C / V / X, or the context menu |
| Connect | Drag an output to an input, or an unconnected input to an output |
| Reconnect | Drag a connected input to another input or another output |
| Disconnect | Input context menu, cable menu, or Inspector |
| Insert into a wire | Right-click a cable, search compatible nodes, then Enter or click a result |

Adding a node or importing a file does not create connections. Invalid wiring, cycles,
Esc, or dropping a reconnect on empty space preserves the original wire. Copy/paste keeps
selected internal wires, settings, values, and asset references; external wires and control
assignments are not copied. Text fields retain normal text-editing shortcuts.

Open **Settings** with the sliders icon or **Cmd+,** / **Ctrl+,**.
Hover over an icon for 350 ms to see its action. To hide these names in all windows,
choose **General → Icon tooltips → Off** and click **Apply**. The default is **On**.

Ports have distinct types: Image, Value, Audio, Text, and File. Nodes may have multiple
outputs, and parameters expose scalar input ports. Choose the intended output explicitly.

### Parameters and previews

Drag a parameter bar or drag its number vertically. Click a number to type a value.
Shift reduces drag sensitivity to one tenth; Cmd / Ctrl snaps to useful increments.
These modifiers also work on Slider, Knob, Number, and XY pad. Shift-drag on an XY pad
is relative to its current value.

Inspector uses named menus for choices such as Blend mode, Compare, Easing, and Loop.
A parameter driven by a wire is read-only until disconnected. The same choices can still
be driven by scalar signals.

Use the header's preview switch for each image-producing node. Previews show the first
image output and are saved with the project. A disconnected node may render a preview
without joining Program. A failed optional preview reports its own error.

## Control Panel

Add Slider, Knob, Toggle, Button, XY pad, Number, Meter, Label, Files, or Menu from the **+** menu.
This also creates the corresponding unconnected control node. Parameter **Pin**, numeric
output **Meter**, text output labels, and **Pin Files to Control Panel** provide other bindings.

Select a control title to edit its name, range, widget, and binding in Inspector. Only the
current binding is shown; **Change target** opens a searchable list. XY pad controls two
adjacent parameters; output meters and labels are read-only.

Drag the title or the small top grip to move a control. Drag its lower-right corner
to resize it. The selected control has a × button for removal. A slider or meter
becomes vertical when its height exceeds its width.

Unlock the panel to access three independent toolbar switches. **Show grid** draws
an 8-unit grid. **Snap to grid** aligns the top-left corner during moves and the
bottom-right corner during resizes. **Snap to items** matches nearby edges and
aligns centers when moving. Item alignment takes priority within five screen pixels.
Hold Alt (Option on macOS) to bypass snapping. The project saves all three switches.

In Inspector, click the eye icon to show or hide the label without deleting the name.
Choose a swatch or click the hex value to enter a custom six-digit RGB color.
Each control saves its appearance with the project.

Click the open padlock to hide editing handles and use the full pad surface during a set.
Click the closed padlock to resume arranging controls. For a dedicated controller display,
open **Control Panel** with the outward arrow, move it to the desired monitor, and click its
four-corner button.

### Menu and type conversion

Choose **+ → Menu**. Select its title and click **Edit menu items…** in Inspector.
Enter one item per line. The list accepts 1–128 nonempty lines and trims surrounding spaces.
The selected name appears on the control. The Menu node sends the zero-based **Index**
and the selected **Text** together. For example, wire Index to a selector and Text to
a Text node. Pin an existing choice parameter to use its built-in options directly.

Search for **Cast** in Nodes.

| Node | Input | Output |
| --- | --- | --- |
| Number to Text | Value | Auto, fixed decimals (0–9), or timecode from seconds |
| Text to Number | Text | A finite number or elapsed seconds from signed hh:mm:ss.fff. Invalid input gives Fallback and Valid = 0 |
| File to Text | File | Name including extension, stem, extension without the dot, and path |

For a BPM overlay, wire Tap tempo BPM to Number to Text Value, choose Fixed decimals,
set Decimals to 1 and connect Text to the Text node.

## Multiple output windows

1. Add one Output node per independent feed and connect its Image input.
2. Select the first Output and press **Open output** in the toolbar or its Inspector.
3. Select another Output and repeat.
4. If a window opens fullscreen, press **F11** to restore it. Drag it to the intended
   display, then press **F11** in that window to fill the display.

**Open output** uses the display and window mode in **Settings → Video** for new windows.
Opening the same Output again activates its existing window. With no Output selected,
the toolbar opens the Program output. **Use as Program output** selects the editor's
Program view; independent windows keep their own feeds. Shared upstream processing runs
once. See the [Dual Projector sample](SAMPLES.md#two-output-windows).

Missing Program output produces black. An incomplete required branch preserves the last
rendered image and shows an error. Project switching closes old output windows.

## Video and audio

Choose a file on a Video or Image node, or drop a file. Video exposes Video and Audio
outputs; Image supports PNG, JPEG, WebP, BMP, TIFF, and the first GIF frame, including alpha
and EXIF orientation. Route image output into effects or Output yourself.

Audio is optional: connect Audio to Audio Out or Cue / Headphones, directly or through
Audio gain / Audio mix. An unconnected audio output does not open an audio device.
A missing audio track reports an error without stopping video.

Speed, Position, Pause, Loop, Range start/end, and Seek are shared by video and audio.
Loop uses Off/On. Range values are normalized to the whole clip; Position is normalized
within that range. With Loop off, the final frame is held and audio stops. Speed 0 stops
playback. Source and destination ranges must be valid before an edit is applied.

**Start** moves to the range's beginning without changing play/pause state. **End** moves
to its end and pauses. External Position changes can subsequently override manual navigation.
Pause stops the media timeline and shader `iTime`; buttons, envelopes, and LFOs keep running.

macOS uses hardware VideoToolbox decode with native Metal texture transfer, conversion
and scaling. Supported H.264 8-bit 4:2:0, HEVC 8/10-bit 4:2:0, and ProRes 422 play directly. Formats such as H.264 10-bit 4:2:2 are prepared into a
ProRes HQ cache without changing the source. Initial decoding of an unsupported format
uses the CPU; cache encoding uses hardware VideoToolbox. Preparation status is shown and
the media timeline waits for readiness. There is no silent CPU playback fallback.

Cache files use the OS temporary directory under `vjay-video-cache-v1`, source identity,
size, and modification time. The limit is 6 GiB per clip with a 512 MiB free-space reserve.
Unused old caches can be removed before creating new ones. Native playback maps decoder
IOSurfaces directly to Metal textures; it does not use an RGBA pipe or CPU pixel upload.
A bounded frame cache accelerates nearby repeated Seek/Jog requests. A first seek into a
long GOP still needs reference-frame decoding and can take much longer than one frame.

Native seeks and wraps preserve the hardware decoder session; cache misses can reposition
the compressed sample reader. The comparative FFmpeg adapter may restart its process.
Audio scrubbing keeps ready PCM while preparing new positions, with an 8 MiB page cache
per source. Speed uses linear resampling and changes pitch. Sample-accurate sync,
pitch-preserving time stretch, and automatic audio matching are not implemented.

## Files and selectable sources

Files selects a file, folder, or UTF-8 M3U/M3U8 playlist and outputs File, Index, Count,
and File name. Choose **media** to list videos and still images together, **video**
or **image** to restrict the list, or **all** to include arbitrary files.
Connect File to Loadable Video for a mixed collection. Still images remain on screen
until the selection changes and produce no audio. Loadable Image accepts images only.
A File output may drive multiple consumers.

Place a selection list on Control Panel through Add → Files or a source's **Pin Files**.
Lists have a scrollable viewport and resizable control cards. Loadable Video/Image can
also select a collection directly when their external File input is unconnected.
An external File takes priority; an empty File clears the previous image.

Folders use filename order without recursion. Playlists retain their order and resolve
relative paths against the playlist. Index starts at 0 and can be driven by MIDI, Counter,
or other signals. Disconnect its signal before choosing manually.

Limits: 4,096 entries, a 4 MiB playlist, 16 cached lists, and 8 workers. Selection changes
load the chosen media through the normal path. Seamless preloaded frame-accurate switching
is not implemented. Original media, playlists, and artwork are read-only.

## Text and artwork

Text accepts a Text body and an optional Font family string. Unconnected inputs use its
settings. A connected empty string displays nothing. Use Text Value for constants, or
connect rekordbox Title / Artist / Album. Text also passes its body through a Text output.

Choose an installed font through the searchable font picker. Font size, Weight, Style,
Alignment, and RGBA have scalar input ports. Styles are Normal / Italic / Oblique;
weights cover 100–900; alignment is Left / Center / Right. Japanese and multiline text
are supported. Missing italic faces fall back to upright glyphs with synthesized slant.

Text images update only when text, format, or extent changes. Use Transform or Composite
for animated positioning and scaling. Connect rekordbox **Album cover** (File) to Loadable
Image, then compose its Image output; missing artwork clears the previous cover.

## Match a clip to the DJ's music

The DJ's floor audio is the reference. VJAY's audio is local monitoring for the VJ.

Use the clip's headphone audio to match the floor track by ear. The media node owns its
Seek, Jog, Pause, Nudge and Cue controls. Deck Rate supplies only Speed. Seek Control
separates the user's Seek request from the actual Playhead feedback shown by its slider.

See [Subpatches and media transport](PATCHING_AND_TRANSPORT.md) for setup, graph-triggered
transport actions, Control Panel seek bars, and named or unnamed patch composition.

### Monitor a deck in Control Panel

Use **Add → Video preview** and connect an image output to **Video Preview → Image**.
The card follows that output even with the upstream node’s preview switched off.
Set Zoom on the node to crop into the center. Use separate nodes for multiple cards.

Use **Add → Waveform** and connect the source’s Audio output to **Audio Waveform → Audio**.
New cards start in **Seek off**. To seek from the waveform, add the two return cables
in [Waveform seeking](PATCHING_AND_TRANSPORT.md#waveform-seeking) and enable **Absolute**
or **Relative**. The anime-club template has both return cables on each deck.

Connect the same audio to **Audio BPM Detect**. Send its **BPM** and **Beat offset seconds**
outputs to **Clip Beat → Detected BPM** and **Beat offset seconds**. Connect the source’s
**Elapsed seconds** to Clip Beat and choose **Auto**. The detector also publishes **Confidence**
(0–1) and **Phase** (0–1, wrapping each beat). A zero BPM indicates no estimate.
Auto falls back to the tapped tempo or the configured BPM until a result is available.

FFmpeg reads the first audio stream from local files and cached URL videos in the background.
Detection estimates one tempo between 70 and 200 BPM from up to two minutes of audio.
Variable tempos, weak beats and half-time rhythms can give incorrect estimates.
Use **Tap** or **Manual** to override them. These nodes follow the source with the highest
positive gain at a mixer. Connect them before Cue to keep them active while headphones are
muted. Use **TAP DJ** for the independent floor track.

### Trigger envelopes

Connect Button **Trigger** → Attack / Release **Gate** → Multiply **A** → Kaleidoscope
**Rotation**. Attack 0.001 seconds, Release 0.5 seconds, and Multiply B = 5 produce a
roughly 5-degree rotation returning to zero. Rotation units are degrees. Button Gate
instead holds the attack while pressed. Zero attack/release makes that direction immediate.

## Performance controls

Select a Slider and choose **Horizontal** or **Vertical** in Inspector to fix its
direction. **Auto** follows the shape of the control. Drag up to increase a vertical fader.
Shift-click a momentary Button to keep it pressed. Shift-click again to release it.

On a Slider, Knob, Number or Menu, choose **Set current value as reset**. Click ↺
next to the control label to recall the saved value. Show the label to use this button.

## Control Panel MIDI Learn

1. Unlock the Control Panel and select a Slider, Knob, Number, Button, Toggle, Menu or XY Pad.
2. In Inspector, click **MIDI → Learn** and move a hardware control. Learn X and Y
   separately. Learning starts MIDI reception and captures the device, channel and
   message. A note release cannot start a mapping.
3. Select a mode. Click the channel row to edit channel (0 for any), number and
   input limits. Use number 0 for pitch bend and channel pressure.
   **Edit value range** sets the destination range. **All devices** removes the
   source filter. Learn again to capture a specific device or click **Clear**.
4. For relative CC modes, click **Sensitivity** and enter a percentage. 50 halves
   the movement and 200 doubles it. A Jog Wheel applies this to its ms/step value.
5. To give one encoder two functions, learn it on both controls. On the second,
   click **Learn modifier** and press a MIDI Note or CC button. The second mapping
   takes priority while the button is held. Release it to restore the first mapping.
   The modifier must send a nonzero press and a zero release on a separate signal.
6. Save the project. Mappings work while locked and apply to the current patch's
   Control Panel. Wired parameters remain read-only. MIDI In nodes can receive
   the same messages independently.

| Mode | Behavior |
| --- | --- |
| Unipolar | Scale CC, velocity or pressure linearly into the destination range. |
| Bipolar | Map CC 64 or pitch bend 8192 to zero for ranges spanning zero, otherwise to the midpoint. Use a range of −1 to 1 for signed output. |
| Gate | Hold the high value until note release or a CC below the midpoint. |
| Toggle | Switch once per rising edge. |
| 2’s comp | Relative CC with 1 for up and 127 for down. |
| Offset 64 | Relative CC with 65 for up and 63 for down. |
| Sign bit | Relative CC with 1 for up and 65 for down. |

**Invert** reverses direction. **Pickup** waits for an absolute controller to reach
or cross the current value, including after a mouse edit. Pitch bend uses 14 bits.
Channel and polyphonic pressure use 7 bits.

## Keyboard, MIDI, OSC, and Link

- **Keyboard:** set a key name such as `space` or `a`; connect Gate / Trigger. Focused text
  fields keep text input priority.
- **MIDI in:** adding/loading a MIDI node starts reception. Choose All inputs or a device,
  press Learn CC / note, then move a control or play a note. Inspector shows receive counts,
  messages, CC, Note, Velocity, and Gate. Note -1 follows the last note. Channel and mappings
  can also be entered directly. macOS/Linux expose the virtual destination `VJAY MIDI In`.
  Refresh inputs detects new devices; the upper Inputs bar can start/stop MIDI globally.
- **OSC in** accepts UDP messages and bundles. Click **Start OSC & learn** to
  capture the next numeric argument. The default endpoint is `0.0.0.0:9000`.
  Click the UDP row to change the shared endpoint. Filter incoming addresses and
  click a live row to select it, or edit the address and **Arg** manually.
  For an XY message, use two OSC in nodes with the same address and arguments 0 and 1.
  Value holds the latest number. Trigger pulses on frames receiving that argument.
  Numeric and Boolean arguments at indices 0–31 retain their original positions.
  The browser holds up to 4096 channels per endpoint. Restart reception to clear it.
  OSC sending is not implemented.
- **Tap tempo** accepts the node action, toolbar Tap and rising edges at Tap.
  Each tap emits Beat = 1 and Phase = 0 on the evaluation frame. Frequency in Hz equals
  BPM × Division / 60. Set BPM source to Manual to keep a fixed BPM. Reset phase
  re-anchors the cycle without adding an interval to the tempo estimate.
- **Phase** follows a connected phase or runs at its own frequency. Reset marks the current
  position as zero. Multiplier subdivides the cycle, Offset shifts it and Duty sets pulse width.
  Wire Tap tempo Phase directly to Strobe Phase or through Phase for subdivisions.
  LFO, Pattern and Noise also accept Phase. A negative phase selects the internal clock
  on Strobe, Pattern and Noise.
- **Clip Beat** measures taps against elapsed media seconds. See the
  [two-deck workflow](SAMPLES.md#match-a-deck-to-the-floor) for BPM Sync and Align.
- **Ableton Link:** Enabled joins a session. Outputs include BPM, Beat, Phase, Pulse, Peers,
  and Playing. Quantum defaults to 4. Editing Tempo sends a tempo request; normal updates
  follow the session. Start/Stop sync is optional; Transport -1 follows, 0 stops, 1 requests
  playback. Link time continues while the local media timeline is paused.

## PRO DJ LINK

Connect the computer to the same wired network as the CDJs or DJM. Allow inbound
UDP 50001 on that network. Add **External → PRO DJ LINK** and leave **Enabled** on.
With **Metadata** off (the default), the receiver only listens for
[beat broadcasts](https://djl-analysis.deepsymmetry.org/djl-analysis/beats.html).

- **Source** selects Player 1–6 or Mixer. Auto prefers the mixer, otherwise it stays
  on one active player until its beats time out. Auto cannot identify the tempo master
  or the on-air player from beat packets alone. For a specific track's downbeat,
  select its player and use a track with an accurate beat grid.
- **BPM** includes pitch adjustment. **Frequency Hz** gives beats per second.
  **Phase** ramps from 0 to 1 over a beat. **Bar phase** does the same over four beats.
  Both interpolate between packets using the local monotonic clock.
- **Pulse** fires for one frame on a fresh beat. **Downbeat** fires on beat 1.
  **Beat in bar** reports 1–4. Try Pulse → Attack / Release → Multiply → effect amount.
- **Receiving** goes high while beats arrive. **Device** reports 1–6 or 33 for
  the mixer. **Pitch %** is relative to normal speed. Connect **Status** to a Label
  for the source name, waiting state or socket error. If another app owns UDP 50001,
  release the port. VJAY retries automatically.
- The mixer can continue ticking without a playing deck. Receiving indicates a live
  clock. When packets stop, timing outputs clear after about 2.5 beats (0.75–5 s).
  This input provides no absolute playback position.

### Track titles

1. Enable **Metadata** on the PRO DJ LINK node. This joins the DJ network as a
   virtual player. Leave it off for passive operation. Existing projects default
   to off, and saving the switch on enables participation when the patch reopens.
2. Select **Player 1–6** for the track loaded on a specific player, even when paused.
   **Mixer** follows the tempo master. **Auto** follows the beat source when it is
   a player, otherwise the tempo master. This may differ from the audible channel.
3. Connect **Title** to the **Text** input of a Text node. Use another Text node
   for **Artist**. **Track player** identifies the metadata source, **Title ready**
   is 1 when a title is available, and **Metadata status** reports lookup progress.
   Pending titles clear on track changes.

The shared [prodjlink-rs client](https://docs.rs/prodjlink-rs/0.2.0/prodjlink_rs/)
announces itself as REACT, selects a device number and sends status messages.
Check for a free player number before enabling it. The client uses the default
IPv4 route and assumes a /24 subnet. On a multi-interface computer this can
select Wi-Fi instead of DJ Ethernet. Allow UDP 50000–50002, TCP 12523 and
the database port advertised by the player on the DJ LAN. Some players or
media cannot serve [track metadata](https://djl-analysis.deepsymmetry.org/djl-analysis/track_metadata.html)
to a virtual player. Beat reception can still work in that case.

## rekordbox History

The adapter follows the [integration reference](https://nowplayingapp.com/help/reference/integrations/rekordbox/)
and reads DB location/key from `options.json`. `database` and `options_file` default to
`auto`; poll_seconds defaults to 2. Configure paths in Inspector if discovery is insufficient.

Outputs: BPM / Duration / Changed / Ready; Title / Artist / Album / Genre / Label / Key /
File path / Track ID / History time / Status; Album cover (File) / Cover ready.
Changed pulses for a new history row; initial loading displays the latest existing entry.
Artwork resolves content/album ImagePath against the original database location.

This identifies the latest recorded history item, not a guaranteed currently audible track.
It does not read the mixer fader or live playback position, nor change rekordbox history
settings. SQLCipher 3/4 and rekordbox 6-style history are supported; master.pdb and OneLibrary
are not. Keys are not persisted in projects or logs. The original DB/WAL are read only as
files; only a private snapshot is opened by read-only SQLCipher with `query_only`.

## URL video and sharing

**Internal Browser / URL video** resolves a Video URL in a background worker, then plays
its local cache through the normal media pipeline. Connect Image and optionally Audio.
Reload URL retries a failed import. It does not capture arbitrary web pages.

Limits: 2 GiB per video, 8 GiB cache, 8 queued requests, 15 minutes per request, and a
512 MiB free-space reserve. Maximum height accepts 360–2160; available site formats may be
lower. H.264/MP4 is selected for native GPU playback. The first import downloads the clip;
subsequent imports reuse its cache. Live streams, login-required videos, and DRM
are unsupported. See [dependency setup](BUILD.md#url-video-imports).

Add NDI, Syphon, or Spout IN/OUT from Video I/O. Connect an OUT's Image and set Send to On.
Empty sender names become `VJAY #ID`. Select an IN source from its searchable list; reopen
the chooser to refresh. Each OUT can use a separate image. An unavailable sender reports
its error without stopping unrelated screen outputs.

NDI uses an external Runtime and bounded asynchronous readback for OUT only. Syphon uses
Metal on macOS. Spout targets Windows; its native build is unverified and Windows desktop
presentation is not implemented. Setup and environment paths are in [BUILD](BUILD.md).

## Node reference

| Category | Nodes |
| --- | --- |
| Sources | Video, Loadable Video, Image, Loadable Image, Text, URL video, Pattern, Solid color, Noise, Checkerboard, Ramp |
| Geometry | Transform, Kaleidoscope, Blur, Pixelate, Edge, RGB split, Crop, Mirror, Displace |
| Color | Color adjustment, Colorize, Invert, Posterize, Levels/Gamma |
| Effects | ASCII Art, Data Mosh, Luma key, Chroma key, Strobe, GLSL fragment, Threshold, Vignette |
| Compositing | Mix, Blend, Composite/Over, Image selector, Grid, Duplicate grid, Mask, Wipe, Output |
| 3D | 3D Transform, 3D Shape, 3D Tunnel |
| Controls | Video Preview, Audio Waveform, Seek Control, Files, Text Value, Text Stream, Slider, Knob, Toggle, Button, XY pad, Number |
| Signals | Null, Constant, LFO, Tap tempo, Smooth, Counter, Value selector, Sample and hold, Attack/Release, Signal noise |
| Timing | Clip Beat, Deck Rate (By ear / BPM ratio), Deck Sync (legacy) |
| Math | Add, Subtract, Multiply, Divide, Modulo, Power, Min/Max, Absolute, Sine, Cosine, Floor, Round, Fraction, Compare, AND/OR/NOT, Quantize, Map range, Clamp, Easing |
| Organization | Comment, Label, Subpatch, In, Out |
| Input | Keyboard, MIDI in, OSC in |
| Audio | Audio BPM Detect, Audio gain, Audio mix, Audio Out, Cue/Headphones |
| Video I/O | NDI IN/OUT, Syphon IN/OUT, Spout IN/OUT |
| External | Ableton Link, PRO DJ LINK, rekordbox History |

Composite places Foreground over Background with X/Y, independent scale, rotation, and
opacity. Chroma key creates transparency with RGB key, Tolerance, Softness, and Spill;
Mask uses another image's luminance or alpha. Blend preserves alpha for later compositing.

Image selector switches up to eight images at Index 0–7; Value selector handles numbers.
Grid arranges up to eight inputs left-to-right, top-to-bottom. Duplicate grid repeats one
image up to 16×16 without CPU image copies. Comment/Label are editable annotations.

Neutral settings include Kaleidoscope Segments = 1, Blur Radius = 0, Edge Amount = 0,
Invert Amount = 0, Luma key Threshold = 0, Chroma key Tolerance = 0, Posterize Levels = 256,
and Pixelate Size = 1. Transform defaults are identity. Wipe endpoints select one input.
3D Shape provides Sphere / Cube / Torus / Cylinder with optional image textures;
3D Transform projects a plane, and 3D Tunnel maps an image onto a cylinder. Mesh import
and a general 3D scene graph are not implemented.

Easing maps 0–1 through named curves. Back and Elastic can overshoot; add Clamp if needed.
Sample and hold captures at a trigger edge. Near-zero division/modulo outputs zero;
non-finite results are not forwarded.

### Slider with triggered updates

Slider accepts **Set value** and **Set trigger** inputs. A rising Set trigger samples
Set value, clamps it between Minimum and Maximum, and holds the result. Pin the Slider's
Value parameter to the Control Panel: its position and readout show the held output,
and manual dragging remains available. Manual edits take over immediately; when a manual
edit and an external trigger arrive in the same frame, the manual edit wins. Writing the
same manual value again also takes over. A held trigger samples once, rather than following
the incoming value continuously. Missing Set value input leaves the held value unchanged.

Keep the ordinary **Value parameter input** unconnected for manual control. That input
still supports continuous signal modulation and makes the widget read-only. Existing
projects migrate their old Value/Minimum/Maximum input connections automatically.
The saved Value parameter supplies the initial value on project load; trigger-held state
survives graph edits but is not serialized as automation.

Open [the random Slider example](examples/random-slider.vjay.json) to try both controls.
Its Button feeds Counter → Modulo (B = 65536) → Signal noise Seed. Signal noise has
Frequency = 0 and outputs to Slider Set value; Button Trigger also feeds Slider Set trigger.
The Control Panel contains Randomize rotation and an editable Rotation slider.

The browser, Tab palette and connection insertion share ranked search over node names,
type identifiers and categories. Search ignores case, repeated spaces and punctuation,
accepts reordered words and tolerates minor spelling errors. Starting a browser search
clears the previous category filter. New nodes are centered using the current pan and
zoom; insertion into a wire keeps the selected connection position.

### Null

Add **Signals → Null** (search `Null` in the node palette) to keep a stable connection
point for a numeric signal. Connect a source to Value, then connect Null's Value output
to any number of consumers. Reconnect its input when changing the source; downstream
wires stay attached. Rename it in Inspector to identify the signal, and use the output's
Meter button to show its value in the Control Panel.

Null passes scalar values and trigger pulses unchanged, without scaling, clamping or
a frame of delay. An unconnected input outputs 0. Chains of Null nodes resolve directly
to the producer's value cell during compilation, adding no per-frame copy or calculation.
For other cable types, use **Null Image**, **Null Audio**, **Null Text** or **Null File**.
Each forwards one matching input to all connected consumers. Null Image supports
preview. An unconnected typed link acts like a disconnected cable.

### ASCII Art

Connect an image source to **ASCII Art**, then connect its Image output to Output
or a compositor. Cell size and Cell aspect control character spacing. Contrast,
Brightness and Invert glyphs choose the luminance ramp. Color selects source colors,
white, green or amber. Background opacity = 0 makes spaces transparent for overlays;
Mix = 0 preserves the original image. All eight parameters accept signal connections.
The effect uses a fixed 5×7 bitmap glyph table in one GPU pass; it does not rasterize
fonts or read video pixels back to the CPU.

### Data Mosh

Connect Image to **Data Mosh**, then connect its output to Output or a compositor.
The GPU estimates motion per block and displaces feedback from the previous output.
This is a visual effect; it does not corrupt the source video's compressed bitstream.

Mix = 0 preserves the input. Feedback controls persistence, Block size controls the
motion blocks, Motion controls displacement, and Threshold suppresses small changes.
Freeze retains feedback without decay. Reset copies the current input into the history;
connect a Button's Trigger to Reset to reseed it during playback. All seven controls
accept scalar connections and can be pinned to the Control Panel. History starts from
the current input and is recreated when the render plan or output dimensions change.
Each instance keeps two full-resolution GPU history textures within the texture budget.

### Text Stream

Paste newline-separated text into **Text Stream → Lines** in Inspector. Connect Text
to a Text node's Text input. Index = 0 selects the first line; fractional indices are
rounded down. Blank lines, a trailing blank line, whitespace and Unicode are preserved.
LF and Windows CRLF line endings are supported. The text is saved inside the project;
the content limit is 256 KiB.

Connect a Slider, Counter, MIDI, OSC or other scalar output to Index to select lines.
For example, connect Button Trigger → Counter → Text Stream Index for stepped lyrics.
Out of range selects Empty, Clamp or Wrap. Empty outputs an empty string after the last
line; Clamp holds the last line; Wrap repeats the text. Index and Out of range can be
controlled externally. Unchanged lines reuse the Text node's prepared image.

### GLSL fragment nodes

Edit shader code and named float uniforms in Inspector. Up to 64 uniforms expose scalar
input ports; each has a name, range, and default. Names must be unique valid identifiers
and cannot shadow reserved built-ins. Renaming updates matching shader identifiers.
Removing an in-use uniform first requires removing its code references; surviving names
retain their wires, values, and control bindings.

```glsl
void mainImage(out vec4 color, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    color = texture(iChannel0, uv);
    color.rgb *= 0.5 + 0.5 * sin(iTime);
}
```

Built-ins are `iTime`, `iResolution`, `iChannel0`, `iChannel1`, and legacy `iParameters`.
Image A/B are optional and default to black. A declared parameter such as
`opacity, 0, 1, 1` is available as `opacity` without a separate declaration.
Changing uniform names/count or code prepares a new pipeline; changing values reuses it.
