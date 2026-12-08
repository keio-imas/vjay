# Slider and patch editing validation

Validated on Apple Silicon macOS on 2026-12-08. These are correctness checks, not FPS
or throughput measurements. Windows runtime testing was not available in this session.

- Formatting and strict workspace Clippy passed.
- The workspace suite passed 174 tests; 56 environment-dependent tests were ignored.
- Explicit native GPU runs passed the GPU graph regression and the random Slider example.
- Slider tests cover trigger edges, first-frame triggers, missing values, clamping,
  paused timestamps, manual takeover, repeated writes of the same stored value,
  simultaneous-command priority and state preservation across graph recompilation.
- GPUI mouse simulation confirms a Slider remains draggable after an external update
  and starts dragging from the displayed value. Control Panel creation selects the
  stateful Slider rather than a seek controller.
- Legacy Value/Minimum/Maximum wires migrate to the new input layout once. Control
  bindings retain their parameter indices.
- GPU captures from [the example](../examples/random-slider.vjay.json) verify that
  random changes and manual overrides reach Transform. Moving Slider into a subpatch
  preserves the image and does not add a GPU pass.
- Search tests cover identifiers, case, fullwidth ASCII, whitespace, punctuation,
  reordered words and a minor spelling error. Insertion tests verify search focus,
  Backspace, Enter, compatible filtering and internal scrolling without panning.
- Geometry tests verify new node placement after large pan offsets and multiple zoom
  levels. Ordinary additions use the visible center; wire insertion uses its anchor.
- The release build passed and rendered the example at 320×180 through Metal. The
  locally signed macOS bundle was updated and verified. Debug build artifacts were
  removed after verification.

Slider stores its initial/manual Value parameter in the project. The trigger-held
runtime value is retained during graph edits and initialized again when a project loads.
