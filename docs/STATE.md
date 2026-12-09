# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A09 bounded dropdown/progress
inventory/dialogue workflow, 2026-12-09, following 3b24bb9 (persistent remapping).
The user authorized continuation and larger connected batches. ADR-0137 owns
shared model/input/drawing, draft authoring, script/save and exported workflows.
A09/A12/G2D remain PARTIAL; integrated 3D stays gated.

## Done

- Authored Dropdown/Progress kinds on the existing UI document/runtime/editor.
  Dropdown has zero to eight stable-ID options with labels/enabled flags and
  optional empty selection. Progress has finite ordered +/-1,000,000 bounds and
  an in-range unsnapped value, with decorative fill/text and no input focus.
- Transient viewport-bounded dropdown overlay draws/hits above ordinary controls
  and ancestor clips. Keyboard/gamepad/touch selection skips disabled choices;
  closed directions change value, open directions change pending selection.
  Accept commits; Escape cancels the popup before screen Back; Tab navigates.
  Disabled/outside clicks do not activate underlying buttons. Held keys act once;
  nonmodal popups block gameplay through their held activation's release.
  Hide/disable/focus/load/screen/option replacement cancels popup capture.
- UiValue now includes stable text IDs; get/set/event/clicked APIs share the typed
  path. ui_set_options(id, [[id,label,enabled],...]) validates a full candidate,
  keeps a surviving selected ID or clears a removed one, closes transient state
  and emits no synthetic input event. Progress values do not snap or emit input
  events. Invalid type/range/option/budget mutations preserve previous state.
- Snapshot optional dynamic options/selected/progress fields preserve inventory
  changes. Missing fields use authored defaults; invalid/kind-mismatched restore
  is atomic. Popups/highlights/pointer state are not serialized. Popup geometry/
  text and closed labels count against existing 16,384 quads. Authored choice
  characters join font baking; dynamic Extra characters/fallback remains unchanged.
- Editor Add controls and whole-range/whole-options Apply/Cancel drafts, with one
  Undo UI/exact Redo and invalid publication refusal. Control fields sit above
  styling; option IDs/labels have usable widths. Closed Dropdown uses focus color.
  Save excludes drafts. Normal Save/reopen retains values and exact source bytes.
- inventory_dialogue_2d consumes a potion, removes it from dynamic choices, updates
  health, earns/enables/equips a key through dialogue and drives gameplay proof.
  Added guide/evidence/README, portable-editor packaging and four CI replays with
  failure/snapshot/screenshot artifacts. Runtime v28; save/preferences version 1.
  No dependencies or releases. Native tools and full/fonts-only SDKs are rebuilt;
  prior v27 SDK remains in a09-choices-prior-web-runtime-v27/.

## Executed validation

- Locked full workspace: 1,156 Rust tests pass (15 new). Final affected UI/font
  and editor checks pass after focus/layout refinements; just check, 55 Python
  checks and strict full/fonts-only WASM Clippy/build/preparation pass. Native
  editor/CLI/player built before GUI batches; replays serial and isolated.
- Tests cover IDs/count/labels/budgets, finite ranges, unsnapped/typed values,
  option preservation/removal, popup pending/commit/cancel/Tab/held release,
  disabled/overlay/outside hits, geometry/clipping/focus/reset, exact fill,
  legacy JSON/defaults/invalid restore and invalid viewport refusal. Authored
  non-ASCII option characters enter the existing atlas. Real scripts and data
  validate consumed inventory, rewards/equipment, typed event counts and Start once.
- Real editor replay passes Progress/Dropdown draft Save-before-Apply, Cancel,
  invalid bounds/duplicate IDs, one Apply/one Undo/exact Redo, save/reopen, Add and
  Undo, then actual keyboard Play/save/load/dialogue/equipment/movement. Authored
  document and source bytes remain exact after Stop/Save. Initial observation
  exposed cramped fields; sizing ID/label fields fixes readability before replay.
