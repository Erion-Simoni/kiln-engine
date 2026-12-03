# A08 kinematic character movement — 2026-12-03

Branch `fix/a01-ci-baseline`, following `62e91b4`, under ADR-0125. PR #26 had merged
all five preceding feature/fix commits into master. Fast-forwarded this branch to
the same merge record and pushed it before continuing A08; no source conflict or
history rewrite was involved. A08 and earlier release gates remain partial.

## Implemented

- `move_character` (stable host ID 143): collision-constrained world displacement
  for a solid Kinematic Physics body, with maximum slope, stair height and ground
  snap arguments. Returns grounded/left/right/ceiling/sliding flags and actual XY
  displacement. Both collision masks apply; self and sensors are excluded.
- Real scaled/rotated circle/rectangle/capsule/polygon geometry. Bounded slide
  casts use an unsigned floor-normal threshold, with symmetric slopes and stairs.
  Stepping checks overhead/horizontal clearance, walkable landing and non-dynamic
  support. Ground snap cannot cancel an upward jump. Dynamic obstacles receive no
  controller impulse. Stationary penetration recovery reuses Rapier's controller.
- Queries stay outside world mutation until callback success. Position publication
  converts world coordinates through parent TRS/nested offsets and refuses changed
  starts. One request per body per callback; one movement owner per body. Zeroing
  velocity after commit prevents an idle/blocked request from inheriting last
  tick's inferred kinematic velocity. Invalid arguments fail without publication;
  unsupported/ambiguous/missing targets return false.
- Saved `samples/character_course` verifies stairs, a convex ramp, sensor/mask
  passage and final grounded wall contact. Shared catalog now has **21 scenarios**,
  retaining previous order/assertions. Portable packaging includes the example.
  Real Editor Play/save/restart replay added to CI with receipt/screenshot paths.
- Runtime contract **v19** for the new host call; native tools and default browser
  SDK rebuilt. Prior v18 SDK archived at `target/a08-prior-web-runtime-v18/`.
  Matched fonts-only v19 SDK at `target/a08-character-no-physics-runtime/` supports
  capability-rejection coverage. No new dependency, component or game-save format.

## Executed validation

- **1,015 locked Rust workspace tests** pass, including **14 new** controller cases.
  A separate no-physics unit test verifies false/no queued command. Coverage includes
  high-speed wall stopping, both masks, sensors/self exclusion, left/right walls,
  ceilings, all four shapes, mirrored walkable/steep ramps and stairs, disabled/
  tall stairs, low ceilings, dynamic obstacles, snap/jump/large-drop behavior,
  invalid/ambiguous targets, parent/offset conversion, callback failure, duplicate
  requests, stale starts and inferred-velocity cleanup.
- Saved course executes through the shared fixed clock at **30, 60 and 144 render
  Hz**, with exactly equal end positions and all actual course flags asserted.
- **55 Python checks**, `just check`, strict default/opt-out WASM Clippy, native
  editor/CLI/player and default/fonts-only browser runtime builds pass.
  Final pre-commit quality/whitespace, CI YAML and Python syntax pass; all 450
  local documentation links resolve. Default WASM build restored after opt-out SDK.
- Real Editor Play replay passes first run: original red marker, full course green,
  manifest unchanged during Play, authored poses restored on Stop, unchanged scripts
  and exact Save/normal-close/restart. Existing collider-handle replay also passes.
- Six relocated native/browser exports pass for character_course, collider_shapes
  and advanced_animation, preserving real contact/query and mixed-texture regression
  assertions. Character marker has exact bounds `[144,14,176,46]`.
- Old v18 SDK and matched v19 physics-disabled SDK both reject the new course with
  the expected incompatibility/capability reason before publishing any output.
- Existing broad browser physics replay passes: contacts/filter/sensors/queries,
  tile collisions, kinematic movement, distance/hinge/slider joints, checkpoint/
  reload with velocity and Start count, scene clearing and cross-scene restoration.
  Its optional minimal-SDK branch was not selected; separate v19 rejection above
  covers the CLI capability boundary.

The mirrored ramp test exposed Rapier 0.36.1's signed 2D slope-angle comparison.
The final bounded slide/step wrapper fixes that behavior without vendoring or
changing the dependency. Initial fixture corrections supplied complete Physics
fields, initialized test sessions through the real scene loader and preserved
catalog order. No assertions, timeouts or deferred gates were weakened.

Local generated evidence:

- `target/a08-character-{tests,optout-tests,quality,workspace,python,wasm,wasm-optout,
  tools,web-build,bindings,web-prepare,no-physics-build,no-physics-prepare}.log`.
- `target/a08-character-editor/{result.json,editor/,reopened/}` and editor driver log.
- `target/a08-collider-handles/` and `target/a08-character-handle-regression.log`.
- `target/a08-character-exports/` and `target/a08-character-{native,browser}.log`.
- `target/a08-character-rejections.json` identifies exact rejection logs/receipts.
- `target/a08-character-physics-browser/{result.json,...}` and driver log.

Linux Xvfb/software graphics and browser software rendering do not establish other
OS/device/performance acceptance. Platform carrying/one-way passage, coyote/jump
buffering, dedicated controller Inspector controls, full course/save-load acceptance
and known saved-physics pose divergence remain open. G2D has not passed.
