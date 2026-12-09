# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A09 saved named UI images,
2026-12-09, following 4b3f0b3 (dropdown/progress inventory/dialogue). The user
continues to authorize larger connected batches and skipping exhausted/external
gates. ADR-0138 owns this image/resource/authoring/script/export batch.
A09/A12/G2D remain PARTIAL; integrated 3D stays gated.

## Done

- Shared Image widgets and up to 64 named PNG resources/atlas crops on the existing
  UI document. Contain/Cover/Stretch, tint, optional captions, anchors and parent
  geometry/UV clipping use shared drawing. Images are decorative; empty slots are
  blank and low-level missing banks show a visible checker. Old draw API remains.
- Unique-source preflight/decode before uploads or export publication. Limits:
  16 MiB encoded/file, 4096/dimension, 64 MiB aggregate unique RGBA8 per bank.
  Shared crops upload once. Native reads are bounded and refuse observed path
  escapes/symlinks. Editor/native/browser overlay banks are separate from scene
  textures/fonts. Bank ownership is replaced on reload; failed preview refresh
  retains the same project's last valid bank and reports an error.
- Editor Fonts / Images import, crop Apply/Cancel and widget image/fit Apply/Cancel
  use whole-document UI history. Invalid drafts preserve authored data and Save
  excludes drafts. External import validates before copying, refuses conflicting
  bytes/observed links, retains files on Undo/unregister and guards referenced
  removal. Shared asset dependency/path rewriting covers image paths/identities.
- ui_get_value/ui_set_value share strict text resource IDs on the active screen;
  empty clears, unknown names/wrong types/off-screen IDs refuse. No synthetic
  input events or arbitrary script paths. Optional snapshot image fields retain
  swaps across saves and moves; legacy missing fields use authored defaults;
  invalid/kind-changed restore refuses atomically. Save/preferences stay version 1.
- Inventory/dialogue example extended in place with potion/map/key icons, changing
  keeper portrait and HUD badge, using two original tiny PNG fixtures. Scripts
  connect selected/earned items and dialogue to named swaps. Existing controls,
  dynamic inventory/progress, gameplay and save behavior remain covered.
- Native pixel replay exposed double-encoded PNG midtones. Explicit sRGBA artwork
  uploads now match egui preview/source colors; existing linear RGBA/font upload
  contracts remain. Optional sRGB mip colors average in linear light with linear
  alpha. Export/preview font character collection now includes dropdown labels.
- Runtime v29; no dependency or release. Matching editor/player/CLI and full/
  fonts-only browser SDKs rebuilt. Prior v28 SDK preserved in
  target/a09-images-prior-web-runtime-v28/. New guide/evidence, sample provenance,
  budgets/changelog/plan and CI authoring/pixel/refusal artifact wiring added.

## Executed validation

- Final locked full workspace: 1,170 Rust tests pass (14 new). just check passes
  after the shared renderer fix; fonts-enabled UI and final editor image suites
  pass. Strict full/fonts-only WASM Clippy/build/preparation and 55 Python checks
  pass. Affected tools finish rebuilding before serial isolated GUI replays.
- Tests cover resource IDs/paths/UVs/count/bounds, bad PNG/dimensions/encoded and
  aggregate limits with zero uploads, unique-path deduplication, fit/clipping,
  extreme finite geometry, tint/alpha, passive input, empty/missing bank behavior,
  strict builtins, real scripts, legacy/invalid JSON and unchanged live state.
  Editor data tests cover collision-safe import/history, guarded removal, exact
  save/reopen, asset identity/path moves and observed symlink refusal without
  outside directory creation. Mip test preserves existing linear behavior.
- Actual editor PNG import/crop/assignment/fit replay passes Save-before-Apply,
  Cancel, invalid crop, one Apply/Undo/exact Redo, removal guards/file retention,
  Add/Undo, painted crop preview and normal save/reopen. The second replay fixes
  a harness assumption: Redo restores document data, not resource-picker selection.
  It explicitly reselects the resource and compares exact f32 roundtrips.
- Exact editor-saved project passes relocated native export with authoring source
  hidden, unrelated cwd and empty developer-tool PATH. At 640x480, all eight
  checked icon/portrait/restored pixels match original PNG RGB bytes. Actual F5/F9
  across fresh processes retains swaps, choices/progress and Start count 1; old
  disabled/outside/popup/equipment/movement assertions remain. Proof has 4096
  green / 256 blue pixels. Initial color failure is resolved, not waived.
