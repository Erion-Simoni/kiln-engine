# A07 animation dependency safety — 2026-11-30

Maintenance on `fix/a01-ci-baseline`, after `08c1c3f`; see ADR-0121.
A07 stays PARTIAL and no later milestone or deferred gate is accepted here.

## Fixed behavior

One typed `Project::animation_clip_dependencies` index now covers scene and dormant
prefab sprites, animation state clips, blend-tree child clips, prefab resource
overrides and next-clip links. Atlas rebuilds use this index before removing a
generated clip. A graph-only/tree-only dependency can no longer be silently
removed from the project or generated PNG.

The native Animation Editor uses the project-aware rendering entry point. Delete
is disabled for clips with authored users or atlas ownership, with explanatory
hover text. Clip Undo/Redo also preserve dependencies added after a history entry.
Candidate next links are checked after history replacement, so two unused clips
can still be undone together when their internal link disappears too. Standalone
clip-panel APIs retain their signatures and cannot infer absent project context.

Prefab Apply/propagation stages all edits, then checks changed skins and unchanged
skins whose Sprite or bone Transform availability changed. Missing bones, invalid
weights and missing sprites reject before publishing scenes, definitions or cleared
overrides. Explicit Apply validates its source even when it is the only instance;
publishing a bone without Transform checks dependent source skins as well.
Unchanged legacy-invalid skins do not obstruct unrelated prefab repairs.

No dependency, save format or ABI change. Runtime contract remains v17.

## Regression evidence

Before-fix tests reproduced graph-used atlas removal, invalid prefab propagation,
missing destination bones, bone Transform removal and single-instance invalid
Apply. New coverage includes:

- Atlas build table covering graph/tree-only users in scenes and dormant prefabs.
  Rejection preserves the entire project and PNG bytes; removing the users allows
  a subsequent successful rebuild.
- Five prefab regressions, including invalid weights/geometry ownership, multi-scene
  atomic refusal, single-instance Apply, valid updates, TOML reopen and unrelated
  repairs in the presence of malformed legacy skins.
- Four headless egui input regressions actually click Delete/Undo/Redo. They cover
  sprites, graphs, trees, dormant prefabs, overrides, next links, generated ownership,
  unreferenced deletion, protected history and removal of unused linked clips.

Full locked Rust workspace: **969 tests passed**. Native Python discovery:
**55 passed**. `just check`, strict default/opt-out WASM Clippy, native tool builds
and a matching `just web-runtime` rebuild pass. Final pre-commit `just check`
also passes.

Local logs: `target/a07-deps-{assets,prefab,editor,workspace,python,quality-final,
wasm,wasm-optout,tools,web-build,precommit}.log`. Reproduced failures are in
`target/a07-deps-before-{atlas,prefab,single}.log`.

## Fresh editor/export checks

- Native skin clipboard replay passes: independent copied bones, preserved binds,
  original entities unchanged, undo/redo, empty-scene paste, save and exact restart.
- Overlapping Animation panel replay passes: a new clip is created through native
  widgets and saved while source scripts remain unchanged.
- `advanced_animation` relocated native/browser exports pass: both fade/tree
  intermediate mixes and final mesh bounds `[80,104,272,136]`.
- `rigged_cutscene` relocated native/browser exports pass: rig bounds
  `[224,104,256,136]`; browser sound starts exactly once.

Logs: `target/a07-deps-{skin-widgets,panel-widgets,native,browser}.log`;
receipts/screenshots: `target/a07-skin-clipboard/`,
`target/a07-deps-panel-origin/` and `target/a07-deps-exports/`.
All 422 local documentation links resolve; whitespace checks pass.

## Execution scope

Editor and relocated export replay receipts are under `target/a07-deps-*` and
`target/a07-skin-clipboard/`. GUI execution uses Linux Xvfb/software graphics;
browser exports use Chromium/SwiftShader. Headless egui click tests are distinct
from full native window replays. No Windows, physical hardware, performance or
complete OS authoring/reimport acceptance is claimed. External rig import and
previous A02/A03/A04 deferrals/browser stress screenshot blockers remain open.
