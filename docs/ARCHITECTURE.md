# Architecture

VJAY uses layered architecture with ports and adapters. The domain describes the patch;
application services compile and execute it through interfaces; infrastructure supplies
GPUI, wgpu, storage, media, and native integrations. `src/main.rs` is the composition root.

## Dependency direction

```mermaid
flowchart LR
    Main["main.rs: composition root"] --> Infrastructure
    Main --> Application
    Main --> Domain
    Infrastructure --> Application
    Application --> Domain
```

Each layer is a separate Cargo crate. Domain never imports application or infrastructure.
Application never imports infrastructure, GPUI, wgpu, or native window APIs.
Infrastructure may use both inner crates. Cargo manifests enforce these boundaries.

```text
src/
  main.rs
  domain/
    Cargo.toml
    vjay_domain.rs
    node.rs                   # public node contract
    node/                     # schemas, ports, capabilities, registration
    graph.rs
    graph/                    # connections, composition, validation
    nodes.rs
    nodes/                    # concrete built-in definitions and kernels
    transport.rs
    transport/                # tempo and media values
  application/
    Cargo.toml
    vjay_application.rs
    ports.rs
    ports/                    # portable media and control interfaces
    engine.rs
    engine/                   # compilers, signals, audio, media timeline
    session.rs
    session/                  # editing and use cases
    project.rs
    project/                  # documents, clipboard, display values
  infrastructure/
    Cargo.toml
    vjay_infrastructure.rs
    desktop.rs
    desktop/                  # GPUI and native window PAL
    rendering.rs
    rendering/                # wgpu renderer and video sharing PAL
    media.rs
    media/                    # movie, audio, image and file adapters
    integrations.rs
    integrations/             # MIDI, OSC, Link, rekordbox
    persistence.rs
    persistence/              # project and preference storage
```

Layer roots re-export existing public module names for API compatibility. These aliases do
not arrange source files; normal module declarations own the directory structure.

Modules follow normal Rust file conventions: `graph.rs` and `graph/ports.rs`.
Do not introduce `mod.rs`, ordinary `#[path]` indirection, or another crate-named
folder inside a layer. Keep files near 200–300 lines where practical, below 1,000 lines.

## Design principles

- **Dependency inversion:** application defines the capabilities it needs as ports.
  Infrastructure implements those ports; application does not select concrete adapters.
- **Explicit composition:** assemble concrete dependencies in `main.rs`. Keep platform
  branches and implementation feature selection outside application and domain.
- **Open node definitions:** adding a node must not require changing a central node-kind
  enum, the graph representation, or a renderer switch over concrete node types.
- **User-controlled patches:** adding a node does not create wires. Controls, reconnects,
  insertion, and explicit setup actions preserve the user's ownership of the patch.
- **Separate editing from playback:** resolve topology, schemas, resources, and bindings
  during preparation. Use compact compiled schedules during playback.
- **Bound resource use:** give workers, caches, texture pools, and transfer queues explicit
  limits. Prefer the latest usable frame over an unbounded backlog.
- **Measure performance:** distinguish CPU compilation time, GPU execution, decoder
  delivery, and UI behavior. Do not infer realtime FPS from headless timings.

## Domain: nodes and graph invariants

Every processing node implements [`Node`](../src/domain/node.rs). A definition supplies
its descriptor, instance schema, capabilities, validation, and supported kernels.
`NodeRecord` stores an instance's stable ID, open string type identifier, parameters,
settings, and optional asset reference.

`NodeFactory` abstracts definition lookup. `NodeRegistry` stores registered definitions
in a vector and validates duplicate IDs and metadata. Built-in IDs belong to the concrete
definitions; they are not a closed `NodeKind` in the domain contract. The saved JSON
field `kind` holds an open string identifier, not a Rust enum. Unknown serialized IDs
fail explicitly rather than being silently replaced.

A node can declare multiple typed inputs and outputs. Texture, Scalar, Audio, Text, and
File describe connection protocols, not the set of node implementations. Parameters also
expose scalar input ports. `schema(settings)` supports instance-specific layouts, including
named GLSL uniforms. Capabilities describe UI and runtime behavior without concrete-type
checks in consumers.

Kernels are provided through the abstraction: `image()`, `scalar()`, `text()`, and `file()`.
Image kernels describe shaders and uniform bindings. Scalar, text, and file schedules use
evaluation function pointers. Complex execution adapters are not embedded in node records.

### Output-owned registrations

Each `OutputPort` owns a `Vec<InputPortRef>` of destinations. This is the authoritative
editable connection representation. Input-side bindings are derived compiled data.

