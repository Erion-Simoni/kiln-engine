# A08 capsule and convex polygon checkpoint — 2026-11-30

Branch `fix/a01-ci-baseline`, after `b2ecb25`. The user requested more planned
features, so this session advances to A08 under ADR-0123. Earlier gates remain
partial/deferred; no G2D or complete A08 acceptance is claimed.

## Implemented

- Persistent vertical capsules (round caps plus an editable straight half-segment)
  and 3..16-point strict convex polygons, accepting either winding. Polygons use
  bounded Copy storage and serialize plain point arrays, preserving the existing
  Copy component/transaction API. Invalid, concave, crossing, duplicate, collinear
  and nonfinite vertices reject; polygon coordinates are bounded to +/-1,000,000.
- Inspector shape selection, radius/height and vertex editing/add/remove. Re-selecting
  the current shape retains dimensions. Controls wrap in the narrow Inspector.
  Scene View outlines share the exact runtime scaling convention: capsule radius
  uses max absolute axis, segment uses absolute Y, polygons use signed XY scaling.
- Real Rapier geometry for contacts, sensors, masks and ray/overlap queries. Scale
  overflow/singular input rejects before simulation. Body creation now follows
  successful hull construction, preventing failed hull creation from leaking bodies.
- `samples/collider_shapes` checks actual geometry rather than bounding boxes and
  a dynamic capsule landing on a solid. Added it to the shared native/browser
  catalog (20 scenarios), portable example configuration and authoring CI. Added
  A07/A08 native/browser result/log/image paths to artifact collection.
- Runtime contract **v18** for new shape variants; matching native tools and default
  browser SDK rebuilt. Previous v17 SDK preserved at
  `target/a08-prior-web-runtime-v17/`.

## Executed validation

- **989 Rust tests** pass in the final locked full-workspace run, including 13 new
  core/runtime/editor regressions. Coverage includes winding/rejection/serialization,
  actual rounded/triangle corner exclusion, scaled/rotated/mirrored queries,
  zero-height capsules, real capsule-to-convex-polygon solid contacts, sensor
  enter/exit/removal, live shape rebuild and overflow cleanup, logical save/load,
  Inspector input, component undo/redo and project disk reopen.
- **55 Python tests** pass. `just check`, strict default/opt-out WASM Clippy and
  native editor/CLI/player/default browser builds pass.
- Real native Inspector replay passes on its first run: radius edit, capsule to
  polygon, vertex insertion, exact Undo/Redo, source/other entities unchanged and
  exact project equality after normal close/restart. Screenshots include actual
  capsule/polygon outlines in Scene View. The initial interactive probe established
  widget coordinates; the committed replay repeats and asserts the workflow.
- Four relocated pixel replays pass: new collider sample and advanced-animation
  regression, each native/browser. New sample renders 950 green marker pixels
  with exact bounds `[144,14,176,46]` only after capsule/polygon queries and contact
  checks succeed. Advanced animation retains intermediate fade/tree texture mixes.
- Existing browser physics replay passes: contacts/filter/sensors/queries, tile
  collisions, kinematic body, distance/hinge/slider joints, checkpoint/reload with
  velocity/Start count, scene clearing and cross-scene restoration.
- Selected v17 SDK rejects before any output is published. A separately prepared
  matching v18 SDK with fonts/audio/gamepad but physics disabled also rejects the
  new sample with an explicit physics-support error and no output. This separate
  CLI capability check supplements the browser physics replay, whose optional
  minimal-SDK branch was not selected.

The first sample test exposed a fixture mistake: the polygon was marked as a
sensor while its ray check intentionally excluded sensors. Corrected the sample's
sensor flag; dedicated sensor tests retain sensor coverage. No engine assertions,
timeouts or release gates were weakened.

Local generated evidence:

- `target/a08-shapes-{core,runtime,editor,quality-final,tools,web-build,workspace-final,
  python,wasm,wasm-optout,precommit}.log`.
- `target/a08-collider-authoring/{result.json,editor/,reopened/}` and
  `target/a08-shapes-widgets.log`.
- `target/a08-shapes-exports/` and `target/a08-shapes-{native,browser}.log`.
- `target/a08-shapes-browser-physics/result.json` and driver log.
- `target/a08-v17-rejection.{json,log}` and
  `target/a08-no-physics-rejection.{json,log}`.

## Remaining A08 work

Scene View shape handles, controller slopes/stairs/moving/one-way platforms,
coyote time/jump buffering/wall checks and full obstacle-course/rate/save-load
acceptance remain open. Existing saved-physics pose divergence remains deferred.
Runtime geometry save/load checks do not certify bit-identical future simulation.
Execution uses Linux Xvfb/software graphics and Chromium/SwiftShader. Windows,
physical hardware/performance, broader release acceptance and prior A02/A03/A04
and browser stress screenshot deferrals remain open. Portable example configuration
is updated; this checkpoint does not claim a freshly certified release bundle.

Final pre-commit `just check`, Python discovery (55), Python syntax, CI YAML
parsing and whitespace checks pass. All 435 local documentation links resolve.
