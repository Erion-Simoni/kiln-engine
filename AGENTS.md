# Kiln — Agent Brief

Standalone desktop game engine (editor + runtime + CLI). Current completion scope,
ordering and gates live in `docs/ENGINE_COMPLETION_PLAN.md`. 2D release acceptance
is still open; full 3D remains gated on G2D. Existing 3D types and visual preview
are scaffolding, not a completed 3D runtime. Historical milestone claims below
must be checked against the authoritative plan and recorded evidence.

## Workspace crate map

| Crate | Job |
| --- | --- |
| `kiln-core` | Math, time, shared types, ECS glue, feature-gated 3D mesh/material types |
| `kiln-render` | wgpu renderer, tiers, post, 2D batching → 3D, frame graph, GPU timestamps |
| `kiln-assets` | Import, hash cache, packed archives |
| `kiln-ir` | Gameplay IR + bytecode VM |
| `kiln-script` | Text language frontend → IR |
| `kiln-graph` | Node-graph model + compile → IR |
| `kiln-runtime` | Loop, scene, input, schedule/jobs, optional audio/physics/threads |
| `kiln-editor` | Native desktop editor app (egui shell, scene view, PIE, undo) |
| `kiln-cli` | Headless build/export/pack |
| `kiln-web` | WASM export shell |
| `kiln-plugin-api` | Sandboxed WASM plugin ABI |
| `kiln-player` | Thin standalone game launcher |
| `kiln-platform` | Platform services (store, Steam, device capabilities) |
| `kiln-ui` | UI widgets and renderer |
| `kiln-input` | Input handling |
| `kiln-anim` | Animation |
| `kiln-vfx` | VFX / particles |
| `kiln-save` | Save/load |
| `kiln-updater` | Auto-updater (feature-gated stubs) |
| `kiln-ai` | AI |
| `kiln-gameplay` | Gameplay |
| `samples/` | Tutorial + sample games |

## Development commands

```text
just check    # fmt + clippy + type checks
just test     # cargo nextest
just run      # editor or demo window
just web      # wasm demo in browser
just size     # optional artifact size report; no release-size target
just assets   # import / pack
just package  # experimental binary archives; complete bundles use portable-editor
```

## Coding rules

1. Choose a primary milestone and complete a substantial connected batch. Follow the larger-session policy below; do not stop after one small step.
2. Plan ≤10 bullets covering the batch, then implement in reviewable steps.
3. Tests alongside code; `just check` must pass before every commit.
4. Small functions; clear module boundaries.
5. No new dependency without an ADR entry in `docs/DECISIONS.md`.
6. Targeted search/grep; never re-read or paste whole large files; summarize.
7. Boring, explicit Rust; no clever macros; document public items.
8. Never refactor unrelated code. Architecture changes → `DECISIONS.md` first.
9. Commit completed, reviewable batches with clear messages; related fixes can share a commit and verification run.
10. End every session by rewriting `docs/STATE.md` (never only append).
11. Resolve routine choices using the plan and existing authorization. Ask one concise question only when missing information materially blocks safe progress.
12. After 3 focused attempts on one blocker, record evidence/attempts in `STATE.md` and continue independent work. The count persists across prompts; a new prompt does not reset it.

## Larger-session policy (user-directed 2026-12-08)

- A continuation authorizes the next practical batch in the plan. Usually target
  3–5 connected deliverables, such as controls plus saved data, runtime/export
  integration, error handling and meaningful checks. This is a planning target,
  not a feature quota; one complex complete workflow can be a substantial batch.
- Finish the batch's feasible work before ending the turn. Discovery, a plan,
  one tiny fix, a passing test or a new demo alone is not the default stopping
  point. A request specifically for review/planning can finish with verified
  findings, concrete plan changes and the updated workflow.
- If only external/unavailable or exhausted gates remain, preserve PARTIAL/BLOCKED
  status and advance to the next independent Phase A work in the same session
  when useful. The user's continue/skip-blockers policy authorizes this; do not
  ask for another continuation merely to cross a milestone boundary. Keep G2D,
  G3D and publication gates intact; never turn a skipped check into a pass.
- Run focused checks while implementing, then appropriate broader checks once
  per coherent batch. Reuse unchanged matching tools/SDKs and prior unaffected
  evidence. Rebuild affected targets; do not rebuild all SDKs or repeat unchanged
  full suites after every small edit. `just check` still precedes each commit.
- Batch independent reads/checks when safe. Complete builds before GUI replays;
  run GUI/browser replays serially with isolated profiles. Preserve assertions,
  saves, recovery, SDKs and caches. Investigate observed state/persistence rather
  than increasing sleeps or rerunning the same failing action blindly.
- End with completed behavior, actual checks, deferred work and the next concrete
  batch. Measure progress by working user workflows, not commit/test/file counts.
  Details and examples: [Session workflow](docs/SESSION_WORKFLOW.md).

## Session protocol

1. Read `/AGENTS.md` and `/docs/STATE.md` first.
2. Read `/docs/ENGINE_COMPLETION_PLAN.md` for the authoritative milestone plan; older roadmap files are historical references.
3. Choose the primary milestone and next connected deliverables; apply the larger-session policy when a gate cannot be completed here.
4. Update `STATE.md` before finishing (Done / Next / Known issues).

## Do not

- Use Electron. Prefer pure-Rust native; Tauri only via ADR.
- Add engine/runtime crates until M0 is approved. (All crates now exist; new ones need an ADR.)
- Start integrated 3D before recorded G2D acceptance, or expand to unrelated phases without user authorization.
- Bypass active performance/resource budgets in `docs/BUDGETS.md` without an ADR. Package size is informational per ADR-0062.
- Commit secrets, large binaries, or generated `target/` artifacts.

## Context pointers

- Architecture: `docs/ARCHITECTURE.md`
- Active plan: `docs/ENGINE_COMPLETION_PLAN.md`
- Historical milestones: `docs/ROADMAP.md`, `ROADMAP_FULL_M14_PLUS.md`
- ADRs: `docs/DECISIONS.md`
- Budgets: `docs/BUDGETS.md`
- Handoff: `docs/STATE.md`
- Tutorial: `docs/TUTORIAL.md`
- Getting started: `docs/GETTING_STARTED.md`
- KilnScript: `docs/KILNSCRIPT.md`
- Tilemaps: `docs/TILEMAPS.md`
