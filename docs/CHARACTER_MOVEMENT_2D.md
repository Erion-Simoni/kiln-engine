# Kinematic character movement

This A08 checkpoint adds collision-aware scripted locomotion with current matching **v22**
editor, player, CLI and physics-enabled browser SDK. Open
[the saved course](../samples/character_course/README.md) or the portable editor's
`examples/character_course/kiln.toml`. Enable Scene View **Colliders** to see the
convex ramp and capsule; Play traverses stairs/slope and stops at the end wall.

## Authoring and API

Give the character a solid **Kinematic** Physics Body / Collider in the Inspector.
Circles, rectangles, capsules and convex polygons use their actual scaled/rotated
geometry. Give each body one movement owner. Set its linear/angular velocity to
zero; the mover owns position and clears velocity on successful commit. Keep its
parents stationary and avoid competing position/velocity/tween writers.

Call once per entity in a fixed Update callback:

```text
let movement=move_character("actor",1.5,-0.25,40.0,12.0,2.0);
if movement!=false {
 state_set("grounded",array_get(movement,0));
 state_set("right_wall",array_get(movement,2));
}
```

Arguments are entity ID, world X/Y displacement, maximum walkable slope in degrees,
maximum stair height, and downward snap distance. Deltas are world units **per
fixed tick**; multiply speeds/gravity by `get_delta_time()` when scripting those
policies. +Y is up. Slopes accept 0..89 degrees. Step/snap accept 0..100,000 world
units; zero disables either feature. Displacements must be finite and within
+/-1,000,000 per axis. Invalid numeric arguments abort the callback before movement
can commit. Missing/ambiguous/unready bodies, static/dynamic/sensor characters,
disabled physics and a second request for the same body in one callback return
`false` without queuing movement.

The returned array contains:

| Index | Value |
| --- | --- |
| 0 | Grounded on walkable support after this request |
| 1 | Encountered a wall on the left |
| 2 | Encountered a wall on the right |
| 3 | Encountered a ceiling |
| 4 | Actual world X displacement |
| 5 | Actual world Y displacement |
| 6 | Sliding down an unwalkable slope |

Flags describe this movement, rather than persistent proximity sensors. Keep a
small downward request when standing/walking, or apply your own scripted gravity.
An upward request is a jump and cannot be pulled down by ground snap. Stair
traversal requires overhead clearance, horizontal room and a walkable landing;
dynamic obstacles are blocking surfaces and cannot become autosteps. Both sides
use the same slope threshold. Sensors are ignored and both collision-group masks
must permit interaction. The controller does not apply impulses to dynamic bodies.

## Tick, history and persistence

Queries read the completed physics snapshot, using at most 20 slide casts plus
bounded stair/support checks. A small relative gap keeps shape casts stable. A
stationary request uses Rapier penetration recovery. Movement is queued with the
callback and applied only after successful execution. Failure leaves the authored
transform unchanged. A changed start pose refuses stale publication. Multiple
callbacks targeting one body in a tick are outside the single-owner contract.

Committed world positions convert back through parent TRS or nested scene offsets.
Rotation and scale remain intact. Clearing velocity prevents a previous inferred
kinematic velocity from moving an idle/blocked character on the following tick.
Physics advances once per shared fixed 1/60 gameplay tick; render cadence does not
change requested movement. Edit-mode Undo/Save retain the authored project;
stopping Play restores it. Existing game saves retain logical poses and script
state; exact future physics replay remains a separate open acceptance item.

## Checks and remaining work

```sh
cargo test -p kiln-runtime --features physics --test character_movement --locked
python3 tests/native/character_course_smoke.py
python3 tests/exports/run_scenarios.py --backend native --case character_course
python3 tests/exports/run_scenarios.py --backend browser --case character_course
```

The sample turns its marker green only after both stairs, the convex ramp,
nonblocking sensor/mask passage, final grounding and a real wall hit succeed.
Changing course geometry can change those expected checkpoints.

A08 remains PARTIAL. [Platformer jump assistance](PLATFORMER_JUMPS_2D.md) now adds
coyote/buffer windows, gravity and variable jumps over this mover.
[Translating supports and one-way character platforms](MOVING_PLATFORMS_2D.md) are
available in v21. [Controller Inspector controls](PLATFORMER_AUTHORING_2D.md) are
also available. Complete obstacle-course/save-load/
hardware acceptance remain open. See [executed evidence](evidence/A08_CHARACTER_MOVEMENT.md).
