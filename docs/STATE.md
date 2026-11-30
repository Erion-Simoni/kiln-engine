# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 Scene View collider handles,
2026-11-30, following 86dccbd. Continue A08 under the user's request for planned
features; ADR-0124 records this batch. A08 remains PARTIAL; earlier gates remain
partial/deferred. Full 3D remains behind G2D. Maximum three attempts per blocker.

## Done

- Scene View Edit Collider tool: circle radius, rectangle half-extents, capsule
  radius/straight height and convex-polygon vertices. Mapping handles rotation,
  scale, signed polygon mirrors, letterboxing and DPI. Local-unit grid snapping,
  pointer-offset preservation, positive minimum sizes and zero capsule segment.
- Preview-only drafts never mutate scene/ECS. Release creates one validated
  SetPhysics component/Undo transaction, including release outside the canvas.
  Save/recovery reads committed geometry. Transform/body/material/mask data stays
  intact. Invalid polygons retain the last valid outline but invalid release cancels.
- Escape/Undo, focus loss, changed canvas/camera, selection/scene/project/body/pose,
  Play and protected targets cancel drafts. Hidden/locked/nested/multi-selection
  and duplicate Physics targets are ineligible. Q/W/E/R exit to transform tools;
  transform gestures are suppressed while shape editing. Frame fits the collider.
- Native handle replay added to CI with evidence artifacts; guide, active plan
  checkpoint and evidence/A08_COLLIDER_HANDLES.md updated. Runtime contract remains
  v18; no dependency or project format change.
- Previous batch retained: persistent capsules and bounded 3..16-point strict
  convex polygons, Inspector controls, shared scaled geometry, real Rapier
  query/contact support, sample and 20-case native/browser catalog.

## Executed validation

- 1,001 full locked Rust workspace tests pass (12 new handle/gesture tests).
  55 Python tests pass. just check, strict default/opt-out WASM Clippy and native
  editor/CLI/player builds pass. CI YAML and new replay syntax parse successfully.
  Final pre-commit just check/Python discovery/whitespace checks pass; all 439
  local documentation links resolve.
- Actual Scene View replay passes first run after coordinate probe: radius/height,
  polygon vertex, snap, Save during pointer-held draft, Escape/history, one-step
  Undo/Redo, untouched transforms/components/other entities/script bytes, exact
  normal-close/restart. Frame screenshot shows the enlarged collider in view.
- Existing Inspector authoring/history/restart replay passes unchanged.
- Four relocated export pixel replays pass: collider_shapes and advanced_animation,
  each native/browser. Collider query/contact marker retains exact bounds
  [144,14,176,46]; animation retains intermediate fade/tree mixed textures.
- Generated logs under target/a08-handles-*.log; GUI receipts/screenshots under
  target/a08-collider-handles/ and target/a08-collider-authoring/; export receipts
  under target/a08-handles-exports/.

## Open / deferred

- A08 next: character controller slope/stair/moving/one-way platform tools, coyote
  time/jump buffering/wall checks; full authored obstacle-course/rate/save-load
  acceptance. Collider shapes/handles do not complete character controllers.
- A07 advanced animation implemented; full OS authoring/reimport, external rig
  import and hardware/performance acceptance remain open. A05/A06 gaps remain.
- A04 source widget gate exhausted three attempts; saved-physics pose divergence
  remains. A03 identity/override/crash-transaction and A02 combined Inspector gates
  remain deferred. Exact future physics replay is not claimed by geometry saves.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed. Their assertions and strict first-failure CI behavior are unchanged.
- Preserve compatibility APIs, samples/history, SDKs, caches, recovery and saves.
  Use matching v18 tools/SDK. Prior v17 SDK and matched v18 no-physics SDK remain
  under target/a08-prior-web-runtime-v17/ and target/a08-no-physics-runtime/.

## Next

Continue A08 controller tools and an authored obstacle course. Finish independent
features/checks and skip documented blockers after bounded attempts. Do not start
A09 unasked. G2D still gates integrated 3D work.
