# Kinematic character course

Open `kiln.toml` in current matching **v20** tools and enable Scene View **Colliders** to see
the capsule and convex ramp. Play makes the capsule traverse two stairs and a
26.6-degree slope, pass a sensor and excluded collision layer, and stop at a wall.
The red marker turns green only after the real course checkpoints, ground and wall
tests succeed. The same saved project exports to native and physics-enabled web.

The script calls `move_character("actor",1.5,-0.25,40.0,12.0,2.0)` each fixed tick.
Distances are world units per tick; this small downward request maintains ground
contact. Change the slope limit or stair height to see traversal fail. Keep the
actor Kinematic and solid, and give it one movement owner. The ramp has no sprite;
its actual shape is visible through collider drawing.

This sample exercises locomotion geometry. Gravity/jumping, platform carrying,
one-way passage and a full platformer controller are separate A08 work.