```rust
let output = graph.output(source_node, 0)?;
let input = graph.input(target_node, 0)?;
graph.register(output, input)?;
```

Wiring checks types, input occupancy, and cycles before committing. Failed reconnects
restore the original registration. `connections()` provides a read-only iterator for
serialization and UI; it is not another independently mutable edge collection.

Graph records are dense. A stable-ID index supports editing and UI lookup; it is not a
per-frame routing table. Graph deletion updates indices and registrations. Application
removes affected control references and rebuilds bindings before evaluation. IDs are not recycled.

## Application: use cases and execution plans

`Session` coordinates editing, transport, signals, media timing, project files, and output
selection. It depends on ports, not concrete UI or GPU objects.

| Port or factory | Responsibility |
| --- | --- |
| `RuntimeFactory` | Create a compatible renderer, clock, control input, and related services |
| `RenderBackend` | Prepare a plan, render, expose output metadata, and perform explicit capture |
| `VideoDecoderFactory` / `VideoDecoder` | Open and deliver media frames |
| `ImageLoader` / `PreparedImageFactory` | Load still images or prepare generated text images |
| `AssetSourceFactory` | Resolve URL imports and selectable file collections |
| `AudioFactory` / `AudioBackend` | Build and drive optional audio routes |
| `ControlIo` / `ServiceFactory` | Receive controls and create external service instances |
| `ProjectStore` | Load and save project documents at selected locations |
| `Clock` | Supply monotonic time independently of UI redraws |
| `Platform` | Run desktop or headless application lifecycles |

These factories create compatible groups of components. For example, a runtime keeps the
renderer and presentations on the same GPU context. `main.rs` injects implementations and
registries, including optional service and video-sharing providers.

### Compilation instead of runtime graph traversal

On a relevant edit, the compiler:

1. Resolves output registrations into dense input bindings.
2. Finds the union of connected output roots and enabled node previews.
3. Validates required inputs and obtains kernels in topological order.
4. Computes the final use of intermediate images and assigns reusable texture slots.
5. Resolves parameters, scalar values, text, file signals, and audio routes to slots.
6. Reserves dedicated slots for kernels that declare an external identity transfer.
   The renderer forwards a compatible source texture instead of copying it through a
   fragment pass. This is an open kernel contract, independent of concrete node IDs.
   Persistent source slots never enter the transient pool: decoders update them before
   graph execution, so reusing one for an earlier pass would overwrite the new frame.

Topological sorting is O(V + E). Input binding construction is O(V + K + E), where K is
the total number of input slots. Definition lookup is linear in registered types and
belongs to editing/preparation. Playback does not look up node definitions by string ID.

Scalar values and state use dense arrays with reusable scratch storage. Text values share
`Arc<str>`; file values use `Option<Arc<Path>>`. Type-specific schedules use resolved slots.
The graph's stable-ID map is not a substitute for these schedules.

Ordinary parameter edits update preallocated cells in the dense scalar bank. Compiled
scalar, media, audio and uniform references read those cells without rebuilding schedules.
The edited definition is lowered once to detect shader, selector or resource changes.
Edits affecting prepared images, structural lowering or unmapped shader parameters retain
the compilation path; structural changes still rebuild bindings and prepare resources
when required. Moving nodes, resizing panels, and
zooming the patch do not recompile the rendering graph. Schema migrations preserve old
port numbers, parameters, and control references when loading existing projects.

### Editing and failure behavior

Restore validates IDs, assets, finite values, bounds, wires, cycles, controls, and layout
before replacing the active project. Open failures preserve the current patch and location.
The GPUI file workflow creates application-owned requests, executes `ProjectFiles` on its
background executor, and commits validated results on the main thread. A project epoch and
edit revision prevent late completions from adopting another project's path or clearing newer
edits. Save-before-close proceeds only when the saved revision is still current. Opening a
file preserves edits made while its data was being read. Only one file operation runs per editor.
The synchronous use cases remain available for explicit headless callers and tests.
Save As changes the active path only after a successful save. JSON writes use a temporary
file, synchronization, and rename in the destination directory; the document limit is 64 MiB.

Missing Program output produces black. Invalid required inputs report a compile error;
disconnected, incomplete branches do not block valid outputs. Failed optional previews
are isolated. An invalid edit is not recompiled repeatedly on every frame.

Copy and paste use an application-owned `PatchFragment`. IDs are remapped and internal
wires are retained before atomically applying the candidate patch. Clipboard and JSON
encoding remain infrastructure responsibilities.

## Infrastructure and the platform abstraction layer