- Relocated native export of that exact saved project passes resized pointer
  selection, disabled/outside click isolation, actual F5/F9 across process
  restart, dynamic options/progress and Start count 1 with no restored popup.
  Hidden authoring copy, unrelated cwd and empty developer-tool PATH. Final
  equipment proof: 4096 green / 256 blue pixels at 640x480.
- Final full/fonts-only relocated nested browser exports pass pointer/touch,
  keyboard/software Gamepad API, disabled/outside isolation, held keys, popup-only
  Cancel, dynamic inventory/dialogue/progress and actual F5/F9/Start-once restore.
  Both have 1024 green / 64 blue pixels and no page errors. First replay saved
  while Enter was queued behind Home; waiting for pending-selection state before
  Enter fixes the harness and verifies Home does not commit. No assertion dropped.
- Existing slider/toggle native/browser exports, browser remapping and menu/audio/
  controller/preferences/quota/corrupt-save checks pass. Four shared cases
  (projectile_range/advanced_animation on native/browser) retain bounds/fade/tree
  assertions. Four actual malformed Dropdown/Progress exports and old v27 SDK
  reject before output publication. No exhausted old gate is retried.
- An initial font test lacked the optional fonts feature; feature-gating it and
  explicitly running fonts-enabled checks resolves that harness. Legacy JSON tests
  stay in runtime, which already has serde_json; no test dependency added to UI.
- Logs target/a09-choices-*.log. New receipts/snapshots/screenshots in
  a09-choices-{editor,native,browser,browser-no-physics}/; refusal receipts in
  a09-choices-refusals/; regressions in a09-choices-existing-* and four shared
  cases in a09-choices-exports/ (all under target/). Contract
  UI_CHOICES_AND_PROGRESS_2D.md; evidence evidence/A09_UI_CHOICES_AND_PROGRESS.md.
  Final syntax/YAML/whitespace pass; all 649 local Markdown targets exist and
  pinned mdBook 0.4.52 builds. Thirteen live/export/refusal receipts are verified
  in target/a09-choices-validation.json.

## Remaining acceptance and prior limitations

- Dropdown is bounded to eight options, not a scrolling list. Images, longer/
  scrolling lists/containers/tooltips/nine-slice/drag-drop/UI animation, text entry/
  IME, localization/font fallback/shaping/RTL/plurals/accessibility and complete
  inventory/dialogue content acceptance remain open. Atlas inclusion is not
  shaping or physical glyph/device certification. A09/A12 are not accepted.
- Input remains merged: all very brief modifier chords between ticks, Meta/layout
  breadth, analog capture, per-device/multiplayer routing, device glyphs/vibration/
  dead-zone controls and full touch/hot-plug/hardware acceptance remain open.
  Project picker captures keyboard chords; player capture also supports buttons.
  Prior native hardcoded-map replacement remains fixed; empty maps mean no actions.
- A03 RV01 software contract remains implemented: 64 MiB buffered entry/256 MiB
  current player payload, streaming without a package ceiling. Immutable mmap/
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

Continue a substantial connected A09 UI batch: saved images and longer/scrolled
inventory lists or text entry/IME, with resource validation, scripts, history,
save/restart and matching native/browser export. Reuse this saved UI foundation;
avoid a parallel widget system or disconnected demo. Input/device/very-brief-chord
and localization/accessibility breadth stays visible. Advance independent Phase A
work when only unavailable/exhausted gates remain; do not repeat this completed
batch merely because overall A09 remains partial. A10–A12 and external acceptance
remain in ENGINE_COMPLETION_PLAN.md. Local tests are not fresh hosted CI or release
acceptance.

Master advanced to c3bf0c1 (PR #30). Verified it contains 3b24bb9 and has the
identical committed tree, then safely fast-forwarded this branch with working
changes preserved. No rebase, force push or source conflict resolution needed.
