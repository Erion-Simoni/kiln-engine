# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 authored full CCD and high-speed
course, 2026-12-07, following 75b133f. User requested continuation. ADR-0129 records
this batch. A08 remains PARTIAL; earlier gates remain partial/deferred. G2D still
gates full 3D. Maximum three focused attempts per blocker.

## Done

- Saved RigidBody2D.ccd_enabled boolean and Physics Full CCD (moving bodies)
  checkbox, through existing SetPhysics/history. Omitted fields default true for
  old manifests and logical saves, preserving the previous enabled policy.
- Documented/tested Rapier 0.36.1 tiers: fast dynamic bodies sweep fixed geometry
  automatically; true also sweeps kinematic/ordinary dynamic targets. Two full-CCD
  dynamic bodies do not sweep each other. Set ordinary dynamic targets false.
  Masks/sensors retain nonblocking behavior. The checkbox is not a global CCD off.
- Live changes update the existing solver body without replacing handles, velocity,
  contact transitions or joints. Inspector authoring stays disabled during Play.
- Explicit dynamic linear-speed bound 10,000 world units/second fixes Rapier's
  silent default 400-unit clamp. Authored 6,000-unit launches now retain their
  speed; larger values remain bounded. One fixed 1/60 step and one CCD substep;
  angular-speed and gameplay catch-up limits unchanged.
- Saved samples/ccd_2d: circle/capsule/polygon full-CCD projectiles stop against
  a two-unit moving Kinematic barrier; ordinary comparison crosses. Marker requires
  real impacts/contacts and comparison crossing. Shared catalog appends case 24,
  retaining prior order/assertions. Portable example, guide, CI replay/artifacts added.
- Runtime contract v22. Matching native editor/player/CLI and default browser SDK
  rebuilt. Old v21 SDK: target/a08-prior-web-runtime-v21/. Matched fonts-only v22:
  target/a08-ccd-no-physics-runtime/. Default raw WASM restored after opt-out build.
  No dependencies/game-save version change. Previous controller authoring, jumps,
  translating supports, one-way policy and controller-state v1 migration retained.

## Executed validation

- 1,061 locked full-workspace Rust tests pass, including 10 new cases. Four shape
  types/both directions, automatic fixed/moving/bullet-pair tiers, sensors/masks,
  real contact generation, preserved authored speeds and explicit upper clamp,
  live handles/contact/velocity/joint preservation, one-command history/disk
  reopen and current/legacy logical-save flag compatibility covered.
- Saved high-speed course has exactly equal final poses at 30/60/144 render Hz
  through the fixed clock. These are functional checks, not hardware timing claims.
- 55 Python checks, just check, strict default/fonts-only WASM Clippy, native and
  default/fonts-only SDK builds pass. New replay/packaging syntax and CI YAML pass.
  All builds completed before serial GUI replays began.
  Final pre-commit quality/whitespace passes; all 502 local README/docs links resolve.
- New real Editor replay passes first full run: checkbox changes only CCD flag,
  one Undo/exact Redo, off-state misses barrier/proof, false survives restart,
  re-enable gives actual circle/capsule/polygon contacts and ordinary crossing,
  exact Stop/Save authored data and unchanged source bytes. Previous controller
  authoring/create/input/restart replay also passes with v22 and the new control.
- Eight relocated native/browser exports pass: ccd_2d, platforms_2d,
  character_course and advanced_animation. Expected bounds/proof pixels and
  animation mixed-texture fade/tree assertions retained.
- Broad browser physics regression passes with matched minimal-runtime branch
  selected: gravity/contacts/filtering/sensors/rays, tiles/kinematics/three joint
  types, checkpoint velocity/load/start-once, restored colliders, scene cleanup and
  cross-scene load. Both exporter/browser reject physics-disabled runtime. Separate
  v21 and matched no-physics v22 CLI checks reject before output publication.
- Logs: target/a08-ccd-*.log. UI receipts/screenshots/project: a08-ccd-editor/;
  exports: a08-ccd-exports/; broad browser: a08-ccd-physics-browser/;
  boundary checks: a08-ccd-rejections/run-*/ (all under target/).
  Guide: CONTINUOUS_COLLISION_2D.md; evidence: evidence/A08_CCD.md.

## Open / deferred

- A08: complete authored obstacle-course/save-load/hardware/performance acceptance.
  Saved CCD-flag compatibility does not preserve Rapier warm-start/contact caches
  or prove exact general dynamic continuation. Repeated ricochets/arbitrary angular
  speeds need separate checks. Teleports and this engine's sensor-event bridge are
  not swept; character movement retains its separate shape casts.
- Platform carry supports translation; angular carrying/crushing remains open.
  One-way planes target horizontal character surfaces, not global body behavior.
- A07 full OS authoring/reimport, external rig import and hardware/performance
  acceptance remain open. A05/A06 gaps remain.
- A04 source widget gate exhausted three attempts; older general saved-physics
  divergence remains. A03 identity/override/crash-transaction and A02 combined
  Inspector gates remain deferred; do not retry in the next feature batch.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed; assertions and strict first-failure CI behavior are unchanged.
- Preserve APIs, samples/history, SDKs, caches, recovery and saves. Use matching v22
  tools/SDK. Older v20/v19/v18 and v21 opt-out fixtures remain in target/.
  Controllers assume stationary ancestors and one movement owner per body.

## Next

Continue independent A08 course/acceptance work, finishing feasible features/checks
and skipping documented blockers after bounded attempts. Do not start A09 unasked;
G2D still gates integrated 3D work. Branch was 0 behind/2 ahead of master before
this checkpoint; origin/master remained 11ea08d when fetched.
