# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 scripted kinematic character
movement, 2026-12-03, following 62e91b4. User requested continuation. ADR-0125 records
this batch. A08 remains PARTIAL; earlier gates remain partial/deferred. Full 3D
remains behind G2D. Maximum three focused attempts per blocker.

## Done

- Remote master had merged the five prior changes through PR #26. Fast-forwarded
  fix/a01-ci-baseline from b076148 to 62e91b4 and pushed, resolving divergence
  without a source change or history rewrite, then continued A08.
- New stable move_character host API (ID 143) for solid Kinematic Physics bodies:
  actual scaled/rotated circle/rectangle/capsule/polygon casts; symmetric slope
  limits, clearance-checked stairs, downward snap and ground/wall/ceiling/sliding
  flags. Both masks apply; self/sensors excluded; dynamic obstacles receive no
  controller impulse and cannot become autosteps. Slide work is bounded to 20 casts.
- Queries are read-only until callback success. World-space commands convert back
  through parent TRS/nested offsets; changed starts refuse stale publication.
  One request per body per callback, one movement owner per body. Clear velocity
  on commit to prevent inferred kinematic drift after an idle/blocked request.
- Added saved character_course with two stairs, a real convex ramp, sensor/mask
  passage and final grounded wall hit. Shared catalog now has 21 scenarios in
  preserved order. Portable packaging includes examples/character_course.
- Added actual Editor Play/save/restart replay to CI with evidence artifacts.
  Guide CHARACTER_MOVEMENT_2D.md, active plan/progress/navigation and evidence/
  A08_CHARACTER_MOVEMENT.md updated. Shape handles/collider/animation work retained.
- Runtime contract bumped to v19 for the host call. Native tools/default web SDK
  rebuilt. Prior v18 SDK archived at target/a08-prior-web-runtime-v18/. Matched
  fonts-only v19 SDK at target/a08-character-no-physics-runtime/. No new dependency,
  component/project or game-save format change. Default WASM build restored after
  the capability fixture, so subsequent bindings builds use physics again.

## Executed validation

- 1,015 locked full-workspace Rust tests pass, including 14 new controller tests.
  Separate physics-disabled refusal unit passes. 55 Python tests, just check,
  default/opt-out strict WASM Clippy and native/default/opt-out SDK builds pass.
- Saved course runs through the fixed clock at 30, 60 and 144 render Hz with
  exactly identical final positions and all real traversal flags asserted.
  Mirrored slopes/stairs, fast thin-wall casts, snap/jump, low ceilings, dynamic
  obstacles, all shapes, masks/sensors, invalid/ambiguous targets, parent/offset
  conversion, callback failure, duplicate/stale commands and idle drift covered.
- Actual Editor Play replay passed first run: course completes, no manifest pose
  publication during Play, Stop restores authored geometry, script bytes unchanged,
  exact normal-close/restart. Existing collider-handle replay passes unchanged.
- Six relocated exports pass: character_course, collider_shapes and
  advanced_animation, each native/browser. Course/collider marker exact bounds
  [144,14,176,46]; intermediate fade/tree texture mixes remain verified.
- Old v18 SDK and matched v19 physics-disabled SDK each reject new-course export
  before publishing output. CI YAML/Python replay syntax pass. Logs/receipts under
  target/a08-character-*.log, target/a08-character-editor/,
  target/a08-character-exports/ and target/a08-character-rejections.json.
- Broad browser physics/query/sensor/tile/joint/checkpoint/scene regression passes
  with v19 (optional minimal branch unselected; separate CLI capability check above).
  Final just check, whitespace, CI YAML/Python syntax pass; all 450 local
  documentation links resolve.
- Mirrored testing exposed Rapier's signed 2D slope comparison; final cast loop
  enforces the unsigned threshold without changing/vendoring the dependency.
  Fixture corrections initialized real scene sessions, supplied full Physics
  fields and preserved catalog order. No gate/assertion/timeout weakened.

## Open / deferred

- A08 next: platform carrying/one-way passage, coyote time/jump buffering,
  dedicated controller Inspector controls and full authored obstacle-course/
  save-load/hardware acceptance. Movement assumes stationary ancestors and one
  movement owner; do not mix position/velocity/tween writers on the same body.
- A07 full OS authoring/reimport, external rig import and hardware/performance
  acceptance remain open. A05/A06 gaps remain.
- A04 source widget gate exhausted three attempts; saved-physics pose divergence
  remains. A03 identity/override/crash-transaction and A02 combined Inspector gates
  remain deferred. Exact future physics replay is not claimed by controller saves.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed. Assertions and strict first-failure CI behavior are unchanged.
- Preserve compatibility APIs, samples/history, SDKs, caches, recovery and saves.
  Use matching v19 tools/SDK; prior v18/v17 SDKs and old v18 no-physics fixture remain.

## Next

Continue A08 platform/jump tools and complete course/save-load acceptance. Finish
independent features/checks and skip documented blockers after bounded attempts.
Do not start A09 unasked. G2D still gates integrated 3D work.
