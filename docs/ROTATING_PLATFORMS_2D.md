# Rotating solid supports

Use matching **v24** editor/player/CLI and physics-enabled browser SDK. Open
[`samples/rotating_platforms_2d`](../samples/rotating_platforms_2d/README.md).
Orange and blue automatic probes demonstrate angular carrying and jumping off;
the yellow capsule uses arrows and Space. Steepening platforms eventually exceed
the walkable slope; Stop/Play restarts the course.

## Authoring

Give the support a solid **Kinematic** Physics body. Set **Angular velocity** in
radians/second; `0.1` is a useful starting value. Position determines its rotation
pivot. Keep collider Layer/Mask compatible with the character. Existing Physics
edits support Undo/Redo, Save and restart.

The character uses the [Platformer Controller](PLATFORMER_AUTHORING_2D.md) with
**Carry moving platforms** enabled. Its center follows the support's actual
rigid-pose change while the character stays upright. Input, gravity and ground
correction then use the current physics snapshot. Jump receives this tick's carry
and detaches; it does not inherit angular momentum. Turning carrying off retains
the existing custom-owner workflow.

The actual world pose is used, including combined translation/rotation. Use one
movement owner per character and stationary ancestors. Support motion is recorded
around the fixed physics step; this does not add physics/game ticks.

## Collision and bounds

Carry is swept along **at most eight arc chords** against environment geometry.
The arc-to-chord deviation bound must fit within one quarter of the character's
existing collision skin. The support's relative rotation must be at most **0.25
radians per fixed tick**, with finite motion/radius bounded at 1,000,000 units.
If eight chords cannot satisfy the margin, the motion is excluded from carrying.
Pure translations retain their existing single sweep.

An obstructed rotating carry detaches and ignores the support until separation.
This prevents the rotating support from forcing a rider through an obstacle or
ceiling; the support continues its authored motion. Slope limits still decide
walkable ground. Removed, masked and sensor supports stop carrying. Callback
failure does not commit prepared character pose/support state.

One-way platforms retain their [horizontal top-plane convention](MOVING_PLATFORMS_2D.md).
Rotating one-way surfaces are excluded from angular carrying. Crushing/damage,
arbitrary spinning motion and continuous multi-body collision guarantees remain
outside this feature.

## Saving and verification

Existing version-2 controller state stores support/ignored-support source IDs;
there is no new component or save format. Version-1 controller state still
reacquires support. Saved angular examples continue poses within tested floating
point tolerances, with matching logical support/jump behavior. Trigonometric
pose reconstruction is not claimed bit-for-bit identical after save/restore.

```sh
cargo test --locked -p kiln-runtime --features physics --test angular_platforms --test rotating_platform_course
python3 tests/native/rotating_platforms_smoke.py
python3 tests/exports/run_scenarios.py --backend native --case rotating_platforms_2d
python3 tests/exports/run_scenarios.py --backend browser --case rotating_platforms_2d
```

See [checkpoint evidence](evidence/A08_ROTATING_PLATFORMS.md). Complete A08 course,
general dynamic save-continuation and hardware/performance acceptance remain open.
