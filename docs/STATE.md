# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 bounded rotating-platform
carrying, 2026-12-08, following 6e2bfc4. User requested continuation. ADR-0131 records
this batch. A08 remains PARTIAL; earlier gates remain partial/deferred. G2D still
gates full 3D. Maximum three focused attempts per blocker.

## Done

- Solid Kinematic supports now carry upright characters through actual angular/
  translational before/after poses. Reuse carry_platforms and stable support/
  ignored-support IDs. Input/gravity follow carry; jump receives current carry then
  detaches without platform angular momentum. Character orientation stays authored.
- Carry along at most eight arc chords, with relative rotation <=0.25 radians per
  fixed tick and finite motion/radius bounded at 1,000,000 units. Conservative
  sagitta bound <= one quarter of character skin; otherwise exclude carrying.
  Pure translations retain their previous one-sweep path. Existing mover has at
  most 20 cast iterations per invocation; fixed timestep/CCD/catch-up bounds remain.
- Environment obstruction detaches rotating support and ignores it until separation,
  retaining wall/ceiling flags. Translating-platform wall/compression policy is
  unchanged. Slope limits, masks/sensors, removal and failed-callback atomicity apply.
  Rotating one-way surfaces matching the controller's mask remain excluded; retain
  horizontal top-plane convention. Supports continue motion; no crushing/damage.
- Inspector checkbox renamed Carry moving platforms. Saved rotating_platforms_2d
  demonstrates both directions, upright circle/capsule riders, automatic jumping
  and manual arrows/Space. Existing Angular velocity controls author supports.
  Shared catalog appends case 26, preserving prior order/assertions. Portable
  example, guide, CI replay/artifacts added.
- Runtime contract v24. Matching native editor/player/CLI and default browser SDK
  rebuilt. Prior v23 SDK: target/a08-prior-web-runtime-v23/. Matched fonts-only v24:
  target/a08-angular-no-physics-runtime/. Default raw WASM restored after fixture.
  No dependency/component/API/save-format change. Controller state remains version
  2 with version-1 migration. Previous CCD/sensor/controller features remain intact.

## Executed validation

- 1,086 locked full-workspace Rust tests pass, including 13 new cases. Both-direction
  transform agreement, upright circle/capsule support, jump/opt-out/one-way policy,
  ceiling compression, thin obstacle outside the direct endpoint chord, slope
  detachment, removal/mask/sensor changes, callback failure, arc limits and angle
  wrap covered. Prior translating support tests remain selected and pass.
- Saved course has exactly equal final poses/proof flags at 30/60/144 render Hz.
  Mid-rotation course saves continue future proofs within 0.005 position units and
  0.0001 radians. Isolated rotating support continuation uses 0.001 position units,
  with matching logical controller state and version-1 support reacquisition.
  Trigonometric pose reconstruction is not claimed bitwise-identical after restore.
- 55 Python checks, just check, strict default/fonts-only WASM Clippy, native and
  default/fonts-only SDK builds pass. Replay/packaging syntax and CI YAML pass.
  All builds/checks completed before serial GUI replays began.
  Final pre-commit quality/whitespace passes; all 531 local README/docs links resolve.
- Actual Editor replay passes first full run: Angular velocity changes only its
  field, one Undo/exact Redo, zero survives restart and cannot pass angular proof,
  restored 0.1 produces actual carry/jump/detachment proof. Real Space jumps off
  rotor. F5/F9 keeps orange rider grounded on support rotor, advances root frame
  and retains upright characters. Stop/Save and source bytes remain exact. Previous
  controller-authoring/create/input/restart replay passes with the renamed checkbox.
- Eight relocated native/browser exports pass: rotating_platforms_2d, platforms_2d,
  swept_sensors_2d and advanced_animation. Expected proof bounds/pixels and fade/tree
  mix assertions retained. Broad browser physics regression passes, including
  matched minimal-runtime branch, contacts/masks/sensors/rays, tiles/kinematics/
  three joints, checkpoint load/velocity/start-once and cross-scene cleanup.
- Prior v23 and matched no-physics v24 SDKs reject before output publication;
  matched minimal browser runtime refuses the physics project as well.
- Logs: target/a08-angular-*.log. UI receipts/screenshots/project: a08-angular-editor/;
  exports: a08-angular-exports/; broad browser: a08-angular-physics-browser/;
  boundary receipts: a08-angular-rejections/run-*/ (all under target/).
  Guide: ROTATING_PLATFORMS_2D.md; evidence: evidence/A08_ROTATING_PLATFORMS.md.

## Open / deferred

- A08: complete authored obstacle-course/general dynamic save-load/hardware/
  performance acceptance. Rotating kinematic continuation does not serialize
  Rapier warm-start/contact caches or prove exact general dynamic continuation.
- Arbitrary spinning motion, rotating one-way carrying and crushing/damage remain
  open. Character carry queries the completed snapshot, not continuous multi-body
  geometry. One-way planes target horizontal character surfaces. Swept sensor
  paths follow dynamic CCD tiers, not teleports/character position commits.
- A07 full OS authoring/reimport, external rig import and hardware/performance
  acceptance remain open. A05/A06 gaps remain.
- A04 source widget gate exhausted three attempts; older general saved-physics
  divergence remains. A03 identity/override/crash-transaction and A02 combined
  Inspector gates remain deferred; do not retry in the next feature batch.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed; assertions and strict first-failure CI behavior are unchanged.
- Preserve APIs, samples/history, SDKs, caches, recovery and saves. Use matching v24
  tools/SDK. Older SDKs and opt-out fixtures remain in target/. Controllers assume
  stationary ancestors and one movement owner per body.

## Next

Continue independent A08 course/acceptance work, finishing feasible features/checks
and skipping documented blockers after bounded attempts. Do not start A09 unasked;
G2D still gates integrated 3D work. Branch was 0 behind/4 ahead of master before
this checkpoint; origin/master remained 11ea08d when fetched.
