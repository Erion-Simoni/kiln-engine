# Changelog

All entries below are **unreleased**. Workspace version `0.1.0` does not establish
a published application release. Historical implementation records are in
[PLAN_PROGRESS.md](docs/PLAN_PROGRESS.md) and Git history; release support and
remaining gates are in the [completion plan](docs/ENGINE_COMPLETION_PLAN.md).

## Unreleased

### Added

- Saved vertical Scroll containers for ordinary child widgets, nested wheel
  handling, focus reveal and persisted position. Rich inventory cards connect
  images, buttons, inspection data and native/browser gameplay.

- Saved scrolling List controls with bounded visible rows, keyboard/controller/
  pointer/touch input, independent browsing position, script options and saved
  state. The existing inventory example gains a catalogue/inspection workflow.

- Saved named PNG images with atlas crops, tint/aspect fitting, import/history,
  strict script swaps, saved values and bounded native/browser resource loading.
  Inventory icons and dialogue portraits extend the existing gameplay example.

- Authored Dropdown/Progress controls with Apply/Cancel history, stable text IDs,
  bounded popup input, typed events, dynamic options and save state. The inventory/
  dialogue example connects consumed items, rewards and equipment to gameplay.

- Persistent keyboard/chord and gamepad-button remapping with capture feedback,
  reset, preferences and old-save independence across native/browser hosts.
  Input defaults now have editor capture cancellation and Undo/Redo history.

- Saved Slider/Toggle authoring, typed value callbacks, bounded drag/keyboard
  input, preferences and legacy-compatible dynamic UI saves. Settings sample
  connects values to gameplay in native and browser runtimes.

- Combined platform example covering stairs/slopes, one-way/moving supports,
  trigger removal, queries and a limited motorized joint. Includes actual joint
  draft/history/restart and native/browser save/load/export checks.
- Contribution guide and structured bug/feature reports.

### Fixed

- UI artwork uses an explicit sRGB upload so PNG midtones match editor previews
  and exported games; mip colors average in linear light.

- Native player no longer replaces project bindings with hardcoded sample actions.
- Action lookup honors modifier chords and finite gamepad thresholds consistently;
  captured keys do not also activate gameplay or editor shortcuts/tools. Failed
  preference writes preserve bindings, and invalid input refuses publication.

- Inspecting UI colors preserves exact authored values. Slider Apply/Cancel
  stages a whole range/value edit and Undo restores it together; invalid UI
  Save/Save As refuses publication before touching the destination.

- V1/V2 archive framing, metadata, paths and ranges validate before allocation.
  Atomic packing preserves existing archives on failure; repeated CLI packing
  excludes its previous output. Streaming handles large valid payloads. Native
  player/export enforces 64 MiB per buffered entry/256 MiB resident payload and
  refuses unsupported resources before publishing a game.
- Atlas replay waits for persisted identities/bake state and the prior scene
  frame before pixel comparisons, retaining rename/rebuild/restart assertions.
- Current gameplay saves retain delivered logical collision pairs, preventing
  duplicate trigger enters after loading inside an overlap and retaining pending
  exits. Legacy saves without history keep their previous cold initialization.

### Development workflow

- Review-driven archive/CI/reliability tasks have explicit milestone ownership.
  Sessions target larger connected batches, reuse unaffected validation and move
  past documented blockers while preserving acceptance requirements.

### Compatibility and limitations

- The current checked feature checkpoint uses runtime contract **v31**; use
  matching editor/exporter/player/browser tools. New named-image resources and controls/value payloads/options builtin require
  a matching runtime. Gameplay save version stays 1 with optional control fields.
- Rust `UiValue` includes `Text` and is `Clone` rather than `Copy`.
- G2D remains open. General exact dynamic-physics restoration, physical reference
  hardware and independent developer acceptance remain incomplete. Existing 3D
  types/preview are scaffolding; they are not an integrated 3D game runtime.
