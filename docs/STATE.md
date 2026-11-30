# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 authored collider shapes,
2026-11-30, following b2ecb25. User requested more planned features; ADR-0123 records
advancing to A08 for this session. A08 remains PARTIAL; earlier gates remain partial/
deferred. Full 3D remains behind G2D. Maximum three focused attempts per blocker.

## Done

- Added saved Capsule and ConvexPolygon collider variants. Polygons contain 3..16
  strict convex vertices in either winding, with bounded private Copy storage and
  plain point-list serialization. Concave/crossing/duplicate/collinear/nonfinite
  geometry refuses; polygon coordinate bound is +/-1,000,000 local/scaled units.
- Inspector capsule radius/straight height and polygon point/add/remove editing,
  existing component Undo/Redo, Save/reopen and matching Scene View outlines.
  Re-selecting a shape preserves dimensions; narrow Inspector controls wrap.
- Shared scaled-shape helper keeps actual Rapier geometry and outlines consistent,
  including signed polygon mirrors and capsule max-axis radius/Y-segment scale.
  Overflow/singular scales skip safely; body allocation follows successful hull
  construction, avoiding orphan bodies on failed collider generation.
- Added samples/collider_shapes with real ray/interior/corner/contact checks.
  Shared CI catalog now has 20 scenarios, preserving the prior 19. Added a native
  authoring replay/CI artifacts, plus previously missing A07/A08 export receipts.
  Portable packaging is configured to include examples/collider_shapes.
- Runtime contract bumped to v18. Native tools and default browser SDK rebuilt.
  Old v17 SDK kept at target/a08-prior-web-runtime-v17/. A matched physics-disabled
  v18 SDK at target/a08-no-physics-runtime/ supports capability rejection coverage.
- New guide COLLIDER_SHAPES_2D.md, current physics/browser/version/navigation/progress
  docs and evidence/A08_COLLIDER_SHAPES.md updated. Historical receipts remain intact.

## Executed validation

- Final full locked Rust workspace: 989 passing tests, including 13 new cases.
  Native Python discovery: 55 pass. just check, strict default/opt-out WASM Clippy,
  native editor/CLI/player and default browser SDK builds pass.
- Actual Inspector authoring replay passed first run: edit radius, switch to
  polygon, add vertex, exact Undo/Redo, untouched scripts/other entities and exact
  normal-close/restart properties. Scene View outline screenshots retained.
- Four relocated native/browser pixel replays pass: new collider geometry/contact
  sample and advanced-animation regression. New marker has exact bounds
  [144,14,176,46]; actual fade/tree mixed textures remain verified.
- Existing browser physics gameplay/save/reload/scene/joint/tile regression passes.
  Old v17 SDK and matched v18 physics-disabled SDK each reject new sample export
  without publishing output. Logs/receipts are under target/a08-*.
- Initial sample used a sensor for a ray check excluding sensors; corrected fixture.
  Dedicated sensor tests pass. No checks/gates weakened. Final pre-commit just check,
  Python discovery/syntax, CI YAML and whitespace checks pass; all 435 local
  documentation links resolve.

## Open / deferred

- A08 next: Scene View shape handles; character controller slope/stair/moving/
  one-way platform tools, coyote time/jump buffering/wall checks; full authored
  obstacle-course/rate/save-load acceptance. New geometry is not a full controller.
- A07 advanced animation implemented; full OS authoring/reimport, external rig
  import and hardware/performance acceptance remain open. A05/A06 gaps remain.
- A04 source widget gate exhausted three attempts; saved-physics pose divergence
  remains. A03 identity/override/crash-transaction and A02 combined inspector gates
  remain deferred. Exact future physics replay is not claimed by geometry saves.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed. Their assertions and strict first-failure CI behavior are unchanged.
- Preserve compatibility APIs, regression samples/history, current/prior SDKs,
  tool/build caches, recovery sidecars and user saves. Use matching v18 tools/SDK;
  old runtime contracts intentionally reject before export publication.

## Next

Continue A08 under the current feature request. Keep remaining acceptance explicit;
finish independent features/checks and skip documented blockers after bounded
attempts. Do not start A09 unasked. G2D still gates integrated 3D work.