Infrastructure implements application ports with GPUI, wgpu, FFmpeg, CPAL, MIDI, OSC,
JSON storage, and native SDKs. Only this layer and the composition root know platform APIs.

The desktop adapter uses the upstream GPUI snapshot distributed as `gpui-pre`, with
`gpui-pre-platform` selecting the host windowing and text systems. Both dependencies
are pinned to the same exact version, `0.3.13`, with transitive versions recorded in
`Cargo.lock`. Backend features belong to infrastructure dependencies, and desktop
startup calls `gpui_platform::application()`. Domain and application have no GPUI
dependencies or platform-selection branches. Snapshot upgrades are explicit changes
that require UI interaction and native presentation verification.

`GpuPresentation` is the presentation PAL inside the rendering adapter. On macOS, native
adapters own the GPUI child `NSView`, `CAMetalLayer`, and wgpu surface. Native handles and
unsafe lifetime management stay inside these adapters. View work runs on the main thread,
and surfaces are released before their native layers.

On Windows, `WindowsGpuPreview` owns a Win32 child HWND and a DX12 wgpu swapchain.
Every raw surface target supplies the Win32 window handle and the resource-free
Windows display handle; shared instances need not own a display handle themselves.
Program, per-node, and independent output viewports share the VJ device and queue;
GPUI retains its own UI renderer. The composition root injects the Windows factories
through the same presentation interfaces as macOS. Logical coordinates are converted
using the window's DPI scale, and cached native regions clip overlapping node previews.
The child returns `HTTRANSPARENT` for hit testing so graph interaction remains with
GPUI. Its `WM_DESTROY` callback releases pending frames and the surface before the HWND
is destroyed, even if GPUI closes the parent before dropping the presentation owner.
Adapter selection stays inside the presentation PAL so a borrowed surface cannot
escape this lifetime boundary. Rendering does not read pixels back to the CPU.

`PresentationGroup` registers output windows by source node ID and keeps weak references
to presentations. All windows share the GPU device and the compiled plan. Shared branches
render once; each output retains its own final texture through the end of the frame.
Closing a window removes its presentation without changing the patch.

A Video Preview input registers a Control Panel consumer of its producer’s render step.
The compiler groups preview indices by output so multiple cards and a patch preview
can share the same texture. Each host tracks its own visibility and child surface factory.
Moving one panel to another window preserves the other panel’s native surfaces.
The editor clips each card against the viewport and overlapping controls.

Node previews use the same GPU context. They are encoded after the corresponding node
and clipped to visible patch regions. Scrolling, overlap masks, and panel bounds belong
to UI layout, not domain graph coordinates.

The application settings define separate optional limits for Program and node previews,
defaulting to 60 Hz and 30 Hz. `None` means Follow render rate with no additional cap.
The renderer port passes this portable policy to `PresentationGroup`; a shared pacer
checks each viewport's monotonic deadline before calling its native surface adapter.
Changing a limit resets its deadline, and newly created previews inherit the current
policy. This applies to both macOS and Windows. Independent output windows retain the
configured output cadence and do not use the preview limiters;
skipped preview updates retain the previous image. This reduces blocking drawable
acquisition without adding CPU pixel transfers or slowing control evaluation. Lost or
outdated surfaces request reconfiguration. A render failure aborts all acquired
presentations so an abandoned image cannot poison subsequent frames. Real runtime errors
remain readable in the status bar for five seconds after recovery and can be copied.

Native desktop presentations are validated on macOS and on Windows with a GTX 1080.
The Windows tests cover clipping, input routing, shared GPU presentation, DPI changes,
recovery from an abandoned frame, and parent-window teardown. Linux native presentation
is not implemented. Windows movie playback uses the Media Foundation / DXVA adapter below.

### Panel windows

The studio and floating panels render one GPUI editor entity. The window root
selects the panel, so resizing a floating window leaves the studio layout intact.
The playback task belongs to the editor and runs once regardless of window count.
Detaching Project replaces the native child surface factory through the platform
adapter. The presentation group binds the new surfaces to the existing node texture
views and restores the original factory on close. Program uses the independent
output path. Control colors and label visibility belong to project bindings.
Window placement, panel expansion and the editing lock are transient UI state.
The editor tracks expansion by panel because each panel has a single host.
Only an expanded panel in the studio replaces its layout. A detached panel
hides its own header independently. Each Output window owns its keyboard focus and
shares the studio's F11 handler. Detaching Program opens a movable window on the
studio display so the operator can position it before entering native fullscreen.
Opening an Output through the toolbar or Inspector uses the saved display and
window mode. Both paths reuse the same window per feed.

