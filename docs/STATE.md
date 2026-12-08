# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 swept sensor callbacks,
2026-12-08, following f149231. User requested continuation. ADR-0130 records this
batch. A08 remains PARTIAL; earlier gates remain partial/deferred. G2D still gates
full 3D. Maximum three focused attempts per blocker.

## Done

- Bridge transient Rapier CCD sensor Started/Stopped reports into the existing
  collision query and attached enter/exit callbacks. Authored sensors subscribe to
  collision reporting. A fast body crossing a thin sensor entirely in one fixed
  tick now reports enter then exit, on both bodies before their Update callbacks.
- Deduplicate by sorted stable source-ID pair, merging with ordinary overlap
  transitions. An older overlap exit stays before a fresh crossing's enter/exit.
  Different pairs sort by source ID; geometric hit-time order is not promised.
  Multiple collider hits do not duplicate the entity-pair crossing.
- Per-step transient collection, consumed during synchronization; no cross-tick
  history or save payload. Masks/CCD target tiers/solid impact clipping apply;
  sensors remain nonblocking. Teleports and the character position owner infer
  no trigger path. Existing ordinary overlap behavior is retained.
- Saved samples/swept_sensors_2d: circle/capsule/polygon crossings, root query and
  actor/sensor callbacks, masked and shielded comparisons. Marker is live and
  returns red if counts/order fail. Shared catalog appends case 25 with previous
  order/assertions retained. Portable example, guide, CI replay/artifacts added.
- Runtime contract v23. Matching native editor/player/CLI and default browser SDK
  rebuilt. Prior v22 SDK: target/a08-prior-web-runtime-v22/. Matched fonts-only v23:
  target/a08-sensors-no-physics-runtime/. Default raw WASM restored after fixture.
  No dependency/component/save-format change. Earlier 10,000-unit speed bound,
  one CCD substep, controller authoring/jumps/support/one-way APIs remain intact.

## Executed validation

- 1,073 locked full-workspace Rust tests pass, including 12 new cases. Four moving
  shapes/both directions, fixed/full/moving CCD tiers, masks/solid clipping,
  ordinary overlaps/multi-collider deduplication, repeated crossings/removal/
  teleports, stable source ordering and exit/enter/exit boundary continuity covered.
  Sensor passage preserves velocity and neither blocks nor repeats on the next tick.
- Root query and callbacks on both bodies see the complete crossing in that same
  tick before Update. Masked/shielded probes receive none. Saved course final poses
  and results are exactly equal at 30/60/144 render Hz through the fixed clock.
- Completed-crossing JSON save/restore retains exact event counters without replay.
  Source stops between enter and exit resume the pending callbacks without another
  physics step; root frame and event counts remain exact. These checks are separate
  from deferred source-widget and general dynamic-physics-pose gates.
- 55 Python checks, just check, strict default/fonts-only WASM Clippy, native and
  default/fonts-only SDK builds pass. Replay/packaging syntax and CI YAML pass.
  All builds completed before serial GUI replays began.
  Final pre-commit quality/whitespace passes; all 517 local README/docs links resolve.
- Actual Editor replay passes first full run: mask widgets, one Undo/exact Redo,
  excluded trigger stays red, mask survives restart, restored mask passes actual
  callbacks/root query, F5/F9 game save/load continues with exact stored counters
  and no completed-event replay. Live marker stays green; Stop/Save authored poses
  and original source bytes remain exact. Previous CCD editor/restart replay passes.
- Eight relocated native/browser exports pass: swept_sensors_2d, ccd_2d,
  platforms_2d and advanced_animation. Proof bounds/pixels and fade/tree mix
  assertions remain selected. Broad browser physics regression passes, including
  matched minimal-runtime branch, contacts/masks/sensors/rays, tiles/kinematics/
  three joint types, checkpoint load/velocity/start-once and cross-scene cleanup.
- Prior v22 and matched no-physics v23 SDKs reject before output publication;
  matched minimal browser runtime refuses the physics project as well.
- Logs: target/a08-sensors-*.log. UI receipts/screenshots/project: a08-sensors-editor/;
  exports: a08-sensors-exports/; broad browser: a08-sensors-physics-browser/;
  boundary receipts: a08-sensors-rejections/run-*/ (all under target/).
  Guide: SWEPT_SENSORS_2D.md; evidence: evidence/A08_SWEPT_SENSORS.md.

## Open / deferred

- A08: complete authored obstacle-course/general dynamic save-load/hardware/
  performance acceptance. Completed trigger continuation does not serialize
  Rapier warm-start/contact caches or prove exact general dynamic continuation.
  Repeated ricochets/arbitrary angular speeds need separate checks.
- Platform carry supports translation; angular carrying/crushing remains open.
  One-way planes target horizontal character surfaces, not global body behavior.
  Swept trigger paths follow dynamic CCD tiers, not teleports/character commits.
- A07 full OS authoring/reimport, external rig import and hardware/performance
  acceptance remain open. A05/A06 gaps remain.
- A04 source widget gate exhausted three attempts; older general saved-physics
  divergence remains. A03 identity/override/crash-transaction and A02 combined
  Inspector gates remain deferred; do not retry in the next feature batch.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed; assertions and strict first-failure CI behavior are unchanged.
- Preserve APIs, samples/history, SDKs, caches, recovery and saves. Use matching v23
  tools/SDK. Older SDKs and opt-out fixtures remain in target/. Controllers assume
  stationary ancestors and one movement owner per body.

## Next

Continue independent A08 course/acceptance work, finishing feasible features/checks
and skipping documented blockers after bounded attempts. Do not start A09 unasked;
G2D still gates integrated 3D work. Branch was 0 behind/3 ahead of master before
this checkpoint; origin/master remained 11ea08d when fetched.
