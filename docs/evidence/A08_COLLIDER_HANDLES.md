# A08 Scene View collider handles — 2026-11-30

Branch `fix/a01-ci-baseline`, following `86dccbd`, under ADR-0124. This checkpoint
continues A08; earlier deferred gates and complete A08 acceptance remain open.

## Implemented

- Direct Scene View circle-radius, rectangle-corner, capsule-radius/straight-height
  and convex-polygon vertex handles. World mapping follows letterboxing, camera,
  DPI, rotation and shared collider scaling, including signed polygon mirrors.
  Grabbing off-center preserves pointer offset. Snap uses local dimensions/points.
- Draft outline/handle geometry stays outside the authored project and ECS.
  Release, including outside the canvas, queues one existing SetPhysics component
  transaction. Save/recovery reads committed geometry. Body properties, material,
  masks and transforms are preserved.
- Escape/Undo cancel active drafts. Focus, canvas/camera, selection, scene/project,
  body/pose, Play and hidden/locked changes invalidate a draft. Nested instances,
  multiple selections and ambiguous Physics components cannot be edited here.
  Invalid polygon samples retain the last valid outline, report feedback and
  discard the gesture if released invalid. Q/W/E/R exit to transform tools.
- Frame Selection fits collider outlines while the tool is enabled. Shape editing
  suppresses transform gestures. No dependency, project format or contract change;
  current matching **v18** tools and SDK remain valid.
- Repeatable native replay and CI invocation/artifact paths added. Usage is in
  [the collider guide](../COLLIDER_SHAPES_2D.md).

## Executed validation

- **1,001 locked Rust workspace tests** pass, including **12 new** geometry and
  egui gesture cases. Coverage includes rotated/scaled/mirrored shapes, local snap,
  minimum/zero dimensions, pointer offset, fractional viewport mapping, protected
  targets, draft-only state, one history transaction, exact Undo/Redo/TOML,
  cancellation, invalid final polygons and release outside the canvas.
- **55 Python tests**, `just check`, default/opt-out strict WASM Clippy and native
  editor/CLI/player builds pass. CI YAML and replay syntax parse successfully.
  Final pre-commit quality/Python/whitespace checks pass; all 439 local
  documentation links resolve.
- Actual Scene View replay passes on its first run after the coordinate probe:
  capsule radius and straight height, local snap, polygon vertex, Save while the
  pointer is held, Escape preserving prior history, one-step Undo/Redo and exact
  normal-close/restart. Full project comparisons assert that other vertices,
  transforms, components, body/material/masks and entities remain intact; script
  bytes are unchanged. Frame screenshot shows the enlarged collider in view.
- Existing real Inspector authoring/save/history/restart replay passes unchanged.
- Four relocated exports pass: collider_shapes and advanced_animation on both
  native and browser backends. The collider query/contact marker retains exact
  bounds `[144,14,176,46]`; animation retains intermediate fade/tree texture mixes.

Generated evidence is local under:

- `target/a08-handles-{tests,quality,workspace,python,wasm,wasm-optout,tools}.log`.
- `target/a08-collider-handles/{result.json,editor/,reopened/}` and
  `target/a08-handles-widgets.log`.
- `target/a08-collider-authoring/` and
  `target/a08-handles-inspector-regression.log`.
- `target/a08-handles-exports/` and `target/a08-handles-{native,browser}.log`.

Linux Xvfb/software graphics evidence does not establish hardware or other OS
acceptance. These are authoring gestures; runtime query/contact coverage is in
[the shape checkpoint](A08_COLLIDER_SHAPES.md). Controller slopes/stairs/moving/
one-way platforms, coyote/jump buffering/wall checks and the full obstacle-course,
render-rate and physics save-load acceptance remain open. No deferred gate was
retried or weakened.
