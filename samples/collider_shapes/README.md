# Capsule and convex polygon colliders

Open `kiln.toml` in the native editor and turn on **Colliders** in Scene View to
see the actual geometry over the colored sprite markers. Select Capsule or Convex
Triangle to edit the persistent shape in the Inspector. The separate Physics
sandbox does not edit saved scene components.

Play waits for a dynamic capsule to settle, then turns the top marker green only
when real ray/overlap queries identify both shapes, include their interiors, and
exclude rounded/triangular corners inside their bounding boxes. The polygon has query membership 2; the static capsule has membership 1. Their
collision masks are zero so they do not disturb the falling body. The falling
capsule interacts only with the floor.

Requires matching v18 editor, player, CLI and physics-enabled browser SDK. Capsules
are vertical before body rotation; half-height excludes the caps. Polygons contain
3..16 strictly convex points in either winding. Shape editing, undo/redo and project
save/reopen use the normal component transaction.
