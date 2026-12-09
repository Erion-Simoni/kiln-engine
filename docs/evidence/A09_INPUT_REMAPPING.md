# A09 persistent action-remapping checkpoint — 2026-12-09

Branch `fix/a01-ci-baseline`, ADR-0136, following 7b47813. Shared effective binding
queries, bounded capture and independent preferences now connect project default
editing to actual player settings. Runtime **v27**, preferences/game saves remain
version **1**, no new dependency. [Contract and walkthrough](../INPUT_REMAPPING_2D.md).

## Implemented behavior

- Canonical logical keys, exact Ctrl/Shift/Alt chords, deterministic finite
  gamepad-threshold evaluation and bounded map/override validation. Project input
  refuses invalid parse/Save/Save As/runtime/export publication. Player overrides
  are optional complete per-action lists; missing fields use authored defaults.
- Fresh key/chord/gamepad-button capture ignores the opener/held input, axes and
  reserved F5/F9, consumes semantic navigation and blocks gameplay until release.
  Escape/focus/load/scene changes cancel transient capture. Pointer Cancel, status,
  error and completion UI events support paused settings. Attached VM failure
  returns shared capture/preferences to the parent. No capture enters save files.
- Overrides, reset and labels share existing preferences/storage. Corrupt/future/
  invalid documents and write/quota failures preserve old bindings and bytes.
  Loading older gameplay slots retains newer player preferences. Removed action
  overrides remain inactive without being discarded. Other settings survive reset.
- Editor defaults capture fresh modifier-aware key events, treat Escape as Cancel,
  retain one edit per Undo/exact Redo, and survive save/reopen. Project switching
  clears capture/history; new action IDs cannot overwrite existing IDs. Capture
  consumes editor shortcuts and does not switch gizmo tools or Quick Actions.
- The native player previously replaced the authored map with a hardcoded map
  every tick (Fire became Z). Removing that private fallback/override makes the
  shared compiled project defaults authoritative in all three hosts. An empty
  authored map now consistently defines no actions; no implicit sample mappings
  are supplied. This is an intentional parity correction.

## Executed validation

- Focused core/editor/runtime checks pass. Coverage includes canonical aliases,
  modifier/binding bounds, exact history and Save/Save As refusal, opener/held
  input, quick primary-key edges, cancellation/focus, controller semantics/axis
  noise, quota/corrupt preservation, legacy preferences, repeated default install,
  newer preferences with an old slot, scene transfer, attached VM failure,
  paused completion feedback and gameplay capture without any modal screen.
- All **1,141** locked workspace Rust tests (10 net new) and **55** Python checks
  pass. `just check`, native tools and strict full/fonts-only browser
  builds/preparation pass. Prior v26 SDK is preserved separately. Current v27
  tools and prepared runtimes match; previous checkpoints remain historical.
- Real editor replay passes Escape/no edit, exact Ctrl+J capture, one Undo/exact
  Redo, new-action history, reopen and actual Ctrl+J gameplay. Runtime capture
  cancellation and F5/F9 retain newer K preferences with Start count 1, preserving
  the authored Ctrl+J document/source bytes. An initial repeat-key unit harness
  used a new egui context each frame; retaining context and a real key release
  corrected its inaccurate repeat simulation.
- Both full and fonts-only relocated nested browser exports pass pointer/touch/
  keyboard capture, held opener, Escape, exact Ctrl+K, semantic controller-token
  capture, software Gamepad API disconnect, actual F5/F9, old-save/new-preference
  independence, fresh preferences and reset. Quota/corrupt preferences refuse
  writes without altering bytes or effective binding. No page errors. First
  replay clicked before returning to settings; persisted screen-state waits fix
  the harness without changing engine semantics or dropping assertions.
- Repaired relocated native export of the exact editor-saved project passes on
  attempt 2. It preserves authored Ctrl+J, captures K at resized coordinates,
  cancels capture, loads an older slot with newer preferences, resumes across a
  process restart and starts a separate fresh game from preferences. Reset
  restores the authored chord, whose actual input drives gameplay. Proof:
  **4056 green / 256 blue pixels** at 640×480 (HUD text partly covers the marker).
  Source copy is hidden, working directory unrelated, developer-tool PATH empty.
  Each replay uses a new player data directory.

## Native export follow-up

The first relocated native run refused its initial authored-label assertion:
the snapshot showed **Z**, while both saved and packed source declared **Ctrl+J**.
Inspection found the per-tick hardcoded replacement. That is a real player bug,
not a fixture timing issue. The repaired player was rebuilt and the exact authored
project replay passes on attempt 2; the final receipt is under a09-remap-native/. No exhausted historical widget gate is retried.

Existing native/browser menu/audio/controller/preferences/quota/corrupt-slot
checks and slider/toggle exports pass after the parity fix. projectile_range and
advanced_animation export on both targets with original bounds/fade/tree
assertions (four cases). Syntax/YAML/whitespace pass; all 638 local Markdown
link targets exist and pinned mdBook 0.4.52 builds. Thirteen live/export/SDK
result receipts are verified in target/a09-remap-validation.json. Actual v26 SDK
refusal occurs before output publication.

## Reproduce and evidence paths

```sh
cargo test --locked --workspace
just check
python3 tests/native/input_remap_smoke.py
python3 tests/native/input_remap_export_smoke.py
node tests/web/input_remap.cjs target/debug/web-runtime
WEB_REMAP_EVIDENCE=target/a09-remap-browser-no-physics node tests/web/input_remap.cjs target/a09-remap-no-physics-runtime
```

Native replay requires Xvfb/xdotool/ImageMagick and matching tools. Browser replay
requires Playwright/Chromium. CI prepares its fonts-only SDK at
`target/web-no-physics-runtime`, runs all four replays and retains their result,
snapshot, screenshot, failure and log artifacts. Local receipts are under
`target/a09-remap-{editor,native,browser,browser-no-physics}/`; suite/build logs
are `target/a09-remap-*.log`. Generated artifacts remain outside Git. GUI checks
are serial and follow builds, with isolated project/browser/player data.

This proves a Linux Xvfb/software-rendered and Chromium/SwiftShader workflow.
Software Gamepad API connect/disconnect and DOM focus are not physical device,
OS layout or hardware certification. All very brief modifier combinations
between fixed ticks, analog capture, per-device/multiplayer routing, glyphs,
localization/accessibility and complete input/UI acceptance remain open. G2D is
not accepted; A02–A08 and sprite-stress deferrals retain their prior attempt counts.
