# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: project cleanup batch 1,
2026-11-28, following d1cf356. User asked to clean the project before feature work.
This is maintenance of the current 2D/A07 checkpoint, not a move to A08.
A05/A06/A07 release acceptance stays PARTIAL; full 3D remains behind G2D.
At most three focused attempts per blocked check. A03/A04 gates remain deferred.

## Done

- Corrected README/getting-started claims that the old 2D gate was complete and
  3D was underway. Current navigation points to ENGINE_COMPLETION_PLAN.md as the
  milestone authority, PLAN_PROGRESS.md as the capability/acceptance summary and
  this file as the session handoff. Performance statements are targets, not claims.
- Reconciled the stale A02–A05 progress header/table with current A01–A15 scope,
  including implemented cameras and A07 advanced animation. Historical checkpoint
  entries and decision/evidence records remain intact. The root M14+ roadmap's
  preserved status statement is explicitly labeled historical.
- Added REPOSITORY_GUIDE.md for canonical sources, code modules, sample categories,
  checks and generated-file retention. Docs index/SUMMARY link current animation
  guides. Updated stale runtime-version prose to reference RUNTIME_CONTRACT in
  kiln-core/src/export.rs. Removed the obsolete tween-deferred source comment.
  AGENTS command/crate headings reflect the existing workspace; rules unchanged.
- Extracted eight animation/IK/fade host handlers (42–44,55,129,130,140,142) into
  kiln-runtime/src/slice/animation.rs. slice.rs shrank from 3372 to 3210 lines.
  Handler bodies, registry IDs, argument checks and command commit semantics are
  unchanged. No dependency, architecture, runtime ABI or gameplay feature change;
  current runtime contract remains v17. Existing public duplicate primitive types
  were retained pending compatibility review.
- Pruned 13 recognized obsolete generated browser SDK copies (contracts v6–v15),
  freeing 639.2 MiB. Preserved current v17, previous v16 compatibility fixture,
  unrecognized folders, toolchains, native tools, all build caches and validation
  receipts/screenshots. Copied old runtime manifests before deleting binaries.
  Inventory target/cleanup-obsolete-runtime-report.json; manifest archive
  target/cleanup-runtime-manifests/. Generated output remains untracked.

## Executed validation

- just check passes, including final pre-commit verification.
- Existing runtime animation/tween/IK integration suites: 23 passing tests.
  Existing editor advanced-animation/workflow/composer suites: 17 passing tests.
  Both default and opt-out strict WASM Clippy pass. No GUI behavior was changed;
  prior 953-test workspace/native/browser checkpoint remains recorded in
  evidence/A07_ADVANCED_ANIMATION.md and was not presented as a fresh full run.
- Edited-guide local link check: 136 paths, zero missing. Whitespace checks pass.
  Logs target/cleanup-{quality,runtime-tests,editor-tests,wasm,wasm-optout,
  doc-links,precommit}.log. No new tests that merely mirror the extraction.

## Open / deferred

- Next cleanup: coherent editor inspector/render orchestration extraction from
  the 7555-line app; further host API groups; duplicate public primitive audit;
  CI scenario configuration consolidation without dropping assertions/artifacts.
  Keep small CI sample fixtures and historical evidence. Do not indiscriminately
  delete ignored caches or user saves/recovery sidecars.
- A07 implemented: soft multi-influence meshes, texture crossfades, automatic 1D
  clip trees, property timelines, audio/signal cues, Scene View preview and FK/IK.
  Full OS authoring/reimport, external rig import and physical hardware/performance
  acceptance remain open. Two-texture/1D bounds are documented in
  ADVANCED_ANIMATION_2D.md. Earlier A05/A06 acceptance gaps remain open.
- A04 source widget gate stopped after three attempts; saved-physics pose divergence
  remains. A03 identity/override/crash-transaction and A02 combined inspector gates
  stay deferred. No release/certification or full 3D acceptance claimed.

## Next

Continue requested project cleanup in reviewable, behavior-preserving batches.
Do not start A08 or retry deferred gates without user direction. Keep G2D status
honest; full 3D still requires the Phase A acceptance gate.
