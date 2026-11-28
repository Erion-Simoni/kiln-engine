# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: project cleanup batch 2,
2026-11-28, following 4295412. User asked to continue and clean the project.
This is maintenance of the current 2D/A07 checkpoint; A08 was not started.
A05/A06/A07 release acceptance stays PARTIAL; full 3D remains behind G2D.
At most three focused attempts per blocked check. A03/A04 gates remain deferred.

## Done

- Split kiln-editor/src/app.rs from 7555 to 995 lines. Shared state, construction
  and window lifecycle remain in app.rs; private modules hold document commands,
  play sessions, interaction, rendering and existing play tests. A small dock
  dispatcher routes the 27 widget bodies to scene, inspector, project, scripting,
  animation, gameplay and tool modules. Ownership and public APIs are unchanged.
- Isolated legacy kiln-anim helper primitives in compat.rs, retaining the same
  root re-exports and field layouts. No dependency, ABI or save format change.
  Runtime contract remains v17. ADR-0119 records the maintenance boundaries.
- Replaced 30 repeated CI steps with two serial runner invocations backed by one
  19-scenario JSON catalog. Preserved all 38 native/browser case environments,
  assertion flags, evidence paths and execution order, including stress/camera
  setup, browser audio, intermediate blends and keyboard/pointer phases. All
  unrelated CI actions/jobs/widget checks and generated-atlas workflow remain.
  Runner is standard-library Python; no new dependency or assertion relaxation.
- Added six runner guardrail tests covering environment isolation, first-failure
  handling, generated fixtures, malformed cases and backend differences.
- Reconciled getting-started instructions, updated REPOSITORY_GUIDE.md and added
  tests/exports/README.md. Previous cleanup corrected release status/navigation
  and extracted animation host calls; these changes remain intact.
- Pruned one additionally identified nested v2 SDK after archiving its manifest.
  Across both cleanup batches, 14 obsolete SDK copies removed, 687.7 MiB freed.
  Current v17, previous v16, toolchains/build caches, evidence and user state kept.
  Inventories target/cleanup-obsolete-runtime-report.json and
  target/cleanup2-obsolete-runtime-report.json; manifests target/cleanup-runtime-manifests/.

## Executed validation

- just check passes. Full locked Rust workspace: 953 tests passed. Native Python
  discovery: 55 tests passed. Strict default and opt-out WASM Clippy both pass.
  Native editor/CLI/player builds pass.
- Editor startup replay passes, including delayed first render and floating Source
  reopen. Foreground Animation panel replay passes: real clip saved, source files
  unchanged. First attempt exposed stale test click coordinates predating the rig
  shortcut; corrected only those coordinates and the second attempt passed.
- CI parity audit confirms all 38 case configurations and unrelated CI settings
  match the previous workflow. Widget-body comparison confirms extraction with
  formatting-only differences. Local documentation link audit: 418 paths, none missing.
  Final pre-commit just check and whitespace checks pass.
- All 19 native and 17 browser catalog exports pass. Browser sprite_offscreen/sprite_overflow
  screenshot stabilization timeouts remain blocked (one attempt each). Continued
  other cases serially via explicit selection; CI retains strict first-failure behavior.
- Export replay results and final pre-commit validation are recorded in
  evidence/PROJECT_CLEANUP.md. Generated logs/receipts remain under target/cleanup2-*.

## Open / deferred

- Cleanup preserves feature and release status. A07 has soft multi-influence meshes,
  texture crossfades, automatic 1D clip trees, property timelines, audio/signal cues,
  Scene View preview and FK/IK. Full OS authoring/reimport, external rig import and
  physical hardware/performance acceptance remain open. Two-texture/1D limits are
  documented in ADVANCED_ANIMATION_2D.md. Earlier A05/A06 acceptance gaps remain.
- A04 source widget gate stopped after three attempts; saved-physics pose divergence
  remains. A03 identity/override/crash-transaction and A02 combined inspector gates
  stay deferred. No release/certification or full 3D acceptance claimed.
- Further API migration or host decomposition can be separate maintenance work.
  Do not delete compatibility APIs, small regression samples, historical evidence,
  caches or recovery/user-save state just to reduce repository size.

## Next

The requested editor/CI/compatibility/documentation cleanup is implemented. Resume
user-directed feature or acceptance work from ENGINE_COMPLETION_PLAN.md; do not
start A08 or retry deferred gates without direction. Full 3D requires G2D.
