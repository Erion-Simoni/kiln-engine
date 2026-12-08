# Continuous collision detection

Use matching **v25** editor/player/CLI and physics-enabled browser SDK. Open
[`samples/ccd_2d`](../samples/ccd_2d/README.md), then Play. Three fast dynamic solids
stop at a thin moving barrier; the orange comparison crosses it. The marker turns
green after actual contacts and the comparison's crossing are observed.

## Authoring

Select a body and use **Physics → Full CCD (moving bodies)**. The checkbox
uses the existing Physics component edit/history path: one toggle is one Undo.
Save and reopen to retain the setting. Existing manifests and logical saves that
omit `ccd_enabled` default to **true**, matching the earlier runtime's policy.
Fast dynamic bodies always sweep fixed geometry. With `true`, a fast dynamic
body also sweeps kinematic and ordinary dynamic targets. With `false`, it keeps
the fixed-geometry sweep tier. Use `true` for fast projectiles and `false` for
ordinary dynamic targets: in Rapier 0.36.1, two full-CCD dynamic bodies do **not**
sweep each other. Discrete contacts still apply to those pairs.

```toml
body = { body_type="Dynamic", linear_velocity=[6000.0,0.0], angular_velocity=0.0, gravity_scale=0.0, can_sleep=true, ccd_enabled=true }
```

The sample's speed is 6000 world units/second, or 100 units per fixed tick.
The Kinematic barrier is only two units thick and moves upward slowly. The circle,
capsule and polygon would cross without an intervening discrete overlap; full CCD sweeps their actual shapes to the
impact. Collision membership/masks, sensor behavior and collider geometry still
apply. Enabling CCD does not make an excluded pair collide.

Changing the flag on a live ECS body updates Rapier in place. It does not recreate
the body, reset its velocity, replace joints or create enter/exit transitions by
itself. Inspector authoring remains disabled during Play.

## Fixed step and limits

Editor, player and browser gameplay use the shared fixed **1/60-second tick**.
Each gameplay tick runs one physics step with that duration, including when render
frames run at 30 or 144 Hz. The existing bounded clock limits catch-up work after
long frames; CCD does not add game ticks or change the clock. Rapier's bounded CCD
solver operates within that physics step, with one CCD substep configured.

Dynamic linear speed is bounded at **10,000 world units/second**. This explicit
engine bound replaces Rapier's 400-unit default, which previously reduced faster
authored launches silently. Speeds up to the bound are preserved; larger speeds
are clamped by the solver. Angular speed retains Rapier's existing bound.

Use CCD for fast **dynamic solid-body motion**, especially small bodies near thin
walls. The [sensor bridge](SWEPT_SENSORS_2D.md) reports fast trigger crossings. Teleports
do not infer a swept trigger path. Kinematic character
movement uses its separate [shape-cast controller](CHARACTER_MOVEMENT_2D.md).
Repeated ricochets and arbitrary high angular speeds require case-specific checks;
the saved example verifies straight high-speed impacts, with zero restitution.

Logical saves retain the flag, and older saved bodies restore enabled. This is
configuration compatibility, not an exact snapshot of Rapier's warm-start/contact
caches. Broader dynamic save-continuation and hardware/performance acceptance
remain open. Prior deferred tests are unchanged.

## Verification

```sh
cargo test --locked -p kiln-runtime --features physics --test ccd
cargo test --locked -p kiln-editor --test ccd_settings
python3 tests/native/ccd_smoke.py
python3 tests/exports/run_scenarios.py --backend native --case ccd_2d
python3 tests/exports/run_scenarios.py --backend browser --case ccd_2d
```

The [checkpoint evidence](evidence/A08_CCD.md) records actual executed checks.
