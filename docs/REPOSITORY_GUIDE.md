# Repository guide

Use this page to navigate the repository without treating historical milestone
claims as current release acceptance. Maintenance and library foundations do not
by themselves establish release acceptance or unblock integrated 3D.

## Current sources of truth

| Question | Source |
| --- | --- |
| What is required and accepted? | [Engine completion plan](ENGINE_COMPLETION_PLAN.md) |
| What is implemented versus still awaiting acceptance? | [Progress summary](PLAN_PROGRESS.md) |
| What changed in the latest session? | [Session handoff](STATE.md) |
| How should a continuation complete more work? | [Session workflow](SESSION_WORKFLOW.md) and [agent rules](../AGENTS.md) |
| How was the December project review applied? | [Checked findings and plan mapping](REVIEW_2026_12_08.md) |
| How do I contribute or report a bug? | [Contribution guide](../CONTRIBUTING.md) and [changelog](../CHANGELOG.md) |
| Why was an architecture decision made? | [Decisions](DECISIONS.md) |
| Where is validation recorded? | [Evidence directory](evidence/) and the milestone's linked evidence |
| What is the current runtime compatibility contract? | `RUNTIME_CONTRACT` in [export.rs](../kiln-core/src/export.rs) |
| Which script calls exist? | [Shared host registry](../kiln-script/src/registry.rs) |
| How do I run checks? | [justfile](../justfile) and [CI](../.github/workflows/ci.yml) |

The old [roadmap](ROADMAP.md), [2D task plan](2D_COMPLETION_PLAN.md) and
[root M14+ roadmap](../ROADMAP_FULL_M14_PLUS.md) retain historical context. Their
old completion claims, branches and ordering do not override the current plan.
Keep evidence and decision history; correct current summaries instead of rewriting
historical results. G2D remains open and full 3D stays gated on it.

## Code map

- `kiln-core`: project/component formats, shared transforms, animation graph/skin
  data, validation and export compatibility.
- `kiln-runtime`: shared scene spawning, hierarchy resolution, animation, gameplay,
  audio/UI services and logical saves used by native and browser hosts.
- `kiln-script`, `kiln-ir`, `kiln-graph`: frontend, shared VM and graph lowering.
- `kiln-render`: sprite/triangle rendering, materials, textures and prepared views.
- `kiln-editor`: native editor, document transactions, inspector/tools and previews.
- `kiln-cli`, `kiln-player`, `kiln-web`: packaging/export and delivery hosts.
- Other workspace crates provide assets, input, audio/UI/animation helpers and
  optional gameplay/platform capabilities; their existence does not prove a
  completed production workflow. See [Architecture](ARCHITECTURE.md).

The editor's [app.rs](../kiln-editor/src/app.rs) owns shared state, construction
and window lifecycle. Its private [app/ modules](../kiln-editor/src/app/) separate
documents/commands, play sessions, interactions and GPU frame orchestration.
[Panel dispatch](../kiln-editor/src/app/panels/mod.rs) routes widgets to focused
scene, inspector, project, scripting, animation, gameplay and tool modules.

The script host delegates animation/IK/fade calls to
[slice/animation.rs](../kiln-runtime/src/slice/animation.rs), tween commands to
[slice/tweens.rs](../kiln-runtime/src/slice/tweens.rs), and saves, debugging,
UI callbacks and tick scheduling to sibling modules. Shared registry argument
checks and callback command commit remain in the common host/scheduler.

Legacy standalone animation helper types live in
[kiln-anim/compat.rs](../kiln-anim/src/compat.rs), re-exported at their original
paths. Their old field layouts remain supported. New engine ECS code should use
canonical core/runtime types rather than extend those compatibility helpers.

## Samples and checks

`samples/` contains both instructional projects and small regression fixtures.
Do not remove a fixture solely because it resembles another: native/browser CI
may use it to isolate a particular contract.

