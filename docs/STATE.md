# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A07 rig-copy and blend reliability,
2026-11-30, following 5f430f8. User asked to continue other fixes after cleanup.
A07 remains PARTIAL; A08 was not started. G2D still gates full 3D.
At most three focused attempts per blocked check. Deferred A02/A03/A04 gates and
blocked browser stress screenshots were not retried.

## Done

- Fixed entity clipboard skin bindings: copied bones map to copied identities,
  allowing independent deformation and complete-rig paste into an empty scene.
  World bind transforms/weights/topology remain unchanged; existing paste offset
  moves copied bones and mesh once. Mesh-only copies retain external bones when
  present; missing dependencies reject without partial scene/history publication.
- Expanded the existing document owner-reference helper to remap self-bound skin
  bones during Duplicate and prefab instantiate/apply/propagate/revert. External
  bone identities and existing joint remapping remain intact.
- Fixed automatic blend-tree interpolation when finite thresholds span an
  overflowing f64 difference. Half-scaled arithmetic retains finite weights.
  Endpoint/ordinary behavior, save formats and runtime contract v17 are unchanged.
- Six new Rust regression tests cover rig ownership/deformation, cross-scene and
  partial selection, atomic rejection, bind/offset preservation, undo/redo/reopen,
  duplicate/prefab self-reference lifecycle and extreme saved blend weights.
- Added tests/native/skin_clipboard_smoke.py and native CI invocation/artifacts.
  Updated the advanced guide/completion plan and ADR-0120. Full evidence is
  evidence/A07_COPY_AND_BLEND_RELIABILITY.md.
- Previous cleanup checkpoints remain intact: focused editor modules, shared
  19-case native/browser export catalog, legacy API compatibility module, accurate
  release documentation and 687.7 MiB of identified obsolete SDKs removed.

## Executed validation

- Full locked Rust workspace: 959 passing tests. Python native discovery: 55 pass.
  just check and final pre-commit verification pass; 420 local doc links resolve.
- Strict default and opt-out WASM Clippy pass. Native editor/CLI/player and matching
  browser SDK rebuild pass. Runtime contract remains v17.
- Actual editor rig clipboard replay passed first attempt: Hierarchy Copy/Paste,
  new bone IDs, source unchanged, one-step undo/redo, paste into an empty second
  scene, save and restart preserve the complete project.
- Six actual relocated exports pass: advanced_animation, rigged_cutscene and an
  extreme-threshold fixture, each native/browser. Texture fade/tree intermediate
  pixels and final mesh bounds verified; browser rig audio starts exactly once.
  Execution scope is Linux Xvfb/software graphics and Chromium/SwiftShader.
- Before-fix failures and new receipts/logs live under target/a07-fixes-* and
  target/a07-skin-clipboard/. No test assertions/timeouts or release gates weakened.

## Open / deferred

- A07 implemented features include soft skins, texture crossfades, 1D blend trees,
  property timelines, cues, Scene View preview and FK/IK. Full OS authoring/reimport,
  external rig import and hardware/performance acceptance remain open. Two-texture
  and 1D limits remain in ADVANCED_ANIMATION_2D.md; A05/A06 acceptance gaps remain.
- A04 source widget gate exhausted three attempts; saved-physics pose divergence
  remains. A03 identity/override/crash-transaction and A02 combined inspector gates
  remain deferred. Broader prefab/legacy API migration is separate from these
  targeted document skin-reference fixes.
- Previous cleanup browser sprite_offscreen/sprite_overflow screenshot stabilization
  timeouts remain blocked, not marked passed. Their CI assertions are unchanged.
- Preserve public compatibility APIs, regression samples, historical evidence,
  current/prior SDKs, build/tool caches and recovery/user-save state.

## Next

Continue user-directed fixes within the current plan. Do not start A08 or retry
bounded-attempt deferred gates without direction. New milestones require explicit
scope; current acceptance status remains honest and full 3D requires G2D.