## GPU execution and cache-aware data flow

Preparation creates pipelines, bind groups, textures, and aligned uniform staging. The
steady rendering path consumes the compiled pass array, updates uniforms in batches, and
reuses resources. It does not traverse the editable graph, call each domain `Node` trait,
or create pipelines and bind groups for unchanged playback.

wgpu handles image transforms, compositing, effects, GLSL/WGSL programs, preview scaling,
and output presentation. GLSL is validated and lowered through Naga during preparation.
The ASCII Art node is a regular `Node` implementation selecting a registered GPU shader.
Its original 5×7 glyph masks are shader constants; each output cell uses a cached image
sample and a luminance-selected glyph. Color, alpha and Mix operate in the same pass.
No CPU font rasterization, pixel readback or per-frame atlas creation is required.
Texture formats are currently RGBA8Unorm; HDR and a linear-light color workflow are not
implemented.

File decoding, image resizing and generated-image rasterization run on a bounded image
pool: two workers, sixteen queued requests and two queued results. Each source has one
in-flight job and a coalesced pending revision. Generated images publish completed revisions
in order even when edits arrive faster than rasterization; file results for a superseded
selection are discarded. The last completed GPU image remains visible until replacement.
Exact headless delivery drains pending work, including schedules larger than queue capacity.
A four-entry, 64 MiB weighted LRU shares immutable CPU raster buffers across jobs. Textures
persist across content changes; uploads occur only when an image completes. These are CPU
generated/file images, not readback from GPU video frames. Cancellation tokens and a background
reaper keep deleted sources from publishing results or joining workers on the UI thread.

Content changes remain explicit preparation work: a new file or input format may require
new decode resources. Text is shaped and rasterized when its text, formatting, or extent
changes; the result updates an existing GPU texture. Animating image transforms avoids
rerasterizing text merely to move or scale it.

| Resource | Current bound |
| --- | --- |
| Graph | 256 nodes |
| Render extent | 1–4096 pixels per dimension |
| Compiled image texture budget | 512 MiB |
| GPU pass interface | 8 image inputs and 64 float uniforms |
| Concurrent media sources | 8 video sources; 8 audio sources |
| macOS movie cache | 4 requested frames, max(64 MiB, one decoded frame); 4 lookahead frames/64 MiB; 2 conversions in flight |
| Windows movie transfer | 3 shared BGRA surfaces and 1 persistent input per source, plus the system decoder's surface pool |
| Shared video inputs | 8 |
| NDI OUT transfer buffers | 512 MiB total |
| Audio PCM cache | 8 MiB per source |
| File collection | 4,096 entries; 4 MiB playlist; 16 cached lists; 8 workers |
| Image preparation | 2 workers; 16 queued jobs; 2 queued results; raster LRU ≤4 entries/64 MiB |
| Optional frame trace | 512 samples, drop on saturation; file I/O on one worker |

These are implementation bounds, not performance guarantees. GPU timestamps, pass fusion,
HDR, dynamic plugin loading, and automatic device-loss recovery are future work.

## Media, clocks, and external services

The signal clock is separate from the media timeline. Pausing media and shader `iTime`
does not pause buttons, envelopes, or LFOs. `render_at` uses a supplied time for deterministic
headless rendering. `PlaybackWindow` applies Speed, Position, Loop, Range, and Seek to both
video and optional monitor audio.

Video workers use bounded requests, results, and recycled buffers. GUI playback requests
the latest frame without waiting; exact delivery is an explicit headless/test policy.
Decoders are reused when node, asset, and extent remain compatible.
The macOS PAL clamps rounded frame keys to the actual final video sample, independently
of the longer audio/container duration. The transport retains that full duration while
the final video picture stays cached. Looping stays in portable transport; sample bounds
and time conversion belong to the decoder.

The desktop loop schedules fixed deadlines, excluding completed render work from the next
wait. Overruns skip missed slots instead of creating catch-up bursts. Media and signal
clocks consume actual elapsed time after a UI stall; a 250 ms delta clamp no longer causes
permanent drift. The graph and independent outputs target the configured rate, while
routine editor notifications are capped at 30 Hz and previews use the separate
limits described above. Input handlers still request immediate UI updates.
Editor and node-preview swapchains use non-vsync presentation so each small preview cannot
independently gate the frame loop on a display refresh. Independent output windows retain
the user's output-vsync setting. On Windows, non-vsync viewports skip presentation when
the DXGI frame-latency signal is not ready. Rendering still runs on the GPUI thread.