| Purpose | Examples |
| --- | --- |
| First scene and editor workflows | `vertical_slice`, `visual2d_editor`, `physics2d_editor`, `ui2d_editor`, `audio2d_editor` |
| Scripting/graph parity | `function_calls`, `projectile_range`, `projectile_range_graph` |
| Capsule/polygon authoring and physics queries | `collider_shapes`, `browser_physics2d`, `physics2d_editor` |
| Rendering/input contracts | `world_pointer`, `parallax`, `camera_*`, `materials2d` |
| Tile/animation regression fixtures | `sparse_tilemap`, `ping_pong`, `character_states` |
| Timeline/rig/skin workflows | `authored_cutscene`, `rigged_cutscene`, `advanced_animation`, `*_tweens` |

[Native checks](../tests/native/) and [browser checks](../tests/web/) describe
actual execution. Both CI backends use the same
[export catalog](../tests/exports/scenarios.json) with 23 scenarios, including
stress generation, camera variants, intermediate blends, keyboard/pointer phases
and browser-only audio assertions. The
[serial runner](../tests/exports/run_scenarios.py) preserves evidence paths and
stops at the first failure. It clears inherited per-case flags to avoid leaks.
The generated-atlas editor workflow and other widget checks remain separate.

```bash
# Inspect plans without starting a player or writing a generated project.
python3 tests/exports/run_scenarios.py --backend native --dry-run
# Run a single case; use --backend browser for browser exports.
python3 tests/exports/run_scenarios.py --backend native --case advanced_animation
# Keep local replay output separate from the catalog's CI evidence paths.
python3 tests/exports/run_scenarios.py --backend browser --case rigged_cutscene --evidence-root target/local-checks
```

Reference-game checks also generate projects under `target/`; retain the source
generators and committed evidence summaries. There are separate Rust sample crates
as well as `kiln.toml` projects. `samples/audio` has its own workspace/build cache;
its generated cache is not game content.

For current animation tools, start with [Character States](ANIMATION_STATES_2D.md),
[Cutscene Composer](CUTSCENE_COMPOSER.md), [Rig/Cue Workflows](A07_ANIMATION_WORKFLOWS.md)
and [Advanced Animation](ADVANCED_ANIMATION_2D.md).

## Generated output and retention

`target/`, nested `target/`, `.kiln-cache/`, exported archives, Python caches and
logs are ignored. Working game saves and recovery sidecars are separate user
state; do not treat them as disposable cleanup output.

Preserve the current `target/debug/web-runtime`, matching native tools, toolchain
caches and the latest previous-contract SDK used by compatibility checks. Historical
`*prior*web-runtime*` copies can be pruned once their obsolete contract is identified
from `runtime.json`; retain their small manifests and cleanup inventory. Leave
unrecognized folders untouched. Keep useful receipts/screenshots and committed
evidence summaries; no test depends on old scratch binaries remaining forever.

The 2026-11-28 cleanup pruned 14 obsolete SDK copies (contracts v2 and v6–v15), freeing
687.7 MiB. At that cleanup checkpoint, v17 and the v16 compatibility fixture were preserved, as were
build caches and validation receipts. Local inventory:
`target/cleanup-obsolete-runtime-report.json` and
`target/cleanup2-obsolete-runtime-report.json`; archived manifests:
`target/cleanup-runtime-manifests/`. These generated inventories are not committed.
The current A08 SDK is v21 for translating support and one-way character policy.
Prior v20, v19, v18 and v17 fixtures are retained at `target/a08-prior-web-runtime-v20/`,
`target/a08-prior-web-runtime-v19/`, `target/a08-prior-web-runtime-v18/` and
`target/a08-prior-web-runtime-v17/`.

## Maintenance contract

The large editor file and duplicated export scenario settings have been split
without changing feature behavior or accepting release gates. Keep future changes
inside the appropriate focused module, update a scenario once in the shared
catalog, and preserve meaningful assertions and evidence. Public compatibility
helpers remain explicit instead of being silently deleted. Review broader API
migration and performance changes as separate work, not incidental cleanup.
