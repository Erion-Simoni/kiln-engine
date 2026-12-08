# A08 authored CCD and high-speed collision course — 2026-12-07

Branch `fix/a01-ci-baseline`, following `75b133f`, under ADR-0129. A08 remains
PARTIAL. Older deferred gates and full course/hardware acceptance remain open.

## Implemented

- Saved `RigidBody2D.ccd_enabled` and **Full CCD (moving bodies)** Inspector checkbox.
  Missing fields default true, preserving the previous always-enabled policy.
  Existing Physics component commands provide one-toggle Undo/Redo and persistence.
- Actual Rapier 0.36.1 tier semantics are documented and tested: fast dynamic
  bodies automatically sweep fixed geometry. Full CCD also sweeps kinematic and
  ordinary dynamic targets; two full-CCD dynamic bodies do not sweep each other.
  Use false for ordinary dynamic targets. Sensor/mask rules retain their behavior.
- Live flag changes update the solver body in place, preserving body handles,
  active contact transitions, velocity and joint identity/association.
- Fixed 1/60 tick, one bounded CCD substep and explicit 10,000-unit/second dynamic
  linear-speed limit. The latter fixes Rapier's prior silent 400-unit speed cap,
  allowing authored 6,000-unit launches to run at their intended speed. Larger
  speeds remain bounded. Angular-speed policy is unchanged.
- Saved `samples/ccd_2d` fires a circle, capsule and convex polygon at a two-unit
  Kinematic barrier moving vertically. Full CCD stops them and produces actual
  contacts; an ordinary comparison crosses before stopping. The proof marker
  requires those observations. Shared export catalog appends case 24 without
  changing earlier assertions/order. Portable example and CI replay/artifacts added.
- Runtime contract **v22**. Native editor/player/CLI and matching default browser
  SDK rebuilt. Old v21 SDK retained at `target/a08-prior-web-runtime-v21/`;
  matched fonts-only v22 SDK at `target/a08-ccd-no-physics-runtime/`. Default WASM
  build restored after the opt-out fixture. No dependency or game-save version
  change. Legacy manifests and logical saves deserialize the missing flag true.

## Executed validation

- **1,061 locked workspace Rust tests pass**, including **10 new** cases. Cover
  both-direction thin-barrier sweeps with four shape types; ordinary comparisons;
  actual contacts; fixed/moving/full-CCD pair tiers; sensors and masks; authored
  speed preservation and the explicit upper clamp; live body/contact/joint
  preservation; project history/reopen and current/legacy saved flag restoration.
- Checked-in course passes at **30/60/144 render Hz** with exactly equal final
  positions through the shared fixed clock. These are functional rate checks,
  without a physical-device timing or simulation-spike claim.
- `just check`, **55 Python checks**, strict default and fonts-only WASM Clippy,
  native/default/fonts-only builds, replay/packaging syntax and CI YAML pass.
  All builds completed before serial GUI runs began.
- Actual Editor replay passes on its first complete run: checkbox changes only
  the flag, one Undo/exact Redo, off-state runtime fails the course as intended,
  Stop/Save retains authored poses, false survives restart, re-enable produces
  all required impacts/contacts, ordinary comparison still crosses, original
  source bytes remain unchanged. Receipts/screenshots under
  `target/a08-ccd-editor/`; log `target/a08-ccd-os.log`.
- Prepared v21 and matched physics-disabled v22 SDKs both reject the CCD project
  before output publication. Receipts under `target/a08-ccd-rejections/run-*/`.
- Previous real controller-authoring replay passes with v22 and the additional
  Physics control. Eight relocated native/browser exports pass: `ccd_2d`,
  `platforms_2d`, `character_course` and `advanced_animation`. CCD's proof retains
  bounds `[144,14,176,46]` and 950 green pixels; animation fade/tree assertions
  remain selected. Logs `target/a08-ccd-{native,browser}-exports.log`; receipts
  under `target/a08-ccd-exports/`.
- Broad browser physics regression passes with its matched minimal-runtime branch
  selected: contacts/filtering/sensors/raycasts, tile collisions, kinematics,
  distance/revolute/prismatic joints, checkpoint velocity/load/start-once,
  restored colliders and cross-scene replacement. Both exporter and browser refuse
  the matched physics-disabled runtime. Evidence `target/a08-ccd-physics-browser/`;
  log `target/a08-ccd-browser-regression.log`. This retains the regression's scoped
  assertions and does not close the separate deferred general physics-pose gate.
- Final pre-commit `just check` and whitespace checks pass; all **502** local
  README/docs links resolve. No existing deferred assertion was weakened.

## Scope

CCD does not make teleports or this engine's sensor-event bridge swept. Character
motion retains its separate shape-cast solver. The high-speed course uses straight
launches and zero restitution; repeated ricochets/arbitrary angular motion need
separate validation. Saved flag compatibility does not serialize Rapier's solver
warm-start/contact caches or prove exact general dynamic continuation.

Full obstacle-course/save-load/hardware/performance acceptance, angular carrying
and crushing/damage remain open. Earlier A02/A03/A04 and browser sprite-stress
deferrals remain unchanged. A09 is not started; G2D still gates full 3D.

See [authoring guide](../CONTINUOUS_COLLISION_2D.md) for commands and target tiers.
