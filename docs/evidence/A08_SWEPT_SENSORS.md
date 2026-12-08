# A08 swept sensor callbacks — 2026-12-08

Branch `fix/a01-ci-baseline`, following `f149231`, under ADR-0130. A08 remains
PARTIAL; the broader course/hardware gates and prior deferrals remain open.

## Implemented

- Per-step Rapier EventHandler records sensor Started/Stopped flags by sorted
  stable source-ID pairs. Authored sensors enable collision-event reporting.
  Fully crossed sensors now reach the existing get_collision_events query and
  attached enter/exit callbacks, even without a sampled overlap.
- Merge with the ordinary overlap bridge, deduplicate multiple collider hits and
  preserve per-pair order. A prior overlap exit remains before a fresh crossing's
  enter/exit. Different pairs sort by source ID, without a hit-time ordering claim.
  Both bodies consume their events before Update through the existing pending tick.
- Masks and actual CCD tier/path rules apply. Sensor crossings remain nonblocking;
  a solid impact clips away triggers beyond the obstruction. Teleports/character
  position commits infer no path. The transient collection clears every step and
  is consumed by synchronization; there is no cross-tick history/save payload.
- Saved `swept_sensors_2d` exercises circle/capsule/polygon crossings, root query,
  callback counts/order on both bodies, a masked comparison and a shielded probe.
  The proof marker is live, returning red if counts become invalid. Shared catalog
  appends case **25**, retaining old order/assertions; portable example and native
  CI replay/artifacts added. [Guide](../SWEPT_SENSORS_2D.md) documents authoring/scope.
- Runtime contract **v23**. Native editor/player/CLI and matching default browser
  SDK rebuilt. Prior v22 SDK retained at `target/a08-prior-web-runtime-v22/`;
  matched fonts-only v23 SDK at `target/a08-sensors-no-physics-runtime/`.
  Default raw WASM restored after the fixture. No dependency/component/save-format
  change. Fixed tick, speed/CCD-substep bounds and earlier APIs remain intact.

## Executed validation

- **1,073 locked workspace Rust tests pass**, including **12 new** cases. Four
  moving shapes/both directions, fixed/full/moving CCD tiers, masks, solid-impact
  clipping, ordinary overlap deduplication, multi-collider/source-pair deduplication,
  repeat/removal/teleport cleanup, stable source ordering and exit/enter/exit
  boundary continuity covered. Sensor passage preserves actual velocity.
- Actual root queries and attached scripts on both bodies receive the complete
  crossing in the same fixed tick, before Update. Masked/shielded probes receive
  none. The course has exactly equal final poses/results at **30/60/144 render Hz**.
- Completed-crossing JSON save/restore preserves counts with no delivered-event
  replay on continuation. Source breakpoints between enter and exit suspend each
  actor, then resume the original callback queue without a second physics step;
  root tick and all event counts remain exact. This is scoped runtime evidence,
  separate from the deferred source-widget/general physics-pose gates.
- `just check`, **55 Python checks**, strict default/fonts-only WASM Clippy,
  native/default/fonts-only builds pass. All builds finish before serial GUI tests.
- Prior v22 and matched physics-disabled v23 SDKs both reject the project before
  output publication. Receipts: `target/a08-sensors-rejections/run-*/results.json`.
- New real Editor replay passes first complete run: actual sensor Mask edit,
  one Undo/exact Redo, exclusion affects runtime proof, mask survives restart,
  restored mask delivers callbacks/query counts, actual F5 save and F9 load,
  continued root frame with exact saved counters and no event replay. The live
  marker remains green; Stop/Save and all source bytes remain exact. Receipts/
  screenshots: `target/a08-sensors-editor/`; log `target/a08-sensors-os.log`.
- Previous CCD editor/history/restart replay passes. Eight relocated native/
  browser exports pass: swept_sensors_2d, ccd_2d, platforms_2d and advanced_animation.
  New proof bounds `[144,14,176,46]`, 950 green pixels; mixed-texture fade/tree
  assertions remain selected. Logs `target/a08-sensors-{native,browser}-exports.log`;
  receipts/screenshots `target/a08-sensors-exports/`.
- Broad browser physics regression passes with matched minimal-runtime branch
  selected: contacts/filtering/sensors/rays, tiles, kinematics, all three joint
  types, checkpoint velocity/load/start-once, restored colliders and cross-scene
  cleanup/load. Both exporter/browser refuse the physics-disabled runtime.
  Evidence `target/a08-sensors-physics-browser/`; log
  `target/a08-sensors-browser-regression.log`. Replay/packaging syntax and CI YAML
  pass. Existing deferred assertions were not weakened.
- Final pre-commit `just check` and whitespace checks pass. All **517** local
  README/docs links resolve; receipt `target/a08-sensors-doclinks.json`.

## Remaining scope

This verifies completed trigger crossings and script state, not a full Rapier
solver snapshot or exact general dynamic continuation. Physical-device timing,
broader obstacle-course/save-load acceptance, angular carrying and crushing/damage
remain open. A02/A03/A04 and browser sprite-stress deferrals retain their existing
assertions and bounded-attempt status. A09 is not started; G2D still gates 3D.

Reproduce with the [guide commands](../SWEPT_SENSORS_2D.md#saving-and-limits).
