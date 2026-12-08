# A08 bounded rotating-platform carrying — 2026-12-08

Branch `fix/a01-ci-baseline`, following `6e2bfc4`, under ADR-0131. A08 remains
PARTIAL; broader course, dynamic-save and hardware gates remain open.

## Implemented

- Solid rotating Kinematic supports transport upright character centers through
  actual before/after rigid poses. Input/gravity then solve against the current
  snapshot. Existing carry_platforms and support/ignored-support source IDs are
  reused. Jump receives current carry, detaches and inherits no angular momentum.
- At most eight arc chords, at most 0.25 radians per fixed tick, finite motion/
  radius bounded at 1,000,000 units. A conservative sagitta bound must fit within
  one quarter of character collision skin; unsupported motion is excluded from
  carrying. Pure translations retain the previous single-sweep path.
- Each chord uses the existing bounded collision solver. Obstruction detaches and
  ignores a rotating support until separation, preserving environment wall/ceiling
  flags. Translating-platform wall clipping/compression behavior remains intact.
  Slope limits, masks/sensors, removal and callback atomicity remain enforced.
- Rotating one-way surfaces matching the character's one-way mask remain excluded
  from angular carrying; the horizontal-plane convention is retained. Support
  motion continues through obstruction; crushing/damage is outside this feature.
- Inspector label is now **Carry moving platforms**. Saved rotating_platforms_2d
  demonstrates both directions, circle/capsule riders, automatic jump detachment
  and a manual arrows/Space capsule. Existing Angular velocity controls author
  supports. Shared catalog appends case **26**, preserving old assertions/order;
  portable example, guide and CI replay/artifacts added.
- Runtime contract **v24**; matching native editor/player/CLI and default browser
  SDK rebuilt. Prior v23 at `target/a08-prior-web-runtime-v23/`; matched fonts-only
  v24 at `target/a08-angular-no-physics-runtime/`. Default raw WASM restored after
  fixture. No dependency/component/API/save-format change; controller state stays
  version 2, accepting version 1 with support reacquisition.

## Executed validation

- **1,086 locked full-workspace Rust tests pass**, including **13 new** cases.
  Initial transform agreement in both directions; upright circle/capsule grounding;
  jump/carry-off/rotating-one-way behavior; ceiling compression; actual thin obstacle
  outside the direct endpoint chord; steep-slope detachment; removed/masked/sensor
  supports; callback-failure atomicity; angular/save bounds and angle wrap covered.
  Previous translating-platform regressions remain selected and pass.
- Saved course passes at **30/60/144 render Hz** with exactly equal final poses
  and actual carry/jump/detachment proof flags. Mid-rotation saves continue the
  course and future proofs within **0.005 position units / 0.0001 radians**.
  Isolated circle/capsule support continuation uses **0.001 position units** and
  matching logical controller state, including version-1 migration. Bitwise
  trigonometric pose reconstruction is not claimed after restore.
- `just check`, **55 Python checks**, strict default/fonts-only WASM Clippy,
  native/default/fonts-only builds, replay/packaging syntax and CI YAML pass.
  Builds and checks finished before serial GUI replays began.
- Real Editor replay passes first full run: actual Angular velocity widget changes
  only that field; one Undo/exact Redo; zero survives restart and cannot pass the
  angular probe; restoring 0.1 produces actual carry/jump/detachment proof. Real
  Space jumps off the rotor. Actual F5/F9 keeps the orange rider grounded with
  support ID rotor, advances the loaded root frame and retains upright characters.
  Stop/Save and original source bytes remain exact. Receipts/screenshots:
  `target/a08-angular-editor/`; log `target/a08-angular-os.log`.
- Previous controller-authoring/create/input/restart replay passes with the renamed
  checkbox and v24. Prior v23 and matched physics-disabled v24 SDKs both reject
  before output publication. Receipts `target/a08-angular-rejections/run-*/`.
- Eight relocated native/browser exports pass: rotating_platforms_2d, platforms_2d,
  swept_sensors_2d and advanced_animation. New proof bounds `[144,14,176,46]`,
  950 green pixels; fade/tree mixed-texture assertions remain selected. Logs:
  `target/a08-angular-{native,browser}-exports.log`; receipts/screenshots under
  `target/a08-angular-exports/`.
- Broad browser physics regression passes with matched minimal-runtime branch
  selected: contacts/filtering/sensors/rays, tiles, kinematics, all three joint
  types, checkpoint velocity/load/start-once, restored colliders and cross-scene
  cleanup/load. Both exporter and browser refuse the physics-disabled runtime.
  Evidence `target/a08-angular-physics-browser/`; log
  `target/a08-angular-browser-regression.log`. Deferred gates remain unchanged.
- Final pre-commit `just check` and whitespace checks pass; all **531** local
  README/docs links resolve. Receipt `target/a08-angular-doclinks.json`.

## Scope

The character remains upright; the carry does not rotate its own collider or impart
angular jump momentum. Geometry is queried from the completed fixed snapshot;
this is not a continuous multi-body solver. Arbitrary spinning motion, rotating
one-way carrying, crushing/damage, general dynamic solver snapshots and physical
device/performance acceptance remain open. Existing A02/A03/A04 and sprite-stress
deferrals remain unchanged. A09 is not started; G2D still gates 3D.

See [authoring guide](../ROTATING_PLATFORMS_2D.md) for commands and bounds.
