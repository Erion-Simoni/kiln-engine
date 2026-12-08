# A08 combined physics course — 2026-12-08

Branch `fix/a01-ci-baseline`, following `0f6e55c`, under ADR-0133. A08 remains
PARTIAL; this is a bounded combined-course checkpoint using existing v25 tools.

## Implemented

- Extended **platforms_2d** rather than copy its controllers into another example.
  First nine entity IDs/order, input/settings and original horizontal carry,
  lift/drop and one-way jump/landing/drop proofs remain intact.
- Added an isolated masked capsule probe that climbs a four-unit stair and
  walkable slope. A cyan sensor around the carried orange rider is removed at
  tick 200 while overlap is active. The rider callback and root event query must
  each see exactly one enter and one exit. Overlap/ray queries prove geometry,
  filtering and removal. The rider adds trigger bit 8 to Mask 6, yielding 14;
  other platformer masks/settings remain intact.
- Added an isolated contactless dynamic slider with an authored Prismatic joint,
  motor speed 12, force 10000 and enabled 0..30 limits. It must move and remain
  bounded. Zero motor speed fails proof. Separate layers prevent these probes
  from altering the existing player course.
- Marker is blue during the active checkpoint and green after tick 240 only
  when every original/new proof passes. F5/F9 can continue through removal and
  after completion. All uses existing components/APIs; no engine schema, runtime
  contract, dependency or solver-cache serialization change. Native tools built;
  matching validated physics-enabled browser SDK v25 reused.
- Actual joint editor and browser replay tests, CI steps/artifacts and guide
  added. The native replay emits a catalog pointing to its exact saved project;
  no fixture replacement is used for those exports. Shared catalog retains its
  27 cases and prior assertion flags.

## Executed validation

- **1,099 locked full-workspace Rust tests pass**, including **four new** cases.
  Combined course agrees exactly at **30/60/144 render Hz**. Saves at ticks
  **100/200/260** continue matching scene identities/positions within **0.005
  units** through completion. Active contact history and exact callback/query
  counts survive loading inside, before removal and after completion.
- Negative runs with a stopped motor, excluded sensor or over-height stair
  refuse the live proof. A low-level runtime check reverses the joint motor,
  tightens limits, removes/recreates an endpoint collider and removes/recreates
  the joint component; exactly one intended constraint is retained and the
  surviving body handle/generation stays unchanged.
- `just check`, **55 Python tests** and native editor/CLI/player build pass.
  Builds/checks completed before serial GUI replays. Logs:
  `target/a08-course-{regressions,check,workspace,build,python}.log`.
- Actual Inspector replay passes on its first full run: pending multi-field
  joint draft is not published by project Save; Cancel discards it; Apply
  publishes motor speed/upper limit together; one Undo/exact Redo; restart
  preserves both disabled settings. Stationary gate cannot pass live proof.
  Restoring 12/30 produces all course proofs. Actual F5/F9 inside retains one
  enter, removal produces one exit, and completed load replays neither event.
  Authored poses/source bytes survive Stop/Save. Receipt/snapshots/screenshots:
  `target/a08-course-editor/`; log `target/a08-course-native.log`.
- Chromium/SwiftShader passes actual F5/F9 from a relocated nested-route export
  with authoring source unavailable. Loading during the blue overlap preserves
  one enter; later removal emits one exit; completed load preserves every course
  flag, constrained gate and removal without replay. No page errors. Receipt/
  snapshots/screenshots: `target/a08-course-browser-live/`; log
  `target/a08-course-browser-live.log`.
- Previous actual platform jump-through/held landing/Down-drop and controller
  draft/starter/history/restart replays both pass with the expanded example.
  Logs: `target/a08-course-{platform,controller}-regression.log`; receipts:
  `target/a08-platforms-editor/`, `target/a08-course-controller/`.
- The exact editor-saved project's native and browser exports pass without
  replacing its manifest/source. Both retain proof bounds `[144,14,176,46]` and
  **950 green pixels**. Catalog: `target/a08-course-editor/export-catalog.json`;
  receipts: `target/a08-course-authored-{native,browser}/`; logs:
  `target/a08-course-authored-{native,browser}.log`.
- Eight shared-catalog native/browser exports also pass: platforms_2d,
  contact_save_2d, rotating_platforms_2d and advanced_animation. Existing bounds,
  green-pixel and fade/tree mixed-texture assertions remain selected. With the
  exact authored project above, **ten exports pass**. Logs:
  `target/a08-course-{native,browser}-exports.log`; receipts/screenshots:
  `target/a08-course-exports/`.
- Final pre-commit `just check`, 55 Python tests, native replay/browser syntax,
  CI YAML and whitespace checks pass. All **554** local README/docs links resolve;
  receipt `target/a08-course-doclinks.json`. Logs:
  `target/a08-course-final-{check,python}.log`.

## Scope

This is the combined example's kinematic actors and isolated contactless slider,
with an explicit tolerance. It does not serialize warm-start/contact caches,
establish exact general dynamic continuation, or close the older deferred
physics-pose gate. Original complete hardware/performance acceptance remains
open. Previous A02/A03/A04 and browser sprite-stress deferrals retain their
assertions and bounded-attempt status. A09 is not started; G2D still gates 3D.

See [combined-course guide](../PHYSICS_COURSE_2D.md).