macOS injects `MetalMovieFactory` in `main.rs`. A persistent hardware VideoToolbox session
decodes compressed AVFoundation samples into IOSurface-backed NV12 frames. CoreVideo maps
the planes to Metal textures; a shared compute pipeline converts, scales, orients and
letterboxes them into a persistent wgpu input texture. Shared events order native work and
wgpu submissions without CPU pixel readback. These wgpu-specific `GpuVideoFactory`,
`GpuVideoRuntime` and `GpuVideoDecoder` interfaces are internal rendering PAL contracts in
infrastructure; application still depends only on `RenderBackend` and portable media ports.

`MovieTiming` caches MP4 edit-list mappings and source sample bounds during opening.
Requests and sync-sample reader resets are converted between track and media time.
VideoToolbox output is matched against output presentation timestamps, including edits,
rather than compressed-sample timestamps. HEVC sample-entry normalization preserves the
output timestamp. This prevents valid first/last pictures from being mistaken for missing
samples and adds no CPU pixel transfer.

Video requests use a two-phase schedule: issue all targets before waiting for any decoder.
Independent source I/O and hardware decoding therefore overlap. Exact requests can encode
a cached target before waiting for a worker acknowledgement. The native runtime batches
converted source images into one Metal command buffer and compute encoder per frame, created
lazily only when a conversion is needed; events
are signalled after the encoder ends. Even an error in another source commits prior conversions,
so wgpu cannot wait forever on an event from an abandoned batch.

One worker per source coalesces requests. A bounded requested-frame LRU retains at most four
frames per source, targeting 64 MiB (at least one decoded frame must fit). A separate
four-frame/64 MiB lookahead preserves future pictures that precede B-frames in decode order;
older GOP preroll is not cached. Backward or distant cache misses, and requests for consumed
pictures that have been evicted, reposition the compressed sample reader at a sync sample
while preserving the hardware session.
Reference-only preroll is batched and suppresses unused output surfaces. Cold long-GOP seeks
still require decoding references and can be slow. At most two native conversion commands
are in flight per source. GUI playback accepts the newest completed request when decoding
lags; exact delivery waits for the requested frame. Removing a source cancels work and
reaps the worker outside the UI thread; native frames stay retained through GPU completion.

Unsupported source formats can be prepared once into a hardware-encoded ProRes cache.
Initial decoding of such sources uses the CPU. Native playback requires hardware decoding;
there is no silent software playback fallback. The existing FFmpeg RGBA adapter remains
available for other platforms, tests and comparative benchmarks, and still crosses CPU
memory. Native Metal movie input outputs 8-bit SDR and does not
implement HDR tone mapping or a complete color-managed workflow.

Windows injects `Dx12MovieFactory` through the same rendering PAL. A COM/MTA worker per
source opens a persistent Media Foundation Source Reader with a DXGI device manager,
DXVA enabled, hardware transforms enabled, and optional system-memory surfaces disabled.
The D3D11 device uses the rendering D3D12 device's exact adapter LUID. NV12/P010 samples
must expose GPU textures bound as decoder targets; software-upload surfaces are rejected.
A persistent D3D11 video processor scales and converts those images into three shared
BGRA textures. Shared producer/consumer fences order D3D11 writes, D3D12 copies, and reuse;
the imported surfaces return to COMMON state after copying. A single D3D12 submission
copies all updated movies before the render graph runs. A persistent wgpu input per
source keeps bindings and the last completed frame stable while decoding catches up.

Requests use a single coalescing wakeup and the latest target. Ordinary forward playback
reuses the reader and its current timestamped sample; backward or distant requests seek
within that reader. Live delivery consumes the latest completed GPU frame without
waiting for decode or I/O. Exact delivery may wait on a condition variable. Only the
worker waits for native conversion completion before releasing retained MFT samples and
entering a potentially blocking read; this avoids exhausting the decoder's surface pool.
GPU-completion checks bound reuse and in-flight transfers to three slots. Deleting a
source cancels requests and reaps its worker in the background. Native descriptors are
cached for the decoder's texture pool, with bounded retention across pool replacement.

The Windows adapter does not perform CPU pixel readback/upload during playback. Its
output is 8-bit SDR and currently requires progressive, supported Media Foundation
codecs; HDR tone mapping and automatic compatibility transcoding are not implemented.
Native pixel and synchronization tests passed on Windows with a GTX 1080 using two
H.264 sources, including repeated seeks and a burst of superseded requests.

Audio monitoring and playback share the compiled source routes. Monitor endpoints
follow the largest positive upstream gain using the previous signal snapshot.
The application publishes playhead and analysis values before scalar evaluation.
Delayed outputs allow a waveform to feed seek requests back to its source. The
mouse mode and two sensitivity values belong to each saved control binding.

