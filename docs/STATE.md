# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A09 persistent action remapping,
2026-12-09, following 7b47813 (saved sliders/toggles). The user authorized the next
substantial connected batch. ADR-0136 records project-default capture/history,
shared effective bindings, player overrides, feedback and native/browser parity.
A09 and G2D remain PARTIAL; integrated 3D is gated.

## Done

- Canonical key aliases, exact Ctrl/Shift/Alt chords, bounded input maps and
  deterministic finite gamepad-threshold action/axis lookup. Maps allow 256
  actions, 16 bindings/action, 64-byte keys, matching/nonempty 128-byte IDs.
  Project parse, Save/Save As and runtime/export refuse invalid candidates.
- Shared player capture for fresh keys/chords/gamepad buttons. It ignores held
  openers, modifier-only presses, axes and reserved F5/F9; consumes UI navigation;
  blocks gameplay through capture and held-key release; supports Escape/pointer
  Cancel, status/error and completion callbacks even in paused menus. Focus loss,
  load/scene transition discard transient capture. Attached VM failure returns
  capture/preferences to the parent. No capture is serialized.
- Optional input_bindings in version-1 preferences stores complete per-action
  overrides separately from project defaults and gameplay slots. Legacy fields
  use defaults; removed actions retain inactive data. Reset preserves other
  settings. Corrupt/future/invalid/quota/write failures preserve prior live
  bindings and bytes. Older game saves retain newer preferences; fresh sessions
  read them. Six registry/host builtins expose capture/label/reset/status/error.
- Project Input Rebinding now captures fresh modifier-aware events, handles
  Escape before assignment, supports Undo Bindings/Redo Bindings, collision-free
  new IDs and owner-scoped history. Capture consumes editor shortcuts and does
  not change gizmo tools/Quick Actions. Play forwards Ctrl/Alt as well as Shift.
- Fixed real native-player parity bug exposed by the export replay: it replaced
  project bindings with hardcoded sample actions every tick (Fire became Z).
  Removed the private hardcoded map and per-tick replacement; shared compiled
  project defaults now apply in all hosts. Empty maps define no actions.
- input_remapping_2d connects authored defaults, capture, error/status, reset and
  actual action-driven gameplay. Added guide/evidence/README, portable example
  packaging and CI replay/artifact wiring. Existing UI controls remain intact.
- Runtime contract v27 requires matching tools/SDKs. Preferences/game saves stay
  version 1; no dependencies or release published. Full/fonts-only v27 SDKs and
  native tools built. Prior v26 SDK preserved at a09-remap-prior-web-runtime-v26/;
  actual old-SDK export refuses before publication.

## Executed validation

- Final locked full workspace: 1,141 Rust tests pass (10 net new). just check,
  55 Python checks, strict full/fonts-only WASM Clippy/build/preparation and native
  tools pass. Extra final tests cover paused completion feedback and capture
  without any modal screen; player/editor rebuilt after affected fixes.
- Coverage includes aliases/modifiers/bounds, invalid Save/Save As preservation,
  history, opener/held/quick primary edges, Escape/focus, controller semantics,
  axis noise, quota/corrupt/legacy data, repeated defaults, old-slot independence,
  scene transfer and attached VM failure. Initial egui repeat test used a fresh
  context each frame; persistent context plus a release fixed that harness.
- Real editor replay passes exact Escape/no edit, Ctrl+J capture, one Undo/exact
  Redo, new action/history, reopen and actual authored chord gameplay. Runtime
  capture cancellation and F5/F9 keep newer K preferences with Start count 1.
  Stop/Save preserves the authored Ctrl+J document and exact source bytes.
- Native export first failed initial-label assertion: saved/packed defaults were
  Ctrl+J but runtime snapshot was Z. Hardcoded player replacement identified and
  fixed. Attempt 2 passes on exact editor-saved source: relocated artifact, hidden
  authoring copy, unrelated cwd/empty developer-tool PATH, resized pointer input,
  cancellation, old-slot/new-preference independence, process restart, fresh
  preferences and reset to authored chord. 4056 green / 256 blue pixels at
  640x480; HUD text partly covers the marker. New player data directory per run.
