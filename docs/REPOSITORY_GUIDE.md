# Repository guide

Use this page to navigate the repository without treating historical milestone
claims as current release acceptance. Cleanup is maintenance of the current
2D/A07 checkpoint; it does not start A08 or unblock 3D by itself.

## Current sources of truth

| Question | Source |
| --- | --- |
| What is required and accepted? | [Engine completion plan](ENGINE_COMPLETION_PLAN.md) |
| What is implemented versus still awaiting acceptance? | [Progress summary](PLAN_PROGRESS.md) |
| What changed in the latest session? | [Session handoff](STATE.md) |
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

The script host delegates animation/IK/fade calls to
[slice/animation.rs](../kiln-runtime/src/slice/animation.rs), tween commands to
[slice/tweens.rs](../kiln-runtime/src/slice/tweens.rs), and saves, debugging,
UI callbacks and tick scheduling to sibling modules. Shared registry argument
checks and callback command commit remain in the common host/scheduler.

## Samples and checks

`samples/` contains both instructional projects and small regression fixtures.
Do not remove a fixture solely because it resembles another: native/browser CI
may use it to isolate a particular contract.

| Purpose | Examples |
| --- | --- |
| First scene and editor workflows | `vertical_slice`, `visual2d_editor`, `physics2d_editor`, `ui2d_editor`, `audio2d_editor` |
| Scripting/graph parity | `function_calls`, `projectile_range`, `projectile_range_graph` |
| Rendering/input contracts | `world_pointer`, `parallax`, `camera_*`, `materials2d` |
| Tile/animation regression fixtures | `sparse_tilemap`, `ping_pong`, `character_states` |
| Timeline/rig/skin workflows | `authored_cutscene`, `rigged_cutscene`, `advanced_animation`, `*_tweens` |

[Native checks](../tests/native/) and [browser checks](../tests/web/) describe
actual execution. Reference-game checks also generate projects under `target/`;
retain the source generators and committed evidence summaries. There are separate
Rust sample crates as well as `kiln.toml` projects. `samples/audio` has its own
workspace/build cache; its generated cache is not game content.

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

The 2026-11-28 cleanup pruned 13 obsolete SDK copies (contracts v6–v15), freeing
639.2 MiB. Current v17 and the v16 compatibility fixture were preserved, as were
build caches and validation receipts. Local inventory:
`target/cleanup-obsolete-runtime-report.json`; archived manifests:
`target/cleanup-runtime-manifests/`. These generated inventories are not committed.

## Next cleanup batches

Continue extracting coherent inspector/host API groups from large files, one
behavior-preserving change at a time. Audit overlapping primitive types before
changing public APIs. Consolidate repeated CI scenario settings while retaining
all current assertions, artifacts and serial GUI execution. Keep historical
evidence stable and current user-facing status accurate. These are maintenance
items, not additional feature milestones or permission to retry deferred gates.