The audio adapter shares one background FFmpeg analysis per active path, up to
eight assets. It consumes 8 kHz mono PCM in 5 ms windows. Peak storage reduces
adjacent pairs at 65,536 entries. Onset autocorrelation estimates the tempo and
phase folding finds the grid offset. Workers publish immutable results and release
the decoder when the track leaves the active plan. Analysis requires no output device.

Audible playback requires a route to an audio sink. Cue/headphone output is for the
VJ to monitor material while matching the DJ's independent audio. The audio callback does
not allocate, lock, decode, or read files; workers supply bounded PCM pages. Device discovery
runs when the chooser opens, not on every frame.

Service factories own Link and rekordbox workers. Service events carry values, text, or
files through application ports. The rekordbox adapter reads the original DB and WAL only
through read-only file handles, then queries a private snapshot with read-only SQLCipher
and `query_only`. It never checkpoints, repairs, or opens the original DB with SQLite.
History is delayed metadata, not a reliable live playback-position signal.

PRO DJ LINK nodes share a passive beat receiver. Enabling metadata starts a
shared virtual player on a separate worker because looking up a title requires
active participation in the DJ network. The worker publishes immutable snapshots
indexed by player number. Each node selects its own source and reuses its last
snapshot if the worker is publishing. Dropping the last metadata subscription
stops the virtual player while passive beat subscribers can continue listening.

### Video-sharing boundary and the readback exception

Opaque `StreamRequest` providers are resolved by the injected `VideoIoRegistry`.
`VideoIoFactory`, `VideoReceiver`, and `VideoSender` encapsulate native SDK details.
Objects and textures persist across ordinary frames; receiver format changes trigger
resource preparation.

- Syphon shares Metal textures. GPU events order native work and wgpu work without CPU
  pixel readback or CPU waits for frame completion.
- Windows Spout uses D3D12 and D3D11On12 GPU texture sharing. Its Windows build and native
  interoperability have not been verified in the macOS development environment.
- Standard NDI sending requires CPU-accessible frames. The explicitly approved exception
  is **NDI OUT only**: two GPU staging frames, three recycled CPU frames, asynchronous
  mapping, and a latest-frame mailbox. Busy transfers drop frames rather than block
  rendering. SDK ownership lasts until the next send/flush; deletion cancels pending maps.
  NDI input decoding hardware use depends on the Runtime, codec, and environment.

Normal effects, node previews, output windows, and Syphon/Spout do not read GPU pixels
back to the CPU. Explicit capture and test exports are separate operations. A sender
failure is reported on that node without stopping independent screen outputs.

## Frame telemetry

`FrameTrace` is an application port. The composition root optionally injects `CsvFrameTrace`
when `VJAY_FRAME_TRACE` names an output file. The frame loop publishes fixed-size samples
without formatting, filesystem writes or waiting for queue space. The I/O worker writes
buffered CSV. Records include CPU frame intervals, control/prepare time, renderer time,
failures, actual encoded image-pass counts, forwarded source counts and pooled texture bytes.
These are submission timings, not GPU timestamps or display scanout/presentation FPS.
With tracing disabled, detailed clocks and trace records are not collected.

## Verification

