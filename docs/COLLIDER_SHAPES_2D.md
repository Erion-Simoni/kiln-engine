# Capsule and convex polygon colliders

This A08 checkpoint adds persistent collider shapes to the existing physics
workflow. Use current matching **v25** editor, player, CLI and physics-enabled browser SDK.
Open [the sample](../samples/collider_shapes/README.md) to see query checks and a
falling capsule. Portable editor packaging includes `examples/collider_shapes`.

## Authoring

Select an entity with **Physics Body / Collider** in the Inspector. Use the
**Capsule** or **Convex Polygon** shape selector. Controls wrap to fit the narrow
Inspector. Clicking the already selected shape preserves its dimensions.

- Capsule: edit **Radius** and **Straight half height**. Total local height is
  `2 * (half_height + radius)`. Half-height excludes the round caps; zero produces
  a circle. Rotate the entity to orient the capsule horizontally or diagonally.
- Convex Polygon: edit each local **X/Y** vertex, **Add vertex**, or **Remove vertex**.
  The list contains 3..16 points in either winding. Add inserts a valid outward
  point along an edge; Remove retains at least three points. Concave, crossing,
  duplicate, collinear or nonfinite edits are refused without replacing the shape.
  Local/scaled polygon coordinates are bounded to +/-1,000,000 units.

Scene View **Colliders** draws the same scaled/rotated geometry used by Rapier.
Sprite art and collider boundaries are separate authored data. Component edits use
normal scene Undo/Redo and project Save. Points serialize as an ordinary array;
unused bounded storage is excluded from project files and game saves.

### Scene View handles

Select one visible, unlocked entity in the hierarchy and enable **Edit Collider**
in Scene View. This enables **Gizmos** and **Colliders**. Drag blue squares to edit:

- Circle: any cardinal handle changes radius.
- Rectangle: a corner changes both half-extents around the entity origin.
- Capsule: side handles change radius; tip handles change the straight half-height
  while preserving radius. Half-height can reach zero.
- Convex Polygon: each square moves one local vertex, including on mirrored entities.

**Snap** uses the existing grid size in local collider units. **Frame (F)** frames
the collider boundary while the tool is enabled. Shape drags preserve the entity
transform, body settings, materials and collision masks.

Dragging previews the outline and handles. Save and recovery retain the committed
geometry until release creates one component Undo entry. Release outside the canvas
still finishes a captured gesture. **Escape** cancels a drag; another Escape exits
the tool. **Q/W/E/R** switch back to transform tools. Undo during a drag cancels it.

Invalid polygon positions keep the last valid outline and show an error; release
at an invalid position discards the gesture. Focus loss, canvas/camera changes,
selection/scene changes, Play and hidden/locked targets cancel a draft. Nested
scene instances must be edited in their source scene. Multiple selections and
ambiguous Physics components are ineligible.

```toml
shape = { Capsule = { half_height = 12.0, radius = 8.0 } }
```

```toml
shape = { ConvexPolygon = { vertices = [[-20.0,-16.0],[20.0,-16.0],[0.0,24.0]] } }
```

## Simulation and scale

The shared physics bridge creates real Rapier capsules/convex colliders. Raycasts,
overlap tests, solid contacts, sensors, collision groups, CCD and body rebuilding
use these shapes. Capsules use the largest absolute scale axis for radius and
absolute Y scale for the straight half-segment. Polygons scale each vertex with
signed X/Y scale, so negative axes mirror asymmetric geometry. Body rotation then
applies to either shape. Unrepresentable scaled shapes produce no debug outline
or solver body; failed hull creation cannot leave an orphan body behind.

The existing fixed 1/60 gameplay tick and transform-ownership rules still apply.
Logical saves retain shape parameters and restore them through the shared scene
format. The deterministic native tests exercise new shapes through save/load;
actual browser exports execute new geometry queries and capsule contacts.

## Checks and remaining A08 work

```sh
python3 tests/native/collider_shapes_smoke.py
python3 tests/native/collider_handles_smoke.py
python3 tests/exports/run_scenarios.py --backend native --case collider_shapes
python3 tests/exports/run_scenarios.py --backend browser --case collider_shapes
```

The sample's marker turns green when its checked-in geometry passes real interior,
corner-exclusion and ray-distance checks and the falling capsule settles. Editing
its geometry can change those expected distances; adjust the sample's script
expectations when building your own scene.

See [shape evidence](evidence/A08_COLLIDER_SHAPES.md) and
[Scene View handle evidence](evidence/A08_COLLIDER_HANDLES.md). A08 remains PARTIAL:
Scripted slope/stair/wall locomotion is now available in
[Character Movement](CHARACTER_MOVEMENT_2D.md), and
[jump assistance](PLATFORMER_JUMPS_2D.md) is also available, together with
[translating supports and one-way character platforms](MOVING_PLATFORMS_2D.md).
Complete obstacle-course/save-load acceptance remains open. Earlier
deferred gates and hardware acceptance remain open.