- Both relocated nested browser variants pass nine exact image checks, pointer/
  touch/keyboard/software Gamepad API, dynamic inventory/dialogue, actual F5/F9,
  Start once and gameplay movement. Proof has 1024 green / 64 blue pixels and no
  page errors. Missing/corrupt image responses retain error gate/hidden gameplay/
  unchanged storage; repaired responses recover via Reload -> Ready -> Play.
  A harness initially expected a disabled button; the established error contract
  provides Reload game, which is now asserted and exercised instead.
- Eleven CLI refusals validate specific missing/corrupt/oversized PNG, bad UV,
  unknown name and actual old v28 SDK errors before publication. Native CI runs
  five native cases; browser CI runs all and synthesizes an old contract only if
  no historical SDK exists. Matching resources are checked, not generic failures.
- Previous dropdown/progress editor and slider/toggle browser regressions pass.
  The editor replay finishes invalid drafts/history/reopen, actual Play/F5/F9,
  inventory/dialogue/equipment/movement and authored/source preservation. It
  exposed a fixed-corner resize assumption and a normal-Quit timeout; the helper
  now observes the painted border before resizing, verifies width and captures
  close-timeout screenshots. The final fresh replay passes on attempt 3; no
  assertions were removed and no new exhausted gate remains.
- Logs: target/a09-images-*.log. Screenshots/snapshots/results:
  a09-images-{editor,native,browser,browser-no-physics,refusals}/ under target/.
  Existing-control regressions use a09-images-choices-editor-final/ and
  a09-images-controls-browser/. Contract UI_IMAGES_2D.md; checkpoint
  evidence/A09_UI_IMAGES.md. Seven result receipts are checked in
  target/a09-images-validation.json. Python/JS syntax, CI YAML, local Markdown
  links/whitespace and pinned mdBook 0.4.52 build pass. Generated artifacts stay
  outside Git. Local tests and CI wiring do not establish fresh hosted CI or release acceptance.

## Remaining acceptance and prior limitations

- Dropdown remains bounded to eight choices. Longer/scrolled lists/containers,
  tooltips/nine-slice/drag-drop/UI animation, text entry/IME, localization/font
  fallback/shaping/RTL/plurals/accessibility and full inventory/dialogue content
  acceptance remain open. Image software support does not accept A09/A12/G2D.
- Input remains merged: all very brief modifier chords between ticks, Meta/layout
  breadth, analog capture, per-device/multiplayer routing, glyphs/vibration/
  dead-zone controls and full touch/hot-plug/physical hardware acceptance remain
  open. Project picker captures keyboard chords; player also captures buttons.
- A03 RV01 software contract remains implemented: 64 MiB buffered entry/256 MiB
  current player payload, streaming without a package ceiling. Immutable mmap,
  hostile-filesystem/power-loss/Windows/performance and HTTP WebArchiveLoader
  remain open. Local atlas resolved on attempt 3; fresh hosted CI and reported
  Skybridge clip failure remain open. Prior CI-log HTTP403 is one unavailable
  attempt; do not loop without changed access.
- A08 obstacle-course/general dynamic save-load/hardware/performance acceptance
  remains open. Logical pairs do not serialize solver caches; arbitrary spinning,
  rotating one-way carrying/crushing remain open. One-way policy targets horizontal
  surfaces and carrying uses completed snapshots.
- A07 full OS authoring/reimport/external rigs/hardware and A05/A06 gaps remain.
  A04 source widget exhausted three attempts; older general saved-physics pose
  divergence remains deferred. A03 identity/override/crash-transaction and A02
  combined Inspector remain deferred. Browser sprite_offscreen/sprite_overflow
  timeouts stay blocked, not passed. New prompts do not reset attempt counts.
- Preserve APIs/history/samples, SDKs/caches/saves/recovery. Controllers assume
  stationary ancestors and one movement owner per body. No G2D sign-off.

## Next

Continue with a connected A09 saved scrolling list/container workflow, reusing
existing controls, resource banks and typed values. Include authored drafts,
validation/budgets, clipping/focus/input, scripts, saves and native/browser exports
in one substantial batch. Text entry/IME and localization/accessibility remain
separate open breadth. Advance independent Phase A work when only unavailable/
exhausted gates remain; preserve G2D and old attempt counts. A10-A12 and external
acceptance remain in ENGINE_COMPLETION_PLAN.md; do not repeat completed image or
choice batches merely because A09 remains partial.

Origin/master remained c3bf0c1 at fetch; this branch continues from 4b3f0b3.
No rebase, force push or master merge was needed for this batch.
