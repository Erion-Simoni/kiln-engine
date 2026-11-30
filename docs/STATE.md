# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A07 animation dependency safety,
2026-11-30, following 08c1c3f. User asked to continue fixes. A07 remains PARTIAL;
A08 was not started. Full 3D stays gated on G2D. Maximum three focused attempts
per blocked check; previous A02/A03/A04 deferrals/browser stress blockers untouched.

## Done

- Added the shared typed core Project::animation_clip_dependencies index for
  scene/dormant-prefab sprites, state graph clips, blend-tree children, resource
  overrides and next links. Atlas rebuild validation now refuses removal of
  generated clips used only by graphs/trees and preserves project/PNG bytes.
- Project Animation Editor disables referenced/generated clip Delete with an
  explanation. Clip Undo/Redo preserve users added since history was recorded.
  Candidate next links allow unused linked clips to be undone together safely.
  Standalone panel entry points retain their API; the actual app uses render_project.
- Prefab staging validates changed skins and dependency changes to unchanged
  skins before publishing any scene/definition/override clearing. Missing bones,
  invalid weights and missing Sprite ownership refuse atomically. Single-instance
  Apply validates its explicit source, including publishing bones without required
  Transforms. Unchanged legacy-invalid skins do not prevent unrelated repairs.
- Ten new Rust regressions cover filesystem atlas refusal/recovery, multi-scene
  prefab atomicity, single-instance Apply, valid reopen/legacy repairs and actual
  headless egui Delete/Undo/Redo input across all dependency types.
- ADR-0121, advanced animation guide/completion plan and evidence updated:
  evidence/A07_ANIMATION_DEPENDENCY_SAFETY.md. No dependency/format/ABI change;
  runtime contract remains v17.
- Prior fixes preserved: copied rigs map to independent bones, self-bound duplicate
  and document prefab IDs remap, and extreme finite tree intervals blend correctly.
  Earlier editor/CI/documentation cleanup remains intact.

## Executed validation

- Full locked Rust workspace: 969 tests passed. Native Python discovery: 55 pass.
  just check passes, plus strict default/opt-out WASM Clippy. Native editor/CLI/player
  and matching browser SDK builds pass. Final pre-commit just check also passes.
- Both native editor replays pass: independent skin Copy/Paste/history/save/reopen
  and foreground Animation clip creation without source edits. Four relocated
  advanced-animation/rig exports pass across native/browser, retaining intermediate
  texture mixes, exact mesh bounds and once-only browser audio.
- All 422 local documentation links resolve; whitespace checks pass.
- Before-fix failures and new receipts/logs live under target/a07-deps-*.
  Fresh GUI/export results are summarized in the checkpoint evidence file.
  No assertions, timeouts or acceptance gates were weakened.

## Open / deferred

- A07 features include soft skins, two-texture fades, 1D blend trees, timelines,
  cues, Scene View preview and FK/IK. Full OS authoring/reimport, external rig import
  and physical hardware/performance acceptance remain open. Earlier A05/A06
  acceptance gaps remain. Runtime contract v17 requires matching tools/SDK.
- A04 source widget gate exhausted three attempts; saved-physics pose divergence
  remains. A03 identity/override/crash-transaction and A02 combined inspector gates
  remain deferred. This batch fixes animation dependency publication rather than
  retrying those acceptance gates or claiming full prefab workflow completion.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed. Their assertions and strict first-failure CI behavior are unchanged.
- Preserve compatibility APIs, regression samples, historical evidence, current/
  prior SDKs, build/tool caches, recovery files and user saves.

## Next

Continue user-directed fixes in the current scope. Do not start A08 or retry
bounded-attempt deferred gates without direction. G2D acceptance still gates 3D.
