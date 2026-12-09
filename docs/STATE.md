# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A09 saved settings controls,
2026-12-09, following 9af8d56 (A03 archives). User authorized continuation under
the larger-session policy. ADR-0135 records the connected authoring/input/script/
preferences/save/export batch. A09 and G2D remain PARTIAL; integrated 3D is gated.

## Done

- Shared authored Slider/Toggle kinds, finite bounded ranges and step snapping,
  endpoint/partial-endpoint stepping, pointer drag capture and touch toggles,
  keyboard/gamepad focus/activation, Home/End, held-edge suppression and capture
  cancellation on hide/disable/focus loss/load/screen changes. Extra geometry
  respects the existing 16,384 UI-quad budget and ancestor clipping.
- UI Designer/Layout Editor Add controls, default focus/navigation, checked state,
  value-event names and slider range/step/value draft. Apply validates all fields
  together in one Undo UI; Cancel and Save-before-Apply preserve the document.
  Invalid UI Save/Save As refuses before destination mutation. Inspecting colors
  no longer introduces floating-point drift from painting egui's color picker.
- Typed ui_get_value/ui_set_value/ui_event_value builtins and coalesced latest
  input-change payloads. Script setters reject bad types/nonfinite/out-of-range
  values, snap sliders, publish atomically and emit no synthetic input events.
  Optional saved slider_value/checked fields preserve dynamic controls. Legacy
  fields default to authored values; invalid restore preserves the current run.
- settings_controls_2d connects slider speed/toggle tint to actual gameplay and
  independent player preferences. Modal input captures axes/actions while world
  ticks continue; F5/F9 retains values without restarting the UI controller.
  Added guide/evidence/sample README and portable-editor sample packaging.
- Runtime contract v26 requires matching editor/exporter/player/prepared SDKs.
  Game save version stays 1. Native tools and full/fonts-only browser SDKs built;
  prior v25 SDK preserved at target/a09-prior-web-runtime-v25. Actual old-SDK export
  refuses before output publication. No dependencies or releases added.
- CI runs editor history/input replay, relocated native settings export and both
  browser variants, retaining screenshots/snapshots/failure logs. Existing strict
  assertions and first-failure behavior remain intact.

## Executed validation

- Final locked full-workspace suite: 1,131 Rust tests pass (16 new). just check,
  55 Python tests, strict full/fonts-only WASM Clippy/build/preparation pass.
  New regressions cover bounds, steps/endpoints, types, clipping/budgets, pointer
  edges/coalescing, keyboard/gamepad edges, reset, legacy/invalid restore, real
  settings scripts, authoring/history/save refusal and unchanged color painting.
- Real editor replay passes exact color/data preservation, drafts/Cancel/invalid
  Apply, one Apply/one Undo/exact Redo, save/reopen, Add Slider/Toggle/history,
  modal capture, held Space once and F5/F9 Start-once continuation. Stop/Save
  preserves authored document/source bytes. Initial interactive probe revealed
  and fixed color drift; final replay passes on its first complete run.
- Relocated native export of the exact editor-saved project passes with source
  hidden, unrelated cwd/empty developer-tool PATH, resized pointer input,
  speed-driven movement, F5/F9 across process restart and fresh preferences.
  At 640x480: 4096 green marker / 256 blue hero pixels.
- Both relocated nested browser SDK variants pass real drag/touch/key input,
  Home/End, held-edge suppression, DOM blur/focus cancellation, modal capture,
  actual F5/F9, Start once, fresh preference startup and gameplay movement/color.
  At 320x240: 1024 green marker / 64 blue hero pixels; no page errors. Initial
  browser harness map-vs-vector snapshot assumption was corrected; no engine
  blocker or dropped assertion. DOM focus is not physical OS/device acceptance.
- Existing browser menu/Gamepad-API/audio/preferences/quota/corrupt-save suite
  passes. Existing advanced_animation and contact_save_2d exports pass on native
  and browser (four cases), retaining fade/tree/bounds assertions. No exhausted
  old widget or sprite-stress gates rerun. GUI tests serial after builds.
- Syntax/YAML/whitespace pass; all 628 local Markdown link targets exist; pinned
  mdBook 0.4.52 builds. Receipts target/a09-controls-validation.json, logs
  target/a09-controls-*.log, docs build a09-controls-docs/, replays in
  a09-controls-{editor,native,browser,browser-no-physics}/, old SDK refusal in
  a09-controls-sdk-mismatch/ and four existing cases in a09-controls-exports/.
  Contract UI_CONTROLS_2D.md; evidence evidence/A09_UI_CONTROLS.md.

## Remaining acceptance and prior limitations

- A09: remapping/multiple players/dead zones/hot-plug/device glyph/vibration and
  touch breadth; images/progress/dropdowns/text entry/lists/tooltips/scrolling/
  containers/nine-slice/drag-drop/UI animation; localization/font fallback/
  shaping/RTL/plurals/accessibility and complete inventory/dialogue workflows.
  Input replay does not certify physical controllers/touch/display hardware.
- A03 RV01 software contract remains implemented. Buffered entries 64 MiB/current
  player resident payload 256 MiB; streaming has no package ceiling. Immutable
  mmap backing/power-loss/hostile-filesystem/performance/Windows acceptance and
  HTTP WebArchiveLoader remain open. RV02/RV03: local atlas replay resolved on
  attempt 3; fresh hosted gates and reported Skybridge clip failure remain open.
  Prior direct CI-log HTTP403 remains one unavailable attempt; do not loop.
- A08: complete obstacle-course/general dynamic save-load/hardware/performance
  acceptance. Logical pairs do not serialize solver caches. Arbitrary spinning,
  rotating one-way carrying and crushing/damage remain open. Character carrying
  queries completed snapshots; one-way policy targets horizontal surfaces.
- A07 full OS authoring/reimport, external rig import and hardware/performance
  acceptance remain open. A05/A06 gaps remain. A04 source widget gate exhausted
  three attempts; older general saved-physics divergence remains deferred. A03
  identity/override/crash-transaction and A02 combined Inspector gates remain
  deferred. Browser sprite_offscreen/sprite_overflow screenshot timeouts remain
  blocked, not passed. Do not reset attempts at a prompt boundary.
- Preserve APIs/history/samples, SDKs/caches/saves/recovery. Controllers assume
  stationary ancestors and one movement owner per body. G2D is not accepted.

## Next

Continue a substantial connected A09 input/settings batch: authored remapping
and preference persistence with device/focus feedback, or reusable controls for
inventory/dialogue. Keep authoring/validation, runtime scripts, save/restart and
native/browser paths together; reuse completed controls instead of adding a
parallel UI system. Move independent Phase A work forward when only unavailable
or exhausted gates remain; do not repeat this completed batch or require another
continuation just to cross a milestone boundary. A10–A12 and external acceptance
remain visible in ENGINE_COMPLETION_PLAN.md.

Master remains edb3aaf after fetch; feature work extends 9af8d56. No master merge
or force push needed. Local validation is not a hosted-CI or release sign-off.