Use the [build checks](BUILD.md#verification) and the extension, graph, signal, project,
UI, and native GPU tests. Measure changes against a specified workload and platform.
Historical results are preserved under [benchmarks](INDEX.md); they are observations from
individual runs, not claims of optimal or sustained live performance.

## Device settings and manual deck control

`application::preferences` owns validated settings values and the `SettingsStore` port.
The JSON adapter persists settings atomically outside project documents. `AudioBackend`
accepts output configuration; CPAL selects the device, rate, buffer, and channel pair.
A shared atomic gain updates master volume without rebuilding the audio stream. Hardware
changes invalidate prepared audio routes. Render extent and presentation sync are applied
through existing rendering ports. The GPUI PAL resolves display UUIDs into native windows.
`main.rs` injects the settings store and registers each platform's capture adapter.

The Media Device Input node declares an image stream request through the existing video
I/O abstraction. The macOS adapter uses AVFoundation and a latest-frame mailbox, retaining
CVPixelBuffer / CVMetalTexture ownership through Metal completion. MPS writes a persistent
wgpu texture and a shared event orders its use by the render queue. Native capture does not
read pixels on the CPU; only the native frame wrapper changes each frame. Unsupported
platforms report adapter unavailability. Device discovery runs when the picker opens,
rather than during steady rendering. Capture starts asynchronously and is opt-in.

The current media ownership and composition contracts are described below.

## Media commands, feedback, and value controls

The domain declares media command bindings and read-only playback snapshots. Application
`MediaTimeline` owns each source's playhead, range, local Pause state, Nudge and Cue marker.
The same state supplies GPU frame selection, audio rate/position, Inspector transport, and
Playhead feedback outputs. GUI actions and graph inputs become the same transport actions;
video transport never discovers or rewrites a connected controller's internals.

Deck Rate implements `Node` and lowers to a scalar rate kernel. Its capability metadata
describes parameter and output indices; application/UI code uses those bindings without
matching a concrete node ID. Seek Control's declared value-control contract independently
identifies its request parameter, feedback input, request output, optional request-trigger
output and display output. Parameter edits notify the control node, which emits a graph
pulse to distinguish repeating a request from observing an unchanged value.
A slider can therefore display observed playback while preserving the user's last command.
New control implementations can provide the same contract with different port layouts.

Control readouts are independent of interaction values. The application stores a numeric
format plus optional scalar readout/total output indices on each Control Panel binding.
GPUI uses that presentation contract for sliders, meters, knobs, numbers and numeric labels.
A Feedback Button sends a momentary trigger while its light follows a separate state
input. Playback feedback arrives through delayed media outputs so keyboard events,
MIDI and source changes all update the same indicator without a second local latch.
The editor stores grid visibility and snapping preferences with the workspace.
Drag geometry stays in canvas units, with the item snap radius measured in screen pixels.

Timecode formatting consumes seconds without rewriting graph values or control ranges.
Seek Control accepts generic readout values through ordinary ports; the explicit media
setup connects elapsed seconds and duration. No formatter looks up a concrete video node,
and readout bindings stay local to their bound node when copying or nesting patches.

`Node::feedback` lowers snapshot producers separately from ordinary scalar kernels.
Delayed output metadata permits feedback cycles; their snapshot kernels publish first.
The rest of the compiled scalar schedule remains ordered. Source commands are processed
by one source-local state machine and increment a Seek revision even when recalling an
unchanged position, so video and audio both receive the Seek. Legacy Deck Sync definitions
and connection migrations remain available, but new rate controllers contain no clip state.

## Hierarchical editing and flat execution

Domain nodes expose composition and boundary contracts through `Node`; they do not depend
on an application document type. A generic typed interface describes container ports.
Application documents own nested definitions, optional named-file locations, scope layouts,
controls and assets. In / Out are ordinary registered boundary implementations. The compiler
consumes their declared roles rather than a closed list of concrete node kinds.

Application resolves port aliases into a flat graph on edits. The usual signal, texture,
audio, file, text and service compilers operate on that graph. Container previews use
precompiled render-step registrations, so pooled textures are presented before reuse.
Playback does not recurse through subpatches or call the `Node` trait. Tests compare image
pixels and pass counts before/after nesting and verify no factory calls during steady frames.

Node identities are unique across the project hierarchy. Imports and copies rebase colliding
identities before validation, including layout, bindings, asset references and nested instances.
Boundary keys are independent of display order, names and rebased runtime IDs. Interface edits
therefore remap compatible external wires by identity. Instantaneous cycles are rejected in
the fully expanded graph, including cycles hidden behind container ports.

The active canvas is an editing scope. Parent documents are retained while editing children;
a prepared root snapshot supplies execution and project Save. Named patches use the existing
project-store port. Each project embeds its instance snapshots, avoiding filesystem reads or
surprise external updates during playback. Reload is explicit and a failed read preserves the
existing instance. The same named file may have multiple instances with independent state.

## Editable stateful parameters

`ParameterStateBinding` connects an editable parameter to a node's published runtime
value. Session emits an edit event even when the stored parameter is written with the
same value. GPUI reads the declared output for the widget, Inspector and numeric editor.
The application and frontend do not identify concrete node types to support this behavior.

Slider lowers to a preallocated scalar state machine. Set value and Set trigger are
ordinary scalar ports: a trigger edge samples and holds the incoming value, while a
manual parameter edit takes priority. The random generator remains a separate node.
State survives graph recompilation; saved parameters provide initial state after loading.
The node's port-version migration preserves earlier parameter input connections.

Node search is shared by the browser, palette and insertion chooser. It uses declared
names, identifiers and categories, with word normalization and ranked matches. It does
not add concrete node cases to the execution layers. GPUI owns viewport transforms and
places new nodes by their rendered dimensions in the current canvas center; the
application continues to receive logical graph coordinates. Wire insertion retains its
explicit connection anchor.

## Scalar routing without execution steps

`Node::scalar_routes` declares input-to-output aliases independently of node identity.
Routing-only nodes declare every scalar output and do not supply scalar or feedback
kernels. The application validates route types, output uniqueness and immediate-output
semantics, then resolves chains in dependency order before binding consumers. Each
connected output shares its producer's dense value cell; disconnected routes share one
zero cell. No route kernel, value copy, node dispatch or graph traversal runs per frame.

Null implements this contract as one scalar input and output. Its identity remains in
the editable project, so names, meters and downstream connections survive upstream
replacement. Subpatch expansion and project persistence use the existing generic
contracts. The compiler contains no check for the concrete Null type; extensions may
declare multiple scalar routes through the same interface.

Image, audio, text and file links declare `Node::transparent_link`. Graph expansion
resolves their aliases together with subpatch boundaries. Preview requests use the
producer's existing output. No intermediate texture or audio processor is required.

## Controller input routing

Control Panel mappings belong to the serialized control binding, one per axis.
The session indexes them by message type and number, then filters by device and
channel. Runtime pickup and edge state are transient. A batch accumulates encoder
deltas before the next signal tick. Both the panel and MIDI In observe the same
event queue and keep independent learn targets.

The OSC adapter preserves argument indices and bounds packet expansion. The signal
engine stores the latest value and frame number per address and argument. Inspector
queries the same data for channel selection. Each OSC In stores its own subscription
while the session owns the shared UDP listener.

## Temporal image kernels and indexed text

`ImageKernel::temporal` describes previous input/output images and reserved uniforms for
history readiness and frame duration. It contains no concrete node identity or graphics
API types. The compiler validates bindings and reserved slots. Infrastructure allocates
persistent history textures and bind groups during preparation. GPU copies capture each
step's inputs/output immediately after drawing, before the texture pool reuses them.
History advances only after command submission. Plan preparation resets it, and history
allocations count toward the 512 MiB texture budget.

Data Mosh is an ordinary domain `Node` that lowers to this contract and a registered
shader. It uses block brightness-gradient motion estimates, previous input and previous
output. Bounded shader work and GPU copies avoid CPU pixel readback and runtime resource
creation. Feedback decay uses elapsed render time with a 60 Hz reference. This effect
simulates datamoshing visually; it does not modify encoded video packets.

Text kernels receive compiled scalar parameter registrations as well as text inputs.
The scalar schedule runs before the text schedule, so an Index signal selects its line
in the same tick. Text Stream splits its stored lyrics only when the graph is rebuilt;
steady selection uses an indexed reference-counted string. Changed text invalidates the
prepared Text image, while unchanged text preserves its image revision. No scheduler
branch names Text Stream or Data Mosh.

The dependency resolver supplies both Deno and Node.js paths when available. An
explicit binary selection pins a single runtime. The URL asset adapter passes the
candidates to yt-dlp in one invocation so its own compatibility checks can skip
unsupported versions without launching probes on the UI thread. The adapter
selects H.264 in MP4 for native playback. Cache migration, downloading and optional audio
conversion run behind `AssetSourceFactory` on a bounded cancellable worker. The media
factory receives the resulting file through the same port as a local video; application
and domain contain no downloader, platform or container-specific branches.

### Clocks and mixed signal types

Tap tempo measures wall-clock intervals. Clip Beat shares the interval estimator and
anchors its phase in elapsed media seconds. Deck Rate owns speed calculation. An Align
edge produces one signed jog in media seconds, wrapped to the shortest beat distance.
The media timeline publishes feedback before control evaluation. This introduces
frame-level timing uncertainty, and the alignment has no audio latency calibration.

The signal compiler records how many text kernels precede each scalar step in topological
order. A scalar step with text inputs runs the pending prefix before reading its slots.
The remaining text steps run at the end of the tick. This supports chains such as Menu →
Text to Number → Number to Text without a frame delay or a graph walk during playback.
File slots are resolved during compilation. Menu strings are prepared on edits and shared
by reference. Cast nodes reuse unchanged text and the timecode formatter used by controls.

Projects can specify a logical control canvas. The desktop adapter fits and centers it in
the expanded view, then applies user zoom and pan. Control positions remain in project units.

## External media tools

Machine preferences store executable overrides separately from patch data. The
application defines the dependency resolver port. Its infrastructure adapter handles
platform search paths, executable checks and WinGet packages. The composition root
resolves the tools before constructing video, audio and web import factories. Settings
checks the draft paths on demand. Saving them takes effect at the next launch so an
active playback session keeps its existing tools. The render loop performs no tool discovery.