- Both relocated nested browser variants pass touch/pointer/keyboard capture,
  held opener, Escape, Ctrl+K, semantic gamepad-token capture, software API
  disconnect, actual F5/F9, old-slot/new-preference independence, fresh settings,
  reset and quota/corrupt write preservation; no page errors. First browser
  replay clicked before returning to settings; persisted screen-state waits
  resolved the harness race. DOM/software API checks do not certify hardware.
- Existing native/browser menu/audio/controller/preferences/quota/corrupt-save
  checks pass. Existing slider/toggle native/browser exports pass. Four shared
  exports (projectile_range and advanced_animation on both backends) pass with
  original bounds/fade/tree assertions. All GUI tests serial after builds.
- Suite/build logs target/a09-remap-*.log; receipts/screenshots/snapshots in
  a09-remap-{editor,native,browser,browser-no-physics}/; old-SDK refusal in
  a09-remap-sdk-mismatch/; regressions under a09-remap-existing-* and four shared
  cases under a09-remap-exports/ (all under target/). Contract
  INPUT_REMAPPING_2D.md, evidence evidence/A09_INPUT_REMAPPING.md. Final docs,
  syntax/YAML/whitespace pass, all 638 local Markdown targets exist and pinned
  mdBook 0.4.52 builds. Thirteen live/export/SDK receipts are checked in
  target/a09-remap-validation.json.

## Remaining acceptance and prior limitations

- A09: all very brief modifier chords between fixed ticks; logical-layout/Meta
  breadth, analog capture, per-device/multiple-player routing, device glyphs/
  vibration/dead-zone controls and full hot-plug/touch/hardware acceptance. The
  input stream is still merged. Project picker captures keyboard chords; player
  capture also supports gamepad buttons. Physical controllers remain unverified.
- Images/progress/dropdowns/text entry/lists/tooltips/scrolling/containers/nine-slice/
  drag-drop/UI animation, font fallback/shaping/RTL/plurals/localization/accessibility
  and complete inventory/dialogue workflows remain open. Existing slider/toggle
  snapshot/input/preferences capabilities are retained; A09 is not accepted.
- A03 RV01 software contract remains implemented: 64 MiB buffered entry/256 MiB
  current player payload; streaming has no package ceiling. Immutable mmap backing,
  power-loss/hostile-filesystem/Windows/performance and HTTP WebArchiveLoader
  remain open. Local atlas replay resolved on attempt 3; fresh hosted CI and
  reported Skybridge clip failure remain open. Prior CI-log HTTP403 is one
  unavailable attempt; do not loop without changed access.
- A08 complete obstacle-course/general dynamic save-load/hardware/performance
  acceptance remains open. Logical pairs do not serialize solver caches.
  Arbitrary spinning/rotating one-way carrying/crushing remain open; one-way
  policy targets horizontal surfaces and carry queries completed snapshots.
- A07 full OS authoring/reimport/external rigs/hardware acceptance and A05/A06
  gaps remain. A04 source widget exhausted three attempts; older general saved
  physics divergence remains deferred. A03 identity/override/crash-transaction
  and A02 combined Inspector gates remain deferred. Browser sprite_offscreen/
  sprite_overflow screenshot timeouts remain blocked, not passed. Do not reset
  attempt counts merely because a new prompt starts.
- Preserve APIs/history/samples, SDKs/caches/saves/recovery. Controllers assume
  stationary ancestors and one movement owner per body. No G2D sign-off.

## Next

Continue a connected A09 inventory/dialogue UI batch: images/progress/lists or
text entry with authored data, script access, validation, save/restart and matching
native/browser paths. Reuse the saved UI/runtime/preferences foundations; avoid
parallel widget systems or a disconnected demo. Input device/very-brief-chord and
localization/accessibility breadth stays visible. Advance independent Phase A
work when only unavailable/exhausted gates remain, without repeating completed
batches. A10–A12 and external acceptance remain in ENGINE_COMPLETION_PLAN.md.

Master remains edb3aaf after fetch. No master merge/rebase/force push needed.
Local validation is not fresh hosted-CI or release acceptance.
