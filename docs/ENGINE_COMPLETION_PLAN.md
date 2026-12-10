# Kiln engine completion plan — 2D, 3D and production release

**Authoritative work plan • consolidated 2026-11-13 • baseline master `ae492f1`.**

Review/queue update **2026-12-08**, inspected source `5dc9978`. The
[review assessment](REVIEW_2026_12_08.md) separates checked findings from reported
failures and subjective ratings. The [session workflow](SESSION_WORKFLOW.md)
implements the user's larger-batch and bounded-blocker instructions.

This is the single source for future scope, ordering, status and release gates.
It supersedes the scheduling and completion claims in the planning files mapped
at the end. Those files retain historical evidence and technical detail; their
old checked boxes do not close items here. Architectural decisions remain in
[DECISIONS.md](DECISIONS.md); measured budgets remain in [BUDGETS.md](BUDGETS.md).

## 1. What finished means

A developer can build, debug, save, reopen and ship original 2D and stylized 3D
games through the editor and supported scripts/graphs, without modifying engine
Rust or hand-repairing project manifests for ordinary tasks. Exported games run
without the repository, editor or Rust toolchain. Documented features survive
project upgrades, error recovery and supported target/device changes.

“Finished” is a supported production release with a bounded feature contract,
not an obligation to reproduce every Unity/Godot/Unreal feature. Advanced research
and optional platform integrations remain explicitly tracked after the core gates.

- **G2D — dependable 2D release:** A01–A15 accepted; Windows/Linux editor and
  native games plus browser games validated. Full 3D implementation stays paused
  until this gate passes. Existing preview visuals/types do not establish 3D readiness.
- **G3D — playable 3D editor:** G2D plus B01–B09 accepted; a complete small 3D
  game can be authored, debugged, saved and exported through the real editor.
- **GPROD — finished core engine:** G3D plus B10–B13 and C01–C06 accepted;
  production asset, team, QA, compatibility, accessibility and release workflows work.
- **GPLATFORM — original full-platform ambition:** GPROD plus D01–D04 accepted;
  macOS, Android, iOS and handheld support have real target evidence. Do not
  advertise this broader completion until those gates pass.
- **Optional extensions:** D05–D08 and R01–R08. Each needs an explicit product
  decision and its own acceptance; they do not silently block the core release.

**Scope reconciliation:** older M18/M26/M61 plans coupled mobile to earlier
release numbers; the newer Task 9 plan explicitly defers mobile breadth. This
plan keeps that newer ordering, retains all mobile work under GPLATFORM, and
uses named gates instead of claiming the old version numbers are already earned.
No required item may be moved to optional merely to obtain a green gate; record
any later scope change and its rationale in an ADR and this file.

**Owner decisions preserved:** no package/release-size target or ceiling; MIT OR
Apache-2.0 remains settled. Memory, startup, frame-time and bounded-input goals
remain active. No new engine dependencies or architecture changes without an ADR.
This document authorizes planning, not publication, paid services or SDK agreements.

## 2. Verified starting point and status rules

The reviewed master includes editor-authored Emberwatch, Skybridge and Switchyard,
shared source editing, Quick Actions, scene history, prefabs, Rapier 2D physics,
cameras, sprite clips/tilemaps/particles, saved UI/audio/settings and actual exports.
Existing local evidence for the identical source tree records 700 Rust tests,
29 Python tests, three real authoring replays, six exports and native/browser play.
See [integration evidence](evidence/task9-games/merge-validation.json).

Latest public observations from the 2026-11-13 review:

| Check | Source | Observed result |
| --- | --- | --- |
| [General CI](https://github.com/Erion-Simoni/kiln-engine/actions/runs/43405013257) | ae492f1 | Failed |
| [Release candidate](https://github.com/Erion-Simoni/kiln-engine/actions/runs/43405013163) | ae492f1 | Failed |
| [Windows candidate](https://github.com/Erion-Simoni/kiln-engine/actions/runs/43405013305) | ae492f1 | Passed |
| [Reference games](https://github.com/Erion-Simoni/kiln-engine/actions/runs/43404644543) | f7c8f9d, merged into master | Failed |

Failure causes were not established: additional job-detail retrieval hit an
automatic-approval service usage limit. Refresh conclusions before implementing
A01. A previously passing candidate does not validate newer source.

Statuses below: **PARTIAL** = useful implementation/evidence exists but listed
acceptance remains open; **PLANNED** = not accepted as an integrated workflow;
**BLOCKED** = a named external prerequisite is missing; **ACCEPTED** requires
recorded evidence. An isolated library, stub, panel or design is not acceptance.
Every unchecked deliverable is work to verify or complete, not a claim its
entire implementation is absent. No release gate is currently accepted.

## 3. Execution and evidence contract

Choose a primary milestone and complete a substantial connected batch, normally
3–5 deliverables spanning a useful authored/runtime/export workflow. A complex
workflow can be one batch; the target is not a feature quota. Split large items
into reviewable substeps without ending a prompt after each small fix.
Reuse existing implementations and tests before replacing systems. Dependencies
below are minimum prerequisites; listed phase order is the default work order.
Each milestone gets an owner when started, a branch/source SHA and an evidence row.

When only unavailable/exhausted acceptance checks remain, keep their status and
continue independent Phase A work, including the next milestone where useful,
under the user's continue/skip-blockers authorization. Three focused attempts
per blocker persist across prompts; retry needs new evidence or a changed
prerequisite. G2D/G3D and publication gates remain intact. Batch focused/broader
verification and reuse unchanged matching tools per [session policy](SESSION_WORKFLOW.md).

For every milestone:

1. State the supported authoring/runtime contract and any migration before coding.
2. Implement editor, serialization, runtime and export paths together where relevant.
3. Add meaningful failure/regression tests; run `just check` before every commit
   and appropriate `just test` cases. Test feature-off and target builds affected.
4. Exercise real widgets and the exported game, including save/reopen and errors.
   Headless model tests do not establish GUI or physical-device acceptance.
5. Record source/tool versions, commands, nonzero test counts, screenshots/replays,
   OS/GPU/driver, resource measurements, limitations and artifact identities.
6. Mark ACCEPTED only when all required targets pass. Retain failed/unrun results;
   do not remove assertions or silently substitute synthetic state for gameplay.

Use Windows/Linux/macOS native runners for claimed native platforms; browser
acceptance names browser/version/backend. Include focus loss, resize, DPI changes,
controller/audio availability, suspension and device loss where applicable.

Performance goals come from current BUDGETS.md: record median and tail frame
latency, CPU/GPU/script/physics cost, startup, RAM/VRAM and allocations against a
specified scene, resolution and tier. Preserve the existing startup and frame
budget goals; set missing workload-specific budgets before optimizing. Treat
Intel HD 520/i7-6600U as a candidate Low reference until measured. Do not promise
that every 3D effect works on it. Lower tiers need explicit supported fallbacks.
Package bytes may be reported, but never used as a completion ceiling.

Evidence ledger template (one row per accepted substep/target):

| Milestone | Source SHA | Target/device | Commands and actual outcome | Evidence | Remaining limitations | Status |
| --- | --- | --- | --- | --- | --- | --- |
| A01–R08 | Unassigned | Unmeasured | Not run for this plan | Link when executed | Explicitly list | Open |

## 4. Phase A — finish the 2D engine

### A01 — Restore trustworthy CI and baseline

**Status:** ACCEPTED (configured baseline on `6de428b`, 2026-11-15). **Depends on:** None.

**Current-source regression follow-up, 2026-12-08:** historical baseline acceptance
does not validate later commits. GitHub job metadata confirms failed atlas recipe
steps in native/browser CI on `0e9dcd6`, failed reference-game authoring on that
source, and an artifact-probe download failure on `5dc9978` before candidate
building. The exact traceback causes reported in the supplied review need a
source-pinned reproduction/log before a fix is selected; current CI/reference
runs were still pending when checked. Track these as open A01/A03/A07/A14 work,
preserving strict assertions and prior attempt limits. See
[RV02/RV03 evidence](REVIEW_2026_12_08.md#hosted-checks-observed).

- [x] Diagnose current CI/release/reference-game failures; repair causes without weakening checks. Run reference-game authoring/export/play acceptance on master and relevant pull requests. Align native, audio, WASM, feature-off and browser gates; detect stale/mismatched runtime bundles.
- [x] **Acceptance:** A fresh source revision passes required hosted checks, all three game replays and artifact verification; deliberate exporter failures still fail visibly.

**Progress 2026-11-13:** repaired reproducible documentation build failures and
stale saved-UI/native/browser export smoke interactions; promoted reference-game
checks to master/main and pull requests. Local strict checks, 700 Rust tests,
29 Python tests and the three repaired UI smokes pass. See
[A01 repair evidence](evidence/A01_CI_BASELINE.md). Hosted failures, complete
three-game rerun and artifact verification remain open; A01 is not accepted.

**Second batch 2026-11-13:** moved cargo-dist configuration into supported metadata;
validated three desktop plans and experimental-archive scope; repaired upload path,
CI tool/dependency pins and fix-branch triggers; bounded replay cleanup with two
child-process regressions. Fresh matching tools authored/exported all three games;
settled Input Rebinding panel capture repairs the Skybridge replay race. All six
native/browser games pass victories and persistence checks; see
[reference-game record](evidence/A01_REFERENCE_GAMES.json). Full
archive builds, fresh hosted/candidate verification and physical targets remain open.

**Third batch 2026-11-13:** fresh hosted docs/tests/native-UI checks passed on
aeda8dd; archive failure exposed a masked installer HTTP 404 and missing dist
profile. Corrected platform-native install assets/version checks, added the profile,
kept independent archive diagnostics and enabled candidate workflows on fix branches.
Full moved-editor integrity/template/export/relocated-play acceptance passes; see
[portable acceptance](evidence/A01_PORTABLE_ACCEPTANCE.json). Fresh hosted archive
and candidate outcomes remain required before A01 acceptance.

**Fourth batch 2026-11-13:** source 4b7f488 passes full hosted general CI,
including actual Linux/Windows/macOS archive builds and native/browser/portable
checks; Windows candidate and origin attestation also pass. The reference-game
run fails in authoring/export; its exact exception is not yet available. Linux
candidate remains in progress. See [hosted snapshot](evidence/A01_HOSTED_STATUS.json).
Replay now waits for rendered panels and exact saved input postconditions, and
publishes specific, escaped failure annotations/diffs. These synchronization and
diagnostic repairs require a fresh hosted rerun; A01 remains PARTIAL.

**Fifth batch 2026-11-13:** 4b7f488 Linux candidate also passed. Source 4285924
has green general CI, but the reference-game annotation identifies a timeout after
Emberwatch's successful native export, before expected overwrite rejection. Export
buttons now use separated hover/press/release events, matching the passing native
smoke; focused local authoring/export checks pass for all three games. The change
still requires hosted confirmation. The independent A02 recovery substep below is
implemented and tested under ADR-0079; broader gates remain open.

**Sixth batch 2026-11-14:** source 16b0e7b passes general CI and the Linux
candidate. Reference authoring now identifies Skybridge's first input binding;
Windows capture selected a tiny helper before the main client was ready. Held
binding presses and largest-valid-client selection repair those specific paths,
with regression coverage. Fresh matching-source hosted results remain required.

**Seventh batch 2026-11-14:** current `3efb687` Windows candidate and reference
games passed, but general CI still timed out opening the floating source editor.
Delaying the first render locally reproduced lost default-tab close clicks and
the same timeout. Startup now observes the painted menu before closing tabs and
holds menu clicks across frames; native CI retains a real delayed-render
regression. [Evidence](evidence/A01_EDITOR_STARTUP.md). Matching hosted
confirmation remains required; A01 stays PARTIAL.

**Resumed verification 2026-11-15:** `6de428b` passed matching general CI
43606018834, reference games 43606018842 and Linux candidate 43606018785,
including release replay/payload comparison, clean Ubuntu acceptance and origin
attestation. The startup repair is confirmed remotely. Local three-game exports
and portable acceptance also passed. Resource-contention-sensitive graph-dialog
and physics-capture failures were observed locally; physics passes in isolation,
and unverified graph changes were reverted. Both unchanged flows pass in isolated
serial reruns, matching hosted CI. Windows candidate was path-filtered for this change and was not a required triggered check;
prior-source candidate evidence is not promoted. A01's configured baseline is
ACCEPTED on `6de428b`; parallel local GUI/build/export execution and physical-device
certification are not inferred. See [resumed validation](evidence/A01_RESUMED_VALIDATION.md).

### A02 — Durable projects, scene editing and recovery

**Status:** PARTIAL. **Depends on:** A01.

- [ ] Finish full create/open/save/save-as, scene tabs, hierarchy, multiselect, local/world move/rotate/scale, snapping/alignment, copy/paste, lock/hide and undo workflows.
- [x] Recover unsaved script buffers alongside project drafts; preserve guarded saves and external edits. Versioned sidecars read legacy snapshots, keep newer saved projects, and require explicit discard. See [recovery contract](SCRIPT_RECOVERY.md).
- [ ] **Acceptance:** Author two scenes through widgets, edit/reparent/duplicate/delete, undo/redo, force-close and recover, then restart and compare every supported property/reference. Original files survive failed writes.

**Recovery substep 2026-11-13:** implemented under ADR-0079 while A01 hosted
verification continues. Source drafts restore without writing files; guarded saves
preserve external edits, newer manifests keep their saved scenes, and legacy/corrupt
snapshots are handled explicitly. Real 30-second autosave/force-crash/restart,
Restore/Save, Escape, recovery Discard, normal exit Cancel/Discard and unsupported
snapshot preservation pass. [Evidence](evidence/A02_SCRIPT_RECOVERY.md). The full
two-scene/gizmo/selection/undo acceptance above remains open.

**Authoring batch 2026-11-14:** entity clipboard transactions capture selected
subtrees, retain detached world poses and supported components, remap parent/joint/
prefab-instance IDs, and paste once into scene history. System clipboard output
is now handled. Two-scene widget Copy/Paste, undo/redo and save/restart pass.
Manifest saves detect external edits/deletion/corruption before writing; Save As
refuses another existing manifest. Lock/hide, alignment and the full combined
transform/recovery acceptance remain open. See [batch evidence](evidence/A02_A04_AUTHORING.md).

**Scene-controls batch 2026-11-14:** added saved/inherited editor lock/hide,
command guards, viewport sprite picking and marquee, and one-command world-position
alignment. Real two-scene selection/copy/alignment/undo, hidden-in-Edit/visible-in-
Play, locked drag rejection, forced crash/recovery and restart comparison pass.
Workspace flags survive prefab propagation. Windows candidate now passes on
27fa148, but matching general CI/reference results failed and remain under repair.
A02's broad cross-platform acceptance is still open; see STATE.md for current work.

**Transform snapping checkpoint 2026-11-15:** Snap now covers 15° world rotation
and proportional uniform scale in 0.1 steps, in addition to the configured move
grid. Real widget acceptance verifies each gesture's Undo/Redo, Escape cancellation,
Snap-off continuous scaling, copying into a second scene, an unsaved inspector
scale edit, real-timer autosave/forced-crash recovery and exact project restart.
Math and editor integration checks pass; CI retains the new acceptance evidence.
Local-axis viewport tools and broader combined/cross-platform acceptance remain
open. [Evidence](evidence/A02_TRANSFORM_SNAP.md). A02 remains PARTIAL.

**Local move-axis checkpoint 2026-11-15:** enabled World/Local selection, shared
projected handle drawing/hit testing, constrained X/Y movement and free-center
dragging. Local handles use the entity's world orientation (including parents),
with snapped displacement; World handles use absolute grid snapping without moving
the constrained perpendicular coordinate. Real widgets verify both orientations,
constraints, snap semantics, history/cancel and exact restart. Parented-child
world/local storage integration and prior two-scene snapping/recovery pass.
[Evidence](evidence/A02_LOCAL_AXES.md). Combined hierarchy/property and cross-platform
acceptance remain open. Prior-source `20ab011` general CI hit the known graph
widget timeout; its Windows candidate passed. A02 remains PARTIAL.

**Hierarchy checkpoint 2026-11-15:** replaced the flat entity list and inert
expanders with a stable Parent-link tree, real folding, search with ancestor
context and branch-state preservation during same-scene edits. Dropping onto the
SCENE header detaches through the existing world-pose-preserving command. Real
widgets combine duplicate, nontrivial reparent/property edits, detach, Delete/Undo,
two-scene subtree copy, negative local-property autosave/crash recovery and exact
restart. Existing clipboard and scene-controls regressions pass. Full property/
cross-platform acceptance and the known hosted graph-dialog timeout remain open.
[Evidence](evidence/A02_HIERARCHY_TREE.md). A02 remains PARTIAL.

**Authoring-dialog reliability followup 2026-11-15:** reproduced a real graph
parameter window being obscured when its containing floating graph panel is
raised. The new deterministic hit-test regression fails before the fix and passes
with parameter editors in the foreground. Host-picker replay waits for measured
dialog/menu states without weakening source/gameplay/history assertions. Two fresh
native/browser graph authoring and save-restoration runs pass. Matching hosted
confirmation remains open; this fixes an editor interaction defect, not an A04
feature or completion gate. [Evidence](evidence/A02_GRAPH_DIALOG_LAYERING.md).

**Save As reliability checkpoint 2026-11-15:** failed copies retain the form,
destination and inline error for retry or Cancel/Escape. Successful copies rebuild
the active hierarchy. Save As now requires Save/Revert of dirty source instead of
implicitly writing it before a possible copy failure. Real widgets verify occupied
destination and staged symlink failures, byte preservation, cleanup, cancelled
scene/source drafts, corrected retry, copied-project editing and exact restart.
Source-guard and lifecycle integration checks pass. Broader A02 and matching hosted
acceptance remain open. [Evidence](evidence/A02_SAVE_AS_RETRY.md).

**External-manifest rescue checkpoint 2026-11-15:** fixed Save As failing when
the loaded manifest had been deleted. Resource copying excludes the old manifest
entry by filename under the canonical source root and writes the in-memory draft
into the copy. Disk regression fails before/passes after; linked resources remain
rejected. Three real widget cases verify normal Save rejection after deletion,
corruption or external edits, Escape retaining the draft, successful Save As,
original/resources preservation, continued copy editing and exact restart.
[Evidence](evidence/A02_MANIFEST_RESCUE.md). Source resources must remain available;
full A02/cross-platform acceptance stays open. Prior-source Linux candidate failed
artifact preflight before application build; matching hosted rerun remains needed.

**Parented selection checkpoint 2026-11-15:** clearing the last hierarchy
selection now clears the inspector/gizmo target. Shared group transforms update
selection roots, preserving selected descendants’ exact local documents. Real
widget coverage verifies descendant-first selection, move/rotate/scale, one-step
undo/redo, cancellation, retained selection and exact restart; CI retains evidence.
See [parented selection evidence](evidence/A02_PARENTED_SELECTION.md). A02 remains
PARTIAL; full component/property coverage and cross-platform acceptance remain.

**Floating-panel replay checkpoint 2026-11-15:** reproduced the hosted Skybridge
missing-animation failure locally. The shared observer now waits for settled
rendered panel geometry and verifies the origin after a drag before targeting
widgets. Skybridge authoring again matches its complete checked-in project;
no property assertions were weakened. See [replay evidence](evidence/A02_PANEL_REPLAY.md).
This reliability repair does not close A02's remaining breadth or acceptance.

**Scene-settings checkpoint 2026-11-15:** scene name/script, camera and nested-link
edits now share scene-scoped undo/cancel history; camera-only changes mark tabs
dirty and Discard restores saved camera presence/value. Nested selection is explicit,
link changes refresh the preview, and composition controls respect Play/project
operation guards. Real widgets verify complete settings Undo/Redo, camera cancellation,
two-scene composition/offset/remove preview, real-timer camera-only crash recovery
and exact restart. [Evidence](evidence/A02_SCENE_SETTINGS.md). Broader combined
property coverage and cross-platform acceptance remain open; A02 stays PARTIAL.

**Nested-identity protection checkpoint 2026-11-15:** reproduced nesting/saving
ambiguous entity IDs. New links validate affected ancestor compositions atomically;
legacy ambiguous roots keep authored data and cannot target arbitrary inspector/
gizmo handles. Before/after disk and real-widget regressions pass. Valid distinct-ID
composition remains functional. [Evidence](evidence/A02_NESTED_IDENTITY.md).
Scoped/repeated instances remain open; this protection does not close A02.

**Entity-reference checkpoint 2026-11-15:** deletion refuses dangling joint/camera
dependencies in containing compositions and preserves history on failure. Joint
Add/Set validate unique endpoints; the inspector supports retained invalid drafts,
explicit single-command Apply and Cancel. Generic errors stay above floating panels.
Before/after regressions and real widgets verify reference resolution, safe deletion,
history and exact restart. [Evidence](evidence/A02_ENTITY_REFERENCES.md). Full A02
acceptance and matching hosted checks remain open; prior-source CI failed local axes.

**Centered-error replay checkpoint 2026-11-17:** reproduced current-source hosted
manifest-rescue failure: the replay searched the old error-window location after
the production dialog was centered. Both rescue and reference-deletion tests now
share the centered screen observer, with negative controls and unchanged project/
resource/history assertions. All three rescue cases pass locally; matching hosted
confirmation remains required. [Evidence](evidence/A02_CENTERED_ERROR_OBSERVER.md).
A02 stays PARTIAL; this reliability repair does not close broader authoring gates.

**Copied-joint reference checkpoint 2026-11-17:** clipboard/duplicate and prefab
placement/Revert now validate staged joint references before publishing history.
Unique nested endpoints work, ambiguous/missing references fail atomically, and
joint self-references follow the copied owner ID. Real two-scene widgets combine
failed/successful paste, one-step history, real-timer crash recovery and complete
project restart; prefab disk/runtime checks pass. [Evidence](evidence/A02_COPIED_JOINT_REFERENCES.md).
A02 remains PARTIAL; this does not complete nested prefab/variant production workflows.

2026-11-18 replay checkpoint: complete floating-panel headers now distinguish a
foreground animation panel from an exposed enlarged source header, settle both
position and width, and use separate pointer/down events. A controlled previous-
helper failure now passes; 49 Python checks and all three exact authoring/six
export replays pass locally. CI includes the overlap widget regression. Matching
hosted checks and broader acceptance remain open; A02 stays PARTIAL.
[Evidence](evidence/A02_COMPLETE_PANEL_HEADERS.md).

2026-11-18 combined-oracle checkpoint: recovery now compares the complete project
against a precrash expected document and preserves script bytes in the two-scene
hierarchy widget flow. Headless acceptance preserves all 12 component variants,
cameras and references through projection/history/recovery/restart. Both layers
pass locally; every-field widget and cross-platform acceptance remain open.
[Evidence](evidence/A02_COMBINED_PROPERTY_ORACLE.md). A02 stays PARTIAL.

### A03 — Assets, sprites and prefab production workflow

**Status:** PARTIAL. **Depends on:** A02.

- [x] **RV01 archive software contract (ADR-0134; see checkpoint below):** validate V1/V2 headers/metadata/table and entry ranges against the actual file before extraction/allocation; checked offsets/conversions, bounded metadata/counts/per-read allocations, normalized unique paths and an explicit overlapping-entry policy. Cover metadata, buffered and mmap readers plus changed/truncated files. Preflight pack inputs and publish through an atomic temporary-file replacement so errors preserve existing archives; verify copied sizes and field-width limits. Add adversarial fixtures and ordinary packed export round trips. Large valid payloads need a streaming/bounded-read strategy; parser memory bounds are not a blanket package-size ceiling. Source finding is confirmed by inspection, not a reproduced exploit. See [RV01](REVIEW_2026_12_08.md#archive-boundary-rv01).

- [ ] Complete stable IDs/dependency tracking, search/filter/previews, import/reimport/file-change detection, rename/move, missing/duplicate diagnostics, atlas packing, slicing/pivots and platform import presets. Verify nested prefabs, variants, override apply/revert and reference-safe propagation.
- [ ] **Acceptance:** Reimport renamed art used by prefabs in multiple scenes; retain overrides and IDs, rebuild an atlas, reopen and export with identical intended visuals and no stale references.

**Archive-boundary checkpoint 2026-12-08:** V1/V2 framing, normalized unique keys,
metadata/index/range/overlap validation, pinned readers, bounded extraction,
streaming copy and atomic pack publication are implemented. Eager-player resource
budgets are shared with native export so unsupported resources refuse publication.
Generic packing/streaming has no archive-size ceiling; format/runtime stays v25.
Safe adversarial, sparse, mmap, failure-preservation and real CLI tests pass.
The native atlas replay also now waits for persisted source/bake state and the
prior blue scene before comparing rebuilt green pixels; original assertions stay.
A03 remains PARTIAL: prior identity/override/crash-transaction and cross-platform
acceptance gaps are retained. See [archive guide](ARCHIVES.md) and
[evidence](evidence/A03_ARCHIVE_BOUNDARIES.md).

**Asset batch 2026-11-14:** project-file polling refreshes browser listings,
previews and rendered PNGs while retaining the selected preview/filter and project
asset IDs. Recovery/export outputs are excluded. Atlas placement is now shared by
fit validation, pixel copy and UVs, with atomic rejection, image/name validation and
fallible allocation. Pixel/preview tests and actual rendered reimport pass.
Polling uses size/mtime; content-preserving metadata changes, the complete renamed-
prefab/atlas/export workflow, platform presets and nested/variant acceptance remain
open. See [batch evidence](evidence/A02_A04_AUTHORING.md).

**Resource/import batch 2026-11-14:** one typed reference visitor now covers
prefab overrides, clips, tilesets, scripts, fonts, audio and shader/material
textures. Stable IDs move with references. Import defaults and separate target
presets persist through real widget rename/save/restart; background diagnostics
report missing dependents and duplicate IDs/content. Fixed a real GPU preview
lifetime crash and hidden import controls. Nested/variant prefab and integrated
atlas rebuild/export acceptance remain open. See
[checkpoint evidence](evidence/A03_A04_RESOURCE_TOOLS.md).

**Source-module refactor 2026-11-18:** source cards now support Move / Rename.
Caller imports and moved-file relative imports update with typed manifest paths
and stable IDs; clean open buffers retarget and dirty buffers block moves. Staged
publication rollback, runtime import compilation, complete source restart, and
real widget moves pass; full Rust workspace has 790 passing tests. Process-crash
atomicity across source moves and manifest Save remains open. Nested/variant,
atlas and combined visual acceptance remain open; A03 stays PARTIAL.
[Evidence](evidence/A03_SOURCE_MODULE_MOVES.md).

**Saved atlas checkpoint 2026-11-18:** recipes now build/rebuild ordinary PNGs and
named static clips, survive source moves/reopen, and rebuild current art in native/
browser export staging without changing authoring files. Actual widget art moves,
rendered color changes, stable IDs/regions, portable editor exports and relocated
native/Chromium pixels pass. Central asset allocation also avoids reused saved IDs
and orphaned import presets after project load. Full workspace: 797 tests pass.
Nested/variant and combined prefab/multiple-scene acceptance remain open; generated
PNG/manifest crash atomicity is separate. A03 stays PARTIAL.
[Evidence](evidence/A03_SAVED_ATLAS_RECIPES.md).

**Interrupted atlas checkpoint 2026-11-19:** bounded provenance allows explicit
Open and autosave Restore to reconstruct the selected known-generated PNG without
changing original art or the saved manifest. Save's disk-conflict check remains
read-only; Save As and native/browser export normalize isolated copies. Real
pre-autosave crash and timer-snapshot Restore/Save/restart widgets pass, including
whole-project/PNG equality and rendered pixels. Full workspace: 804 tests pass.
This supersedes the atlas interruption limitation above. General source/multi-file
crash transactions, nested/variant prefabs and combined acceptance remain open.
A03 stays PARTIAL. [Evidence](evidence/A03_ATLAS_CRASH_RECOVERY.md).

**Prefab texture persistence 2026-11-19:** explicit texture clears now remain
separate from inheritance through TOML project saves and JSON recovery. Legacy
path/null input remains supported; invalid values are rejected. Headless two-scene
capture/save/recovery/move/propagation/Apply/reopen proves the clear survives while
inherited paths update. Nested/variant and combined visual acceptance remain open.
A03 stays PARTIAL. [Evidence](evidence/A03_PREFAB_TEXTURE_PERSISTENCE.md).

**Prefab joint propagation 2026-11-19:** Apply and definition propagation now remap
joint owner references between template and each instance and validate changed
endpoints in the staged destination compositions. Missing/ambiguous targets reject
atomically; unique nested targets and unchanged legacy joints remain supported.
Apply uses current captured edits. Six headless regressions cover saved/reopened
and runtime-spawned identities; broader GUI/nested-variant acceptance remains open.
A03 stays PARTIAL. [Evidence](evidence/A03_PREFAB_JOINT_PROPAGATION.md).

**Sprite geometry overrides 2026-11-19:** width, height and draw layer now capture
as sparse per-instance overrides and survive project/recovery persistence, cross-
scene Apply and live refresh. Per-property inheritance and one-command Revert with
exact Undo/Redo pass headless. Runtime contract `kiln-authoring-v3` rejects stale
native/browser parsers. Material/clip and arbitrary component overrides, nested/
variant semantics and combined visual acceptance remain open. A03 stays PARTIAL.
[Evidence](evidence/A03_PREFAB_SPRITE_GEOMETRY.md).

**Sprite resource overrides 2026-11-20:** material and animation-clip assignments
and explicit clears now persist independently through capture, TOML/JSON recovery,
cross-scene Apply and live refresh. Revert/Undo/Redo and inherited-value refresh
have headless coverage. Atlas clip removal guards include dormant override links.
Runtime contract v4 rejects older parsers. Arbitrary component overrides, nested/
variant semantics and combined visual acceptance remain open. A03 stays PARTIAL.
[Evidence](evidence/A03_PREFAB_SPRITE_RESOURCES.md).

### A04 — General scripting, graphs and real debugging

**Status:** PARTIAL. **Depends on:** A02.

Execution policy (user-directed 2026-11-24): make at most three focused attempts
on a blocked step/check, record its failure and move to the next feasible step.
Skipped checks remain incomplete; do not repeat an unavailable acceptance gate
indefinitely or label a deferred milestone complete.

- [ ] Retain shared host registry, lifecycle/events/signals, functions/modules/collections and runtime entity APIs. Complete for/while loops, dictionaries, enums/structured values, documented global-state rules, timers/delayed execution and bounded coroutine scheduling; extend existing language constructs rather than duplicate them. Add highlighting, completion/docs, project search, formatter and source navigation; source breakpoints, statement stepping, stack/locals/watches. Wire editable graph pins/connections, compile diagnostics and runtime value inspection to the same semantics. Specify safe reload/restart and script budgets.
- [ ] **Acceptance:** Build a new enemy/projectile/trigger game using scripts and an equivalent graph; debug an imported function, stop infinite work with a useful diagnostic, and reproduce source/export behavior without engine edits.

**Scripting batch 2026-11-14:** scoped counted loops and bounded first-class
dictionaries share the existing IR/host registry and typed saves/preferences.
Added lossless syntax colors and a searchable built-in reference. Bytecode steps
now execute; resume, locals, call-depth stepping and per-execution/single-step
budgets have regression tests. The actual live gameplay debugger still needs
source breakpoints, imported function frames and watches. Enums, scheduling,
completion/search/format/navigation and graph authoring/inspection acceptance
remain open. See [language contract](KILNSCRIPT.md) and
[batch evidence](evidence/A02_A04_AUTHORING.md). A02–A04 remain PARTIAL.

**Source/scheduling batch 2026-11-14:** qualified enums, cooperative staged tasks
and one-shot game-time timers use the shared VM and existing typed saves. Added
indent formatting, shared-registry call insertion, bounded saved-project search
and literal function navigation. Browser movement passes using editor-authored
enums/tasks/timers/dictionaries/loops; save/restart and invalid input regressions
pass. Runtime identities now reject stale same-version language/project contracts.
This does not supply automatic stackful continuations, live source breakpoints,
imported frames/watches or complete graph authoring. Those and the new equivalent
script/graph game remain required. See [checkpoint evidence](evidence/A03_A04_RESOURCE_TOOLS.md).

**Graph batch 2026-11-14:** replaced hashed/stub host calls with bounded lowering
through the ordinary source compiler/shared registry. Wired the actual node/pin
editor, guarded single-file visual resources, parameter Cancel/Delete, graph history,
one-gesture dragging, scene assignment and actual node-value inspection. Real widget
save/restart, native gameplay and browser save/restore pass; graph/text movement and
logical-save parity pass. Source debugging and the required new equivalent game
remain open; see [graph evidence](evidence/A04_GRAPH_WORKFLOW.md).

**Shared dependency checkpoint 2026-11-23:** graph code generation now emits one
lazy case per reachable node, removing exponential source duplication on shared
inputs. Existing side-effect order, trigger/branch laziness and inspection state
remain covered. Maximum depth 64 executes; depth 65 rejects. Guarded v1 loading
preserves existing visuals and oversized drafts; explicit visual save upgrades
to v2. This is an A04 compiler fix, not completion of equivalent-game/debugger
acceptance. [Evidence](evidence/A04_SHARED_GRAPH_DEPENDENCIES.md).

**Equivalent-game checkpoint 2026-11-24:** source-only script and editable graph
projectile range now cover a moving enemy, input-controlled projectile, actual
sensor hit/despawn and downstream victory trigger. Text/graph fixed-tick gameplay
and logical-save victory outcomes pass. This exposed and fixed same-tick update
after collision-time self-despawn and graph equality's numeric-only pin mismatch.
Exact resumed physics poses diverge; that check is recorded blocked and work
continues under the user's skip policy. Full debugger/production acceptance remains
open. [Evidence](evidence/A04_PROJECTILE_RANGE.md).

**Expression-watch checkpoint 2026-11-24:** live watches accept bounded read-only
expressions over allocated locals, explicit slots, instance state and shared game
data. An isolated host/VM uses normal compiler/operator semantics and shared pure
container reads. Mutations/statements reject and gameplay state/allowance remain
unchanged. Active lexical scopes, source breakpoints and statement continuation
remain open. [Evidence](evidence/A04_EXPRESSION_WATCHES.md).

**Lexical inspection checkpoint 2026-11-24:** compiler metadata tracks initialized
binding lifetimes through blocks, loops and functions. The live debugger filters
to the current frame before preview bounds; active:NAME and scope(name) watches
resolve strict lexical bindings, including loop shadowing. Allocated inspection
remains available after completion. Source breakpoints and scheduler statement
continuation remain open. [Evidence](evidence/A04_LEXICAL_SCOPES.md).

**Source continuation checkpoint 2026-11-24:** actual scene/attachment VMs now
suspend at mapped imported source statements and resume the same tick/callback,
preserving stacks, locals, events, input, time and remaining budgets. Source-line
breakpoints, statement-enter stepping and Restart rebinding are wired to the live
editor. Unfinished logical saves reject; Stop abandons pending commands. Saved-screen
UI dispatch remains atomic. The widget replay observed functional stops/stepping
but failed its setup-baseline assertion after the third attempt; that gate is
recorded incomplete and not retried. Under the user's skip policy, proceed next
to independent A05 work with A04 still PARTIAL and its remaining acceptance deferred.
[Evidence](evidence/A04_SOURCE_CONTINUATION.md).

**Safe restart checkpoint 2026-11-21:** user deferred remaining A03 acceptance and
moved to A04. Saved-source Restart now prepares the replacement VM/world/camera
before stopping the current run, requires dirty source saved/reverted, and preserves
the current run on loading/compile/camera failure. Fresh reset/persistence behavior
is specified. Headless imported-function failure/retry and camera/source guards
pass; live source debugging and the equivalent-game acceptance remain open. A04
stays PARTIAL. [Evidence](evidence/A04_SAFE_RESTART.md).

**Live local inspection 2026-11-23:** paused/error Debugger inspection now reads
actual scene and attached VMs, including named allocated locals, instruction and
mapped source origin. Bounded previews avoid container traversal. Imported-function
failure, runaway-loop budget, per-instance values and truncation regressions pass
headless. These are allocated slots, not active lexical frames; source breakpoints,
statement stepping, watches and equivalent-game acceptance remain open. A04 stays
PARTIAL. [Evidence](evidence/A04_LIVE_VM_LOCALS.md).

**Live data watches 2026-11-23:** actual scene/entity VMs support read-only slot,
unique allocated-name and state selectors with bounded nested data lookup. Live
Debugger adds/removes watches and inspects only while paused/errored. Ambiguity,
invalid paths and bounds return errors without expression/host execution. Runtime
regressions pass; arbitrary expressions, active frames, source breakpoints, statement
stepping and equivalent-game acceptance remain open. A04 stays PARTIAL.
[Evidence](evidence/A04_LIVE_DATA_WATCHES.md).

**Shared gameplay budget 2026-11-23:** fixed per-invocation allowance multiplication
across scene/entity/lifecycle/UI callbacks. One configurable aggregate pool resets
per tick; individual loop guards remain. Tests cover root/entities, signals,
collisions, paused UI, reset, cleanup, accounting and persistence; Debugger shows
usage. Actual Linux widgets verify budget failure, real local watches and corrected-
source Restart with unchanged manifest. Runtime contract v5 rejects older enforcement
policy. This is not a physical frame-time claim or state rollback. A04 stays PARTIAL; source continuation/debug and
full equivalent-game acceptance remain open. [Evidence](evidence/A04_SHARED_SCRIPT_BUDGET.md).
[Consolidated A02–A04 progress](PLAN_PROGRESS.md).

**Callable bodies/imported frames 2026-11-23:** fixed per-call-site body/local
expansion; valid reuse-heavy source now compiles compactly. Source functions use
actual Call/Return, with static recursion/transitive depth guards and raw VM depth
protection. Live debugger shows real imported call sites/current function and local
ownership. Old function-layout snapshots reject safely while unchanged straight-
line signatures remain compatible. Actual imported-frame/watch/Restart widgets
and relocated native/Chromium green-pixel exports pass. Source breakpoints,
statement continuation, lexical-block inspection and equivalent-game acceptance
remain open. A04 stays PARTIAL. [Evidence](evidence/A04_SHARED_CALLS_AND_FRAMES.md).

### A05 — Sprite rendering, cameras and large-scene behavior

**Status:** PARTIAL. **Depends on:** A03.

- [ ] **RV05 capacity contract:** retain the current 16,384-sprite diagnostics and test visible capacity/overload workloads before selecting configurable buffers, multiple batches or another bounded strategy. Record CPU/memory/draw-call/tail-latency cost by tier; do not raise capacity blindly or equate culling tests with reference-hardware acceptance.

- [ ] Complete sorting/masks/outlines/blend modes, flipping, materials, pixel scale, atlas batching, filtering/compression and transparent order. Add camera shake/dead zones/transitions, parallax, multiple viewports/split-screen with correct input mapping. Implement suitable culling and report sprite/texture capacity overflow rather than silently dropping submissions.
- [ ] **Acceptance:** Pixel/interaction regressions cover transforms, camera resize/DPI, split view input and sorting; dense/offscreen scenes remain correct at and beyond configured capacity with visible diagnostics.

**Culling/capacity checkpoint 2026-11-25:** A05 is now active under the user's
skip policy; A03/A04 acceptance remains deferred, not completed. Shared scene
collection culls transformed sprite/particle/tile quads before sorting/submission.
The 16384-sprite queue now exposes attempted/queued/dropped/missing-texture counts
and visible world-rendering warnings in editor/player/browser. Real GPU queue tests
and source-only stress export checks cover offscreen starvation and overflow;
remaining camera/split-view/production acceptance stays open.
[Evidence](evidence/A05_CULLING_AND_CAPACITY.md).

**Camera checkpoint 2026-11-25:** authored world-unit dead zones now hold the
camera inside the follow box and move the goal minimally outside it. Effective
zone size follows zoomed viewport extent; existing smoothing/bounds/pixel snapping
still apply. Camera updates validate before committing internal state, and
projection/screen mapping avoids non-finite results from intermediate overflow.
Native/browser pixel-position checks pass inside/outside the zone. Runtime tools
advance to v7 to reject older bundles that would ignore the new setting. Shake,
transitions/parallax/split views and full A05 acceptance remain open.
[Evidence](evidence/A05_CAMERA_DEAD_ZONES.md).

**Shake checkpoint 2026-11-25:** ADR-0107 adds seeded, decaying script camera
shake/cancel through the common editor/native/browser adapter. Committed commands
share a bounded queue across scripts; failed/suspended callbacks cannot leak
pending effects. Shake never feeds back into follow history, UI pause holds time,
and invalid camera updates do not advance the mixer. Actual native/browser exports
observe motion then exact rest after expiry and cancellation. Runtime contract v8
rejects older bundles missing the calls. Transitions/parallax/split views and full
A05 acceptance remain open. [Evidence](evidence/A05_CAMERA_SHAKE.md).

**Transition checkpoint 2026-11-27:** ADR-0108 adds script pan/zoom with smoothstep,
exact endpoint holding, interruption from the current unshaken view, instant cuts
and stop back to authored follow. All hosts use the existing shared bounded queue
and camera adapter. Follow history advances independently; UI pause holds time and
invalid projections do not commit effect clocks. Contract v9 rejects old runtimes
missing these calls. Native/browser source-only export checks cover pan/zoom,
cancel and interruption. Parallax/split views and full A05 acceptance remain open.
[Evidence](evidence/A05_CAMERA_TRANSITIONS.md).

**Sprite parallax checkpoint 2026-11-27:** ADR-0109 adds defaulted per-axis
SpriteLayout scroll factors/anchors, validated undoable editor controls and logical
save capture/restore. The shared gameplay collector offsets transformed quads
before culling; authoring retains logical world geometry for picking/gizmos.
World transforms/physics remain unchanged. Export rejects invalid scene/prefab
layouts before publication. Native/browser exact-position replays cover slow,
fixed, ordinary and reverse/foreground scrolling. Contract v10 rejects older
bundles ignoring the fields. Tile/particle parallax, repeats, split views and full
A05 acceptance remain open. [Evidence](evidence/A05_SPRITE_PARALLAX.md).

**View/input prerequisites checkpoint 2026-11-27:** ADR-0110 adds independent
prepared sprite uploads sharing render resources, with real GPU two-camera/zoom
pixels in one submission. Stale/foreign resources reject and clearing textures
also discards invalid pending sprites. Shared bounded viewport hit-testing routes
split boundaries/gaps/overlaps; all current gameplay hosts use clipped mapping
and clear absent/letterbox world pointers. `mouse_world_valid()` is propagated
through frozen ticks/attachments/UI callbacks. Native/browser five-phase pointer
pixels pass; contract v11 rejects older bundles. This is a renderer/input foundation,
not completed authored split-screen/host integration. A05 stays PARTIAL.
[Evidence](evidence/A05_VIEW_UPLOADS_AND_POINTERS.md).





### A06 — Complete tilemap and level authoring

**Status:** PARTIAL. **Depends on:** A03, A05.

- [ ] Verify palette/brush presets/erase/rectangle and flood fill, grid controls, layer visibility/locking, selection/copy/paste, terrain/autotile rules, animated tiles, collision shapes and previews, chunking and import/export. Add reusable stamp/level tools and streamed or bounded large-map editing.
- [ ] **Acceptance:** Create a multilayer scrolling level entirely in the editor, paint terrain/collision, undo, save/restart and play both exports; edits affect the actual collision geometry and references survive reimport.

**Sparse-query checkpoint 2026-11-27:** render/collision traversal is bounded by
stored chunks rather than empty coordinate span. Wide finite chunk bounds avoid
huge-range hangs and integer overflow; collision preserves layer/global-row first
hit order, draw order remains deterministic. Invalid views return empty results,
map size saturates, oversized atlas geometry rejects UV calculation. Unit/runtime
regressions and just check pass. Authoring stamps/streaming and full A06 acceptance
remain open; continue to A07 under explicit user authorization. See ADR-0111.

### A07 — Animation graphs, timelines and 2D rigs

**Status:** PARTIAL. **Depends on:** A04, A05.

- [ ] Extend existing frame clips/events with ping-pong, speed, conditions, state graphs and transitions. Author property/transform/color/camera/audio/event tracks and curves; expose tween controls to scripts/graphs. Integrate the ADR-selected 2D skeletal approach: bones, attachments, weights, skinning and basic IK with real editor authoring.
- [ ] **Acceptance:** Author idle/run/jump plus a cutscene and a rigged example; events fire once under pause/seek/transition, all tracks/rigs survive reimport/reopen and match native/browser playback.

**Playback checkpoint 2026-11-27:** authored ping-pong/speed controls now reach
editor preview, runtime and logical snapshots. Looping ping-pong does not duplicate
endpoints; one-shot returns to frame zero. One f64 timeline drives sampling,
seek and events; zero dt/speed is silent, and transition leftovers use the next
clip's speed. Editor undo/redo and snapshot regressions pass. Native/browser
fixture validates both event legs, speed checkpoint and exact final pixels.
Contract v12 rejects older runtimes ignoring fields. State graphs, arbitrary
tracks/curves, rigs/IK and full A07 acceptance remain open. A07 stays PARTIAL.
See [A06/A07 evidence](evidence/A06_A07_SPARSE_MAPS_AND_PLAYBACK.md).

**Character-state checkpoint 2026-11-27:** ADR-0113 adds bounded authored state
machines with script parameters, ordered comparisons, wildcard interrupts and
one-shot finish transitions. Inspector drafts validate before undoable Apply;
scene/project and logical saves preserve graph state. Manual play can detach;
repeated movement parameters retain run time. Actual native/browser keyboard
replays verify run movement, release-to-idle, one-shot action/return and bounds.
Contract v13 rejects older tools. Blending, arbitrary tracks, rigs/IK and complete
A07 authoring acceptance remain open. [Evidence](evidence/A07_CHARACTER_STATES.md).

**Cutscene checkpoint 2026-11-27:** ADR-0114 adds script-authored local-position
and color tweens, four easing curves, bounded shared ownership, pause/seek/cancel
and validated save/resume. A camera-follow rig supplies a saved dolly. Native and
browser exports prove hold, seek and exact endpoints. Contract v14 rejects older
SDKs. Timeline GUI, general/audio/event tracks, blending and skeletal rigs/IK
remain open; A07 stays PARTIAL. [Evidence](evidence/A07_CUTSCENE_TWEENS.md).

**Transform-track checkpoint 2026-11-28:** ADR-0115 extends saved cutscene tracks
with local rotation and XY scale. Unwrapped radians support deliberate multi-turn
spins; positive scale supports squash/stretch while preserving saved geometry.
Pause/seek/cancel and shared capacity apply to all four property types. Transform
removal releases all transform tracks; position writes preserve spin/stretch.
Contract v15 requires matching tools. A07 remains PARTIAL; graphical timeline,
general/audio/event tracks, blending and skeletal rigs/IK remain open.
See [transform evidence](evidence/A07_TRANSFORM_TWEENS.md).

**Composer checkpoint 2026-11-28:** ADR-0116 adds Animation Editor property
keyframes with incoming easing, timeline-strip/value scrubbing and draft undo/redo.
Generated source embeds reloadable authoring data and uses guarded Source Editor
saving; unrelated or manually altered source rejects replacement. One saved
script clock samples all keys, including across large ticks. Existing v15 exports
execute the generated sequence. A07 stays PARTIAL: scene-view preview, broader
tracks/audio/events, blending, skeletal rigs/IK and full authoring acceptance
remain open. See [composer evidence](evidence/A07_CUTSCENE_COMPOSER.md).

**Animation-workflow checkpoint 2026-11-28:** ADR-0117 implements reversible
Scene View pose/rig preview, chronological once-per-playthrough sound/signal cues,
weighted two-take property animation, and custom cutout skeletal authoring with
rigid sprite attachments and weighted two-bone FK/IK. Rig creation is one undoable
scene transaction; scenes and logical saves retain hierarchy, poses, clocks and
cue latches. Contract v16 gates queued audio and IK. Full Rust suite: 946 passing.
The cutout approach uses one bone influence per sprite. Soft multi-influence
vertex meshes, sprite-frame crossfades, automated blend trees, external rig imports
and full OS/performance acceptance remain open; A07 stays PARTIAL rather than
claiming these advanced capabilities. See [workflows](A07_ANIMATION_WORKFLOWS.md)
and [evidence](evidence/A07_ANIMATION_WORKFLOWS.md).

**Advanced-animation checkpoint 2026-11-28:** ADR-0118 implements soft
multi-influence triangle skins with bind/weight editor controls, actual dual-texture
crossfades and parameter-driven automatic 1D clip blend trees. Save/restore retains
mesh binds, parameters and fade clocks and rebuilds the blended sprite immediately.
Native/browser exports observe both intermediate texture mixes and the final soft
mesh; prior cutout/audio regression passes. Full Rust suite: 953 passing; contract
v17 gates renderer/data changes. Requested feature areas are implemented within
bounded 2D workflows. Full OS authoring/reimport, hardware/performance acceptance
and external rig imports remain separate A07 acceptance work; A07 stays PARTIAL.
See [advanced guide](ADVANCED_ANIMATION_2D.md) and
[evidence](evidence/A07_ADVANCED_ANIMATION.md).

**A07 reliability checkpoint 2026-11-30:** rig clipboard operations remap copied
soft-skin bone references while preserving bind data. Cross-scene pastes no longer
require the original bones when the complete rig is copied. Duplicate/document
prefab operations remap self-bound bones. Extreme finite blend ranges retain valid
texture weights rather than overflowing. These are defect fixes to the bounded
workflow; release acceptance remains PARTIAL. See
[reliability evidence](evidence/A07_COPY_AND_BLEND_RELIABILITY.md).

**A07 dependency-safety checkpoint 2026-11-30:** one shared clip-use index protects
state/tree-only references during atlas rebuild and project clip Delete/Undo/Redo.
Staged prefab changes validate skin data and component dependencies before
publishing, including single-instance Apply. This closes authoring defects, not
release gates; A07 remains PARTIAL. See
[dependency-safety evidence](evidence/A07_ANIMATION_DEPENDENCY_SAFETY.md).

**A07 boundary-clock checkpoint 2026-11-30:** exact loop/Next entry events now
match the visible frame in the current tick, without replay after pause/seek or
completed-tick save/restore. Impossible saved clocks reject before live replacement;
valid paused/terminal states remain compatible. A07 remains PARTIAL. See
[boundary-clock evidence](evidence/A07_BOUNDARY_EVENTS_AND_CLOCKS.md).

### A08 — Complete 2D physics and character tools

**Status:** PARTIAL. **Depends on:** A04, A06.

- [ ] Retain real queries, contacts, masks, sensors and joints. Add authored capsules/polygons, shape-editing handles, controller tools for slopes/stairs/moving and one-way platforms, coyote time/jump buffering/wall checks. Define fixed-step/CCD and transform ownership; keep debug drawing accurate.
- [ ] **Acceptance:** Use an editor-authored obstacle course at varied render rates; assert grounding, one-way passage, queries, enter/exit events, body removal, joint edits and save/load without simulation spikes.

**Collider-shape checkpoint 2026-11-30:** A08 is active under the user’s request
to add more planned features. Saved capsules and 3..16-point strict convex polygons
now have Inspector selection/vertex editing, undo/redo, matching mirrored/scaled
outlines and real native/browser solver geometry. Invalid scaled shapes are skipped
without leaking bodies. Runtime contract v18 requires matching tools; old or matching
physics-disabled SDKs reject before publishing output. Scene View handles now edit
all four shapes with local snapping, preview-only gestures, cancellation and one
component Undo entry. A08 remains PARTIAL: controller/obstacle-course acceptance
remains open. See
[shape guide](COLLIDER_SHAPES_2D.md), [shape evidence](evidence/A08_COLLIDER_SHAPES.md)
and [handle evidence](evidence/A08_COLLIDER_HANDLES.md).

**Character-movement checkpoint 2026-12-03:** Scripted kinematic shape casts now
provide symmetric slope limits, clearance-checked stairs, ground snap and
ground/wall/ceiling flags, with callback-atomic world/local commits. The saved
course verifies matching end poses at 30/60/144 render Hz through the fixed clock.
The new host API requires matching v19 tools/SDK. Platform carrying/one-way
passage, coyote/buffer tools, dedicated controller widgets and complete course/
save-load/hardware acceptance remain open. See [guide](CHARACTER_MOVEMENT_2D.md)
and [evidence](evidence/A08_CHARACTER_MOVEMENT.md).

**Platformer-jump checkpoint 2026-12-03:** The v20 platformer helper now adds
fixed-tick gravity/fall limits, coyote/buffered/variable jumps, held-edge handling
and queued reset. Pose and saved controller timers/edges commit together; malformed
saved state refuses candidate restoration. The saved multi-character example
verifies render-rate equality, positive/disabled-window probes and exact tested
kinematic mid-jump continuation. Platform carrying/one-way collision, dedicated
controller widgets and complete course/save-load/hardware acceptance remain open.
See [guide](PLATFORMER_JUMPS_2D.md) and [evidence](evidence/A08_PLATFORMER_JUMPS.md).

**Platform-support checkpoint 2026-12-07:** v21 adds collision-clipped carrying
on translating Kinematic supports and character-only one-way layers/drop-through.
Stable support IDs persist through saves with version-1 controller-state migration.
Saved examples verify first-tick acquisition, obstruction/detachment, removal,
passage/landing/drop and render-rate/save continuation. Dedicated controller widgets,
full course/save-load/hardware acceptance, angular carrying and crushing/damage remain
open. See [guide](MOVING_PLATFORMS_2D.md) and [evidence](evidence/A08_MOVING_PLATFORMS.md).

**Controller-authoring checkpoint 2026-12-07:** Opted-in scripts now have labelled
Platformer Controller settings with bounded runtime validation, draft Apply/Cancel,
defaults preserving custom properties and one-command Undo. A uniquely named starter
attaches collision movement/jump/drop input to an existing solid Kinematic body.
The two platformer examples use these controls. Runtime/SDK remains v21. Full
course/save-load/hardware acceptance, angular carrying and crushing/damage remain
open. See [guide](PLATFORMER_AUTHORING_2D.md) and
[evidence](evidence/A08_CONTROLLER_AUTHORING.md).

**CCD checkpoint 2026-12-07:** A saved Full CCD checkbox configures fast dynamic
projectiles against moving targets while retaining automatic fixed-geometry
sweeps. Existing omitted fields remain enabled. An explicit 10,000-unit/second
speed bound replaces Rapier's silent 400-unit clamp; a high-speed saved course
verifies circle/capsule/polygon impacts, real contacts and an ordinary comparison
at 30/60/144 render Hz. Live toggles preserve body/joint identity and contact state;
logical-save flag compatibility and authoring history/reopen are tested. Matching
v22 tools/SDK are required. Full course/dynamic save-continuation/hardware
acceptance remains open. See [guide](CONTINUOUS_COLLISION_2D.md) and
[evidence](evidence/A08_CCD.md).

**Swept-sensor checkpoint 2026-12-08:** v23 bridges transient CCD sensor crossings
into the existing collision query and attached enter/exit callbacks. Both bodies
receive ordered callbacks before Update; ordinary overlaps remain deduplicated.
Masks, solid-impact clipping, repeated/removal behavior, callback source-stop
continuation, completed-crossing save/restore and 30/60/144 Hz results are checked
by a saved trigger course. Teleports and character-position commits do not infer
a trigger path. Full course/general dynamic save/hardware acceptance remains open.
See [guide](SWEPT_SENSORS_2D.md) and [evidence](evidence/A08_SWEPT_SENSORS.md).

**Rotating-support checkpoint 2026-12-08:** v24 carries upright characters on
solid rotating Kinematic supports through bounded arc sweeps. Obstruction detaches
the support until separation; slope limits, jump detachment, removal/masks/sensors
and callback atomicity remain enforced. The saved course verifies positive/negative
rotation, jumping, 30/60/144 Hz equality and saved continuation within explicit float
tolerances, including version-1 support reacquisition. Rotating one-way carrying,
arbitrary spinning/crushing and complete course/general dynamic save/hardware
acceptance remain open. See [guide](ROTATING_PLATFORMS_2D.md) and
[evidence](evidence/A08_ROTATING_PLATFORMS.md).

**Contact-continuity checkpoint 2026-12-08:** v25 saves retain delivered physical
collision pairs by stable source IDs. Loading inside a trigger no longer repeats
enter; future exits, saved movement/removal and fresh re-entry remain correct.
Canonical bounded metadata is validated before candidate source construction;
legacy files without history retain their previous initialization behavior.
The saved contact course tests both listeners and root queries across inside/
outside saves. Solver caches/general dynamic pose and broader course/hardware
acceptance remain open. See [guide](CONTACT_SAVE_2D.md) and
[evidence](evidence/A08_CONTACT_SAVE.md).

**Combined-course checkpoint 2026-12-08:** The existing platforms_2d example now
combines stairs/slopes, moving and one-way support, jump/drop, filtered queries,
sensor removal during overlap and a limited motorized joint. The live proof also
checks exact rider/root enter/exit counts. 30/60/144 Hz runs agree; selected saves
continue within 0.005 units. Motor/limit edits and endpoint recreation are tested,
and actual Inspector draft/Cancel/Apply/history/restart and F5/F9 checks pass.
Existing controllers/schema/runtime v25 are reused. Complete general dynamic-pose
and physical-device/performance acceptance remain open; this does not retry the
older pose blocker. See [guide](PHYSICS_COURSE_2D.md) and
[evidence](evidence/A08_COMBINED_COURSE.md).

### A09 — Input, UI, localization and accessibility

**Status:** PARTIAL. **Depends on:** A04, A05.

- [ ] Complete multiple players/gamepads, dead zones, hot-plug, glyphs, rebinding persistence, vibration where supported, touch/virtual controls and focus handling. Expand saved Panel/Label/Button UI to images, sliders/toggles/dropdowns/text entry/progress/lists/tooltips, scrolling/containers/nine-slice, drag/drop and UI animation. Integrate font fallback, shaping/RTL/plurals, localization tables and scalable accessible controls.
- [ ] **Acceptance:** Build inventory/settings/dialogue screens with mouse, keyboard, controller and browser touch; test resizing, non-Latin/RTL text, missing glyphs, remapping and restart with no stuck inputs or incorrect UI capture.

**Settings-control checkpoint 2026-12-09:** saved Slider/Toggle kinds now share
editor/runtime/native/browser layout, focus, clipping and value events. Slider
Apply/Cancel stages the range/step/value as one Undo; invalid publication is
atomic. Pointer/touch dragging, keyboard endpoints/steps, held edges, focus-loss
capture cancellation, typed script access, preferences and legacy-compatible
save fields are covered. The settings sample connects speed/tint to gameplay.
Actual editor history/reopen/F5/F9, relocated native input and both full/fonts-only
browser exports pass. Runtime v26 is required; gameplay save version remains 1.
This completes the first RV08 settings-control software batch, not A09 acceptance.
Other widgets, remapping/device breadth, localization and accessibility remain
open. See [guide](UI_CONTROLS_2D.md) and [evidence](evidence/A09_UI_CONTROLS.md).

**Persistent-remapping checkpoint 2026-12-09:** shared effective bindings now
honor canonical keys, exact modifier chords and finite gamepad thresholds. Player
capture supports fresh keys/chords and gamepad buttons, consumes navigation,
blocks held-input leakage and exposes status/error/reset. Version-1 preferences
store optional overrides independently of game slots; invalid/corrupt/failed writes
preserve prior valid state. Input default authoring has Escape cancellation,
Undo/Redo, collision-free IDs and validation before publication. Runtime v27 is
required; no save schema or dependency change. Full software/replay evidence is
in [input remapping](INPUT_REMAPPING_2D.md) and its [checkpoint](evidence/A09_INPUT_REMAPPING.md).
Per-device/multiplayer/analog capture, physical hardware, localization and
accessibility remain open; this is not A09 acceptance.

**Choice/progress checkpoint 2026-12-09:** authored Dropdown/Progress now use the
same saved UI, scripts, renderer and game snapshots. Dropdowns carry up to eight
stable-ID choices with enabled flags and text events; Progress is a finite
unsnapped decorative value. Apply/Cancel drafts validate whole candidates and
commit one Undo. Popups draw/hit above ordinary controls, consume disabled/outside
clicks, support keyboard/gamepad/touch and keep transient input out of saves.
Dynamic option replacement preserves surviving IDs or clears removed ones.
The inventory/dialogue flow consumes a potion, earns/enables/equips a key and
updates health/quest progress. Runtime v28 is required; game save version stays 1.
See [guide](UI_CHOICES_AND_PROGRESS_2D.md) and [evidence](evidence/A09_UI_CHOICES_AND_PROGRESS.md).
Images, longer/scrolled lists, text entry/IME, localization/accessibility and full
inventory/dialogue/hardware acceptance remain open; this does not accept A09/A12.

**Named-image checkpoint 2026-12-09:** saved Image widgets now use named PNG
resources/atlas crops, tint and Contain/Cover/Stretch through shared UI drawing.
Import/crop/assignment drafts use normal history and persistence; path moves use
the common dependency walker. Strict text-valued script swaps and optional saved
IDs retain legacy defaults and refuse invalid restore. Bounded unique-source
preflight precedes upload/export/startup in editor/native/browser hosts. Existing
inventory/dialogue gains item icons, portrait swaps and a HUD badge. Runtime v29;
save/preferences remain version 1. See [guide](UI_IMAGES_2D.md) and
[evidence](evidence/A09_UI_IMAGES.md). Longer/scrolled lists, text entry/IME,
localization/accessibility and full A09/A12/G2D acceptance remain open.

**Scrolling-list checkpoint 2026-12-10:** the shared saved List control supports
up to 256 stable-ID choices with a 1–12-row virtualized viewport. Wheel, swipe and
scrollbar browsing stay independent of typed selection; keyboard/controller
navigation reveals enabled choices. Apply/Cancel history, bounded resource/input
validation, anchored dynamic replacement and optional snapshot scroll/options/
selection share existing paths. The inventory example adds a catalogue/inspection
flow connected to images, saved game data and moving gameplay. Runtime v30;
save/preferences remain version 1. See [guide](UI_LISTS_2D.md) and
[evidence](evidence/A09_UI_LISTS.md). General arbitrary-child scroll containers,
text entry/IME, localization/accessibility and full A09/A12/G2D acceptance remain
open.

**Child-container checkpoint 2026-12-10:** saved vertical Scroll contains ordinary
child widgets and nested viewports, with shared transformed geometry, image/text
clipping and pointer ownership. Reachable focus navigation reveals children from
inner to outer containers; wheel browsing and restored focus remain independent.
Button swipes cancel activation, nested wheel events bubble at boundaries and
child Slider/List gestures stay local. Normalized positions use existing numeric
script values and optional version-1 snapshot fields; authored baselines survive
startup focus reveal for legacy restores. Editor content/position drafts retain
Apply/Cancel/history and save/reopen. The inventory adds rich image/label/button
cards connected to inspection data and movement. Runtime v31; no dependency or
save/preferences version change. See [guide](UI_SCROLL_CONTAINERS_2D.md) and
[evidence](evidence/A09_UI_SCROLL_CONTAINERS.md). Interactive authoring preview
for List/Scroll remains guarded; its prior three-attempt gate is not retried.
Horizontal/inertial scrolling, text entry/IME, localization/accessibility and
full A09/A12/G2D acceptance remain open.

### A10 — Audio, preferences and game persistence

**Status:** PARTIAL. **Depends on:** A04, A09.

- [ ] Verify actual supported codecs, previews, effects/music, stream long tracks, playback position/fades, named buses/ducking/basic DSP and 2D attenuation. Add device selection/hot-plug/sample-rate handling. Complete multiple save slots, previews/timestamps, migrations and graphics/audio/input preferences, with persistent entities and explicit load/unload/additive-scene rules.
- [ ] **Acceptance:** Play overlapping effects/music on real devices; unplug/reconnect audio; migrate an older game save and resume inventory/quests/scenes. Corruption, quota errors and missing resources preserve previous valid state.

### A11 — Authorable 2D lights, shaders and VFX

**Status:** PARTIAL. **Depends on:** A05, A07.

- [ ] Integrate actual 2D point/freeform/directional-style lights, normal maps, layers, occluders/soft shadows and baked/Low fallbacks. Preserve custom sprite shaders; expose validated material graph authoring and node diagnostics. Complete particle shapes/bursts/curves/gradients/subemitters/trails/collision/flipbooks with CPU fallback and GPU path only where supported.
- [ ] **Acceptance:** Author a lit level and effects in editor, reopen/export and compare pixels/behavior by tier. Record light/particle cost and bounded overload behavior; unsupported effects produce explicit fallback or export errors.

### A12 — Gameplay content and 2D navigation

**Status:** PARTIAL. **Depends on:** A04, A08, A10.

**RV09 integration target:** extend Emberwatch/Skybridge/Switchyard with a polished
multi-location dialogue/inventory/settings/save flow covering A09–A12. Reuse their
editor-authored projects and normal export paths. A fourth RPG is optional after
the existing three games' gates; it is not a new prerequisite or replacement for
their acceptance.

- [ ] Integrate grid A*/2D navigation, dynamic obstacles, path overlays, behavior/state graphs, dialogue/quest tools, CSV data-table editing and inventory/stat examples. Make these reusable saved resources accessible to scripts/graphs rather than disconnected libraries or lists.
- [ ] **Acceptance:** Author a data-driven NPC quest with obstacle navigation, branching localized dialogue and inventory rewards; save halfway, reopen and complete it in exported builds without hand-editing manifests.

### A13 — Performance, stress and independent usability

**Status:** PARTIAL. **Depends on:** A02–A12.

- [ ] **RV04/RV05 maintenance:** incrementally extract runtime command/session/scene responsibilities from `slice.rs` and split editor frame preparation/UI/runtime/submission/post-frame coordination when related work touches those boundaries. Preserve public APIs, callback/command ordering, source stops and native/browser/save behavior with focused regression coverage. Avoid a tree-wide rename/rewrite or line-count targets. Profile before adding scheduler complexity: world systems currently run sequentially with exclusive `&mut World`; only independent extracted jobs can run in parallel.

- [ ] Add CPU/GPU timelines, script/system timings, memory/asset/audio statistics, draw-call inspection and warnings. Exercise multi-hour editing/play, large imports/maps, cancellation, recovery, missing/corrupt resources and feature-off builds. Rewrite editor-first getting-started/tutorials; have an independent developer follow them unaided.
- [ ] **Acceptance:** Document measured startup/frame/memory budgets on real Low/Medium hardware, successful soak/recovery runs and an independent original-game tutorial report; resolve observed workflow blockers.

### A14 — Reliable desktop/browser delivery

**Status:** PARTIAL. **Depends on:** A01–A13.

- [ ] **RV10 public first-run path:** provide current verified Windows/Linux candidate links, a provenance-matched editor screenshot/gameplay clip, playable browser examples and an editor-first five-minute target tutorial: download/verify, open a sample, Play, change/Save, export/run. Maintain CONTRIBUTING, issue templates, an unreleased changelog and supported-feature/version matrix. Distinguish temporary Actions candidates from public releases and test the newcomer path; publication still requires the owner's instruction.

- [ ] Finish real installed-editor export/play on Windows and Linux with no build tools, clean userspace/relocation and offline resource verification. Test claimed browser backends, loading/error/retry, storage/audio consent and hosted paths. Finish icons/versions/build profiles, debug symbols, dependency notices/provenance, OS signing/package verification and public support requirements.
- [ ] **Acceptance:** A clean machine authors and exports all reference games; downloaded verified artifacts run elsewhere, including save/restart. CI and release evidence bind the same source/tools; support limits such as Linux GLIBC floor are explicit.

### A15 — G2D release acceptance

**Status:** PLANNED. **Depends on:** A01–A14.

- [ ] Reconcile all old checklists with executed evidence. Extend the three existing reference games to cover new UI/rigging/navigation/lighting/asset paths rather than rebuilding them from scratch. Publish supported contracts and known limitations; keep outstanding platforms explicitly unsupported.
- [ ] **Acceptance:** Every required Phase A target has evidence and no unresolved release-blocking correctness/data-loss issue. All three games are authored, debugged, reopened and exported by documented workflows; record a named G2D sign-off before B01.

## 5. Phase B — integrated 3D, then production scene scale

Existing feature-gated mesh/material types and the requested 3D visual preview
are scaffolding. These milestones require real scene data, rendering, authoring
and exported gameplay. New crate names in older plans are proposals, not a
requirement to add dependencies before an ADR establishes the need.

### B01 — 3D data, conventions and feature isolation

**Status:** PLANNED. **Depends on:** G2D.

- [ ] Specify units, handedness, up axis, quaternion/Euler conversion, transform hierarchy, nonuniform/negative scale, bounds and serialization. Add real 3D scene/component/camera data through existing command history and stable IDs. Extend scripting/graph vector/quaternion APIs and version/migrate 2D projects. Keep 3D dependencies optional.
- [ ] **Acceptance:** Open old 2D projects unchanged; round-trip parented 3D transforms and entity references. Native/WASM checks with 3D on/off pass; 2D does not instantiate 3D systems when disabled.

### B02 — Production mesh and scene import

**Status:** PLANNED. **Depends on:** B01.

- [ ] Complete glTF/GLB import of meshes, hierarchy, submeshes, materials/textures, UVs, normals/tangents, skins/clips/morph targets; meshopt and supported extensions with explicit rejection/fallback for others. Handle unit/axis conversion, external resource bounds and malformed files. Preserve import subasset IDs and user overrides on Blender/DCC reimport.
- [ ] **Acceptance:** Import an original multi-material animated scene, re-export it from a DCC, and retain placed instances/overrides after reimport and packaging. Malformed/unsupported assets produce actionable errors without corrupting the project.

### B03 — Real 3D rendering and backend lifecycle

**Status:** PLANNED. **Depends on:** B01, B02.

- [ ] Implement perspective/orthographic projection, depth testing, near/far precision policy, frustum bounds/culling, opaque/cutout/transparent passes, color-space/HDR/tone mapping and basic antialiasing. Connect the actual render graph and resource lifetime tracking. Handle resize, minimization, device/surface loss and unsupported GPU capabilities.
- [ ] **Acceptance:** Depth/occlusion/transparency/color-space image tests pass; near-plane objects and resized viewports pick/render correctly. Recover from supported surface loss and validate native/browser 3D or report unsupported capability before export.

### B04 — Complete 3D editor and level construction

**Status:** PLANNED. **Depends on:** B03, A02, A03.

- [ ] Provide orbit/fly/pan, focus selection, perspective/orthographic views, orientation cube/grid, accurate ray/ID picking and marquee selection. Add axis/plane move, rotate, scale, local/world and pivot modes, grid/angle/vertex/surface snapping. Author primitives, meshes, cameras, prefabs, light/physics/audio components with undo and multiple scene views.
- [ ] **Acceptance:** Build a small level entirely with real widgets, duplicate/reparent scaled objects, undo/redo and restart. Saved component values and camera picking agree with runtime; visual preview mode cannot masquerade as saved 3D content.

### B05 — PBR/stylized materials, lights and shadows

**Status:** PLANNED. **Depends on:** B03, B04, A11.

- [ ] Add metallic-roughness PBR, normal/emissive/occlusion maps, texture samplers, IBL/reflection probes and stylized/unlit variants. Implement directional/point/spot lights, measured tiled/clustered lighting, cascaded/directional and local-light shadows with bias/filter controls and Low fallback. Reuse material graph validation and preserve last valid shader after errors.
- [ ] **Acceptance:** Author lit indoor/outdoor scenes and materials, inspect shadow artifacts and transparent objects, then export. Visual and performance checks pass per tier; disabling expensive effects leaves a usable scene.

### B06 — 3D physics and robust character gameplay

**Status:** PLANNED. **Depends on:** B01, B04, A04.

- [ ] Integrate rigid bodies, primitive/convex/static-mesh colliders, layers/masks, triggers, queries, joints, CCD and fixed-step interpolation. Handle collider cooking/reimport, scaling, sleeping/removal and scene unload. Add character slopes/stairs/moving platforms, cameras with collision, interaction rays and a ragdoll example.
- [ ] **Acceptance:** Complete a scripted physics obstacle course at multiple frame rates; assert stable contacts, stairs, queries, character/camera collision and serialization. Editor debug shapes match actual physics; load/unload does not leave ghost bodies.

### B07 — Skeletal animation, morphs and animation debugging

**Status:** PLANNED. **Depends on:** B02, B06, A07.

- [ ] Import skeletons/clips and morph targets; implement GPU skinning with supported fallback, state/blend trees, masks/layers, events, root motion, basic IK and retargeting conventions. Provide skeleton/weight/clip/root-motion inspection and bake/compression settings. Define animation/physics/script update order.
- [ ] **Acceptance:** A playable character blends idle/walk/run/jump, uses an IK or look-at target and root-motion interaction; retargeted/reimported animation keeps stable references and matches exported behavior.

### B08 — 3D audio, navigation and runtime scene lifecycle

**Status:** PLANNED. **Depends on:** B06, B07, A10, A12.

- [ ] Integrate listeners/emitters, attenuation, panning, spatial bus routing and basic occlusion/reverb zones. Add navmesh bake/visualization, dynamic obstacles, off-mesh links, avoidance and scripted agents. Extend camera/input/save/UI APIs for 3D, including world-space UI with ray interaction, distance scaling and occlusion; define additive loading, persistent entities and async cancellation.
- [ ] **Acceptance:** NPCs navigate doors/links and moving obstacles with audible spatial cues; save during a scene transition, restart and restore entities, audio, animation and navigation state without duplicate objects.

### B09 — G3D playable reference game

**Status:** PLANNED. **Depends on:** B01–B08.

- [ ] Build an original third-person adventure or arena through editor/DCC assets and supported scripts/graphs: two levels, animated player/enemies, interactions, UI/settings/audio and save/load. Add a small first-person interaction scene to exercise alternate cameras/controller behavior. Export supported native/browser profiles.
- [ ] **Acceptance:** An independent developer completes and exports the game without engine edits. Fresh-process play, victory/restart/save restoration, source-unavailable relocation and current-source CI pass; record G3D sign-off.

### B10 — Baked lighting and environment workflow

**Status:** PLANNED. **Depends on:** B05, B09.

- [ ] Add lightmap UV validation/generation, cancellable bake jobs, cache invalidation, probes and reflection capture authoring, density/seam/debug views and reproducible packaged bake outputs. Support a skybox/environment and inexpensive fog; bake advanced effects for Low where appropriate.
- [ ] **Acceptance:** Bake and re-bake a changed level, cancel safely and relocate the exported game without source/baker. Compare baked and dynamic appearance/cost and verify probes on moving objects.

### B11 — Scene scale, LOD and resource streaming

**Status:** PLANNED. **Depends on:** B09, B10.

- [ ] Integrate scene-used job scheduling/background import with measured fallback; mesh LOD, instancing, occlusion culling, async chunk/cell loading and mip streaming. Track RAM/VRAM ownership, unloading, texture formats and residency; expose counts/limits. Define hitch and memory budgets before choosing GPU-driven techniques.
- [ ] **Acceptance:** Stress an authored world and repeatedly traverse/unload/reload cells; record frame-tail/hitch and memory bounds. Compare culling/LOD results against unculled reference scenes; no missing objects, dangling references or unbounded growth.

### B12 — Terrain, foliage and larger worlds

**Status:** PLANNED. **Depends on:** B11, B08.

- [ ] Add heightfield sculpt/paint/layers, LOD/seams, terrain colliders, foliage placement/instancing/wind/fade and navigation rebuild regions. Choose origin rebasing or higher-precision world coordinates by ADR, with camera-relative rendering and stable save/streaming IDs. Support streamed navigation tiles and avoidance.
- [ ] **Acceptance:** Edit and stream a terrain world, save far from origin and reload without visible jitter or physics/nav failures. Retain old 100 km precision and 200-agent scenarios as measured stress targets with hardware/workload specified, not current guarantees.

### B13 — 3D cinematics, VFX and scalability polish

**Status:** PLANNED. **Depends on:** B07, B10–B12.

- [ ] Extend timeline to 3D cameras, animation, audio and events, with deterministic seek and image/video capture. Add 3D billboards/meshes/trails/decals/particle collisions and budgeted GPU fallback. Expose quality profiles and opt-in post effects with per-pass cost; preserve readable Low rendering.
- [ ] **Acceptance:** Author a cutscene and effects-heavy gameplay sequence, seek/pause/export it, and compare runtime with capture. Tier switching releases obsolete resources and meets declared quality/performance contracts.

## 6. Phase C — shared production and maintenance

### C01 — Versioned formats and safe upgrades

**Status:** PARTIAL. **Depends on:** A15; extend through B13.

- [ ] Version project/scene/prefab/graph/asset/save schemas and scripting/host/plugin ABI. Add forward-error behavior, backup/rollback, migration previews and fixtures from released versions; stable IDs must survive moves/imports and branch merges.
- [ ] **Acceptance:** Upgrade old 2D and 3D projects and saved games, deliberately fail a migration, recover originals and verify equivalent gameplay. Unsupported future versions never overwrite data.

### C02 — Team workflow and asset build reliability

**Status:** PARTIAL. **Depends on:** A03, B02, C01.

- [ ] Use stable merge-friendly text and deterministic import outputs, dependency graph/background builds, cache invalidation and per-platform profiles. Add scene/graph diff, Git/LFS guidance, validation CLI and reproducible package identities. Integrate external editors/DCC without losing authored overrides; provide a language-server protocol implementation for completion, diagnostics and source debugging tools.
- [ ] **Acceptance:** Two developers independently edit scenes/prefabs/assets in separate clones, merge, validate and build matching intended output. Broken references/cache entries are diagnosed; cancellations preserve valid imports.

### C03 — Production debugging and automated QA

**Status:** PARTIAL. **Depends on:** A13, B09, C01.

- [ ] Add frame/draw/resource debugger, CPU/GPU/physics/script/audio profiling, optional remote exported-game script and graph debugging, deterministic replay where supported, screenshot tolerance policy and automated playtests. Symbolicate crash logs; collect reports only with consent. Fuzz bounded parsers/importers/archives and test malformed projects and device failures.
- [ ] **Acceptance:** Replay 2D/3D bugs from recorded inputs with reproducible seeds/timing policy; explain unsupported nondeterminism. Diagnose an exported crash and a memory leak; CI catches deliberate visual, asset and gameplay regressions.

### C04 — Production UX, docs and accessibility

**Status:** PARTIAL. **Depends on:** A09, B04, C03.

- [ ] Persist sensible docking/workspaces, commands/shortcuts, search, contextual help, property reset/copy, accessibility scaling and diagnostics linked to source/assets. Keep editor-first tutorials, API/graph docs, supported-format matrices and examples current; test multiple DPI/monitors and keyboard-only authoring.
- [ ] **Acceptance:** New developers build original 2D and 3D levels unaided, locate/debug errors and export; record task failures and fix them. Tutorials do not require hand-authoring manifests for ordinary editor operations.

### C05 — Release, licensing and security maintenance

**Status:** PARTIAL. **Depends on:** A14, C01–C04.

**RV01/RV11 early safety work:** the archive boundary is owned by A03 now and must
not wait for Phase C/3D. Before public distribution, record dependency/security
audit outcomes, malformed-input regression coverage and a supported private
vulnerability-reporting route. Establish actual channel availability and support
policy rather than inventing an email address or LTS promise.

- [ ] Define SemVer/project compatibility, LTS/support windows, regression triage and patch policy. Maintain dependency/license/source notices and SBOM/provenance, verify downloaded signatures/archives, protect release credentials and document vulnerability reporting. Verify signed distributions and update/rollback procedures on supported desktop systems.
- [ ] **Acceptance:** Produce a source-bound release candidate with all required gates, independently verify delivered bytes/signatures/notices, install/uninstall/upgrade and recover a failed upgrade. Public releases require the owner’s publication instruction.

### C06 — GPROD core release sign-off

**Status:** PLANNED. **Depends on:** G2D, G3D, B10–B13, C01–C05.

- [ ] Complete reference games and long-session/large-project/device matrices on declared desktop/browser profiles. Audit visible panels and advertised features against real workflows; hide or label unsupported tools. Publish limitations and practical tutorials, support/contribution policies and migration examples.
- [ ] **Acceptance:** Every required milestone is accepted with exact-source evidence, no unresolved release-blocking issue, and independent 2D/3D authoring/export acceptance. Optional extensions and unvalidated platforms remain visibly separate.

## 7. Phase D — platforms and ecosystem (retain original long-term goals)

### D01 — macOS native editor and games

**Status:** PLANNED. **Depends on:** A14, C05; 3D profile also G3D.

- [ ] Build/validate supported Apple architectures, Metal capabilities, DPI/input/filesystem behavior, .app packaging, signing/notarization and clean-machine migration. Obtain required Mac/Apple developer access.
- [ ] **Acceptance:** A real Mac authors and exports 2D/3D profiles and runs relocated signed/notarized artifacts, including sleep/wake, save paths and peripheral changes.

### D02 — Android player and export workflow

**Status:** PLANNED. **Depends on:** A09, A14, C01; 3D profile also G3D.

- [ ] Wire genuine editor/CLI APK/AAB builds with SDK/NDK validation, signing, architecture/device profiles, permissions, orientation/safe areas and touch/virtual controls. Handle surface loss, pause/resume, interruptions and thermal/memory constraints.
- [ ] **Acceptance:** A physical Low and recent Android device install/play/save/resume exported games; signed AAB passes current upload validation. Desktop scaffolding or simulator-only runs do not close this item.

### D03 — iOS player and export workflow

**Status:** PLANNED. **Depends on:** D02 shared mobile contract, D01 tooling.

- [ ] Integrate Xcode/device builds, signing/provisioning, safe areas/orientation, touch, audio interruptions, background restoration and storage. Obtain Mac, Xcode and Apple developer/device access; verify current privacy/store requirements.
- [ ] **Acceptance:** Run native builds on actual supported iOS devices and TestFlight/store validation, restore suspended gameplay and saved progress, and package supported 2D/3D profiles from documented tools.

### D04 — GPLATFORM cross-platform and handheld gate

**Status:** PLANNED. **Depends on:** GPROD, D01–D03.

- [ ] Run Windows/Linux/macOS/web/Android/iOS profiles and Steam Deck handheld checks. Include controller glyphs, 800p UI, sleep/resume, battery/thermal behavior and cloud-save conflicts where claimed. Add an editor-authored mobile casual flagship beside the 2D and 3D samples.
- [ ] **Acceptance:** The same supported game contracts pass real target matrices, all three flagship samples ship with tutorials, and minimum OS/GPU/browser/device requirements are explicit. No console or XR claim is implied.

### D05 — Stores, platform services and safe updates

**Status:** PLANNED. **Depends on:** C05; each platform first validated.

- [ ] Finish itch distribution, a real Steam/platform-service backend for achievements/overlay/cloud saves/leaderboards, and optional IAP/ad adapters with offline fallbacks. Complete signed/hash-verified update download/staging/rollback and content dependency validation; store-managed builds disable competing updaters.
- [ ] **Acceptance:** Test a private distribution/update cycle, interrupted download, tampering, rollback, service outage and cloud conflicts. Refresh fees/SDK terms at implementation; no purchase, account agreement or publication is implicit.

### D06 — Sandboxed plugins, packages, mods and DLC

**Status:** PLANNED. **Depends on:** C01, C02, C05.

- [ ] Implement actual versioned plugin loading, permission/resource limits, isolation and unload for custom nodes/importers/panels; validate any render-pass extension surface. Add package pin/install/update and compatibility errors. Support data mods/load order/conflicts, sandboxed code mods and DLC enable/disable with save compatibility; Workshop adapter if selected.
- [ ] **Acceptance:** Install an example importer/panel plugin and a data/content mod; reject incompatible or over-budget extensions safely, update/rollback and load a save with optional content missing.

### D07 — Multiplayer and dedicated/headless server

**Status:** PLANNED. **Depends on:** B09, C01, C03.

- [ ] Choose transports and native/browser compatibility by ADR; add stable replication IDs, authority/ownership, serialization/version limits, RPC validation, prediction/reconciliation and optional rollback. Implement dedicated server builds, replication visibility, reconnect and editor latency/loss simulation.
- [ ] **Acceptance:** A two-client sample survives simulated latency/loss/reconnect and invalid client messages with authoritative results; test server packaging, bandwidth/performance and compatibility. Single-player release does not require this extension.

### D08 — Console and XR readiness

**Status:** PLANNED. **Depends on:** GPROD; external SDK/device access.

- [ ] Audit platform traits and licensed console SDK integration without promising unavailable targets. OpenXR remains feature-gated with stereo, tracking/controllers, comfort/accessibility settings and explicit performance budgets. Track console and XR as separate subprojects.
- [ ] **Acceptance:** Console acceptance requires authorized SDK/devkit and platform certification evidence; XR requires real headset frame-time/input tests. Missing access is BLOCKED, never a completed portability checkbox.

## 8. Optional advanced engineering and rendering research — never a hidden core-release dependency

Each experiment needs a workload, hardware/backend matrix, measured improvement,
maintenance estimate, ADR go/no-go decision and a working baseline fallback.
A no-go outcome is valid; remove unsupported marketing claims rather than leaving
an unfinished mandatory feature. Existing post effects should be reused.

| ID | Retained scope | Prerequisites | Acceptance to adopt |
| --- | --- | --- | --- |
| R01 | Advanced post: exposure, GTAO, SSR, DOF, motion blur, TAA/ghosting controls; dynamic resolution and spatial/temporal upscaling | B05, B11, C03 | Measured image quality/frame-time gain; stable motion/disocclusion; per-effect costs and Low fallback |
| R02 | Compute culling/indirect draws, GPU-driven 100k-instance workload | B11 | Compare CPU/GPU costs and correctness; CPU fallback passes unsupported-device tests |
| R03 | Virtual geometry/mesh clustering and virtual texturing | B11, R02 | Separate go/no-go studies show residency/streaming benefit within measured memory; baseline paths remain usable |
| R04 | Dynamic GI/probe/SDF/screen-space approaches; optional hardware ray tracing only after API/backend support review | B10, C03 | Temporal stability and cost measured; baked GI fallback; supported targets explicit |
| R05 | Atmosphere, volumetrics, water, time-of-day/weather and wet surfaces | B05, B12 | Author/export a weather sequence; bounded cost, correct depth/transparency and cheap sky/fog/water fallbacks |
| R06 | Advanced character hair/cards, cloth, skin/subsurface and facial tooling | B07, C03 | Animated character test measures deformation/physics/render cost; cheaper material/rig variants remain valid |
| R07 | Script async operations and optional AOT/JIT/IR-to-WASM acceleration; explicit Rust extension FFI contracts | A04, C01, C03, D06 for plugins | Benchmark against VM, preserve diagnostics/semantics and sandbox limits; ABI ownership/version tests; keep VM fallback |
| R08 | Spline-based 2D terrain, roads/rivers and decorative geometry authoring | A06, A08 | Edit control points, undo/reopen, regenerate render/collision geometry and export without broken references |

## 9. Explicit additions closing gaps in the older plans

These are required additions/refinements, not declarations that no related code exists:

- Recover unsaved source and validate error/cancel/crash behavior (A02).
- Replace disconnected UI/animation/AI libraries with integrated authoring contracts
  and source-level debugging (A04, A07, A09, A12).
- Detect capacity overflow and measure actual CPU, memory and tail latency (A05, A13).
- Define 3D coordinate/scale/transform ownership, scene migration and script APIs (B01).
- Preserve imported subasset identity, overrides and skeletal/morph references on DCC reimport (B02).
- Validate color space, transparency, picking, surface/device loss and backend capability gates (B03–B05).
- Add practical collider cooking, character/camera collision, root-motion ordering,
  retargeting, spatial audio and scene-transition persistence (B06–B08).
- Test bake-cache invalidation, navigation/terrain updates and full resource unloading (B10–B12).
- Establish explicit project/save/ABI compatibility, migration rollback, hostile-input
  bounds, independent signing checks and long-term support (C01–C05).
- Add dedicated-server authority/security/reconnection acceptance if multiplayer is selected (D07).

### Review adoption — 2026-12-08

These refine existing milestones; they add no new release phase. Detailed source
checks and uncertainty are in [the review assessment](REVIEW_2026_12_08.md).
All engineering actions below remain open unless separate execution evidence is
recorded; adopting a recommendation does not implement it.

| ID | Priority / owner | Concrete outcome and acceptance |
| --- | --- | --- |
| RV01 | A03 software checkpoint implemented; C05 tracking | Bounded validated V1/V2 archive readers and atomic pack publication; malformed fixtures fail before allocation/publication while valid packed games still run. |
| RV02 | Urgent A01/A14 | Refresh source-pinned job/artifact evidence; separate artifact-service access from compilation/product failures. Historical green runs never certify new source. |
| RV03 | Urgent A03/A07; A01 tracking | Reproduce atlas rebuild/rename and Skybridge animation-clip failures; observe persisted manifest/resource/pixels and fix the responsible boundary without dropped assertions or blind sleeps. |
| RV04 | A13/C02 maintenance | Extract runtime/editor orchestration incrementally with behavior/API/order regressions, alongside related work; no architecture rewrite. |
| RV05 | A05/A13 measurement | Define capacity/overload strategy and measure real hardware; state sequential world-system versus parallel extracted-job behavior accurately. |
| RV06 | A04/C02 | Prioritize source completion/navigation/API diagnostics and typed reusable graph discovery/tracing/large-graph checks; full LSP remains C02, shared VM semantics retained. |
| RV07 | A07 | Refine layer/property ownership and curve editing; validate external rig import/reimport only when implemented. Existing FK/IK/skins/fades are retained, not rebuilt. |
| RV08 | A09 → A10 → A11 → A12 | Deliver connected input/settings controls, audio/save flows, supported lighting/VFX and navigation/dialogue/inventory batches with authored/native/browser paths together. |
| RV09 | A12/A15 | Polish cross-system gameplay in the existing three games; an extra RPG is optional, never a substitute acceptance fixture. |
| RV10 | A13/A14/C04 | Verify the short newcomer download/open/Play/edit/export path, current media/demos, contribution/issues/changelog and a supported-feature matrix. Public release remains separately authorized. |
| RV11 | A14/C05 | Publish source-bound dependency/security audit evidence and establish a real vulnerability-reporting/support route before public distribution. |
| RV12 | A13/A15 | Physical Low/Medium measurements, soak/recovery and an independent developer's original-game report; software rendering/test counts cannot satisfy these. |
| RV13 | B/D scope guard | Preserve G2D before integrated 3D; defer multiplayer/Steam/mobile breadth/terrain/research to their existing milestones. Subjective ratings/competitor percentages set no gates. |
| RV14 | Execution policy | Larger connected batches and persistent three-attempt limits in AGENTS/session workflow; assess future progress by completed working workflows, not a promised per-prompt count. |

## 10. Source inventory and old-to-new milestone crosswalk

Planning documents were inventoried across root and docs, including names that do
not contain “plan”. Historical evidence/readiness pages informed statuses; specialist
integration/platform documents supply contracts, not separate priority queues.
All future milestone status changes belong here, with evidence linked back.

| Source | Scope retained here |
| --- | --- |
| [ROADMAP.md](ROADMAP.md), M0–M13 and R0 foundations | A01–A14, C03; preserve runtime/render/VM baseline rather than redo it |
| [ROADMAP_FULL_M14_PLUS.md](../ROADMAP_FULL_M14_PLUS.md), M14–M18 | A14, D01–D02, D05–D06; updates/stores/mobile retained |
| Same, M19–M26 including M22a/M22b | A03–A12, D03; rigs, debugger, sprite editor, AI/content and input/save work retained |
| Same, M27–M28 | A13, B03, B11, C03; scheduler/render graph must serve real workloads |
| Same, M29–M34 | B01–B07; import/render/editor/PBR/shadows/material graph/animation/physics |
| Same, M35–M39 | B08–B12; bake/probes, scale, large worlds, navigation, terrain/foliage |
| Same, M40–M47 | B11, B13, R01–R06; high-end research stays optional |
| Same, M48–M52 | A07/A10/A13, B08/B13, C01–C04; sequencer/audio/profiling/assets/team tools |
| Same, M53–M58 | A04/A09, C03–C05, D05–D07; networking/plugins/localization/QA/scripting/mods |
| Same, M59–M61 | C06, D01–D04, D08; full platform, ecosystem, support and flagship gates |
| [2D_COMPLETION_PLAN.md](2D_COMPLETION_PLAN.md), Tasks 1–3 | A01–A03; implementation exists, complete acceptance and remaining breadth |
| Same, Tasks 4–7 | A04–A12; do not mistake limited supported contracts for full parity |
| Same, Tasks 8–9 | A13–A15, C05; retain three existing games and executed export evidence |
| [KILN_2D_V1_ROADMAP.md](KILN_2D_V1_ROADMAP.md), Stages 0–3 | A01–A04 |
| Same, Stages 4–8 | A03–A08, A11; sprite/tilemap/script/animation/physics requirements |
| Same, Stages 9–14 | A03, A09–A11; input/UI/audio/lighting/particles/prefabs/persistence |
| Same, Stages 15–16 and 17-item gate | A12–A15, C03–C06, D01–D04 for expanded platform scope |
| [2D_V1_ROADMAP.md](2D_V1_ROADMAP.md), V1-1…V1-10 | A01–A15; old “only hardware remains” claim superseded; former size gate removed |
| [EDITOR_ROADMAP.md](EDITOR_ROADMAP.md), [FIX_EDITOR_PLAN.md](FIX_EDITOR_PLAN.md) | A01–A13, B04, C02–C04, D06; old editor-specific M30–M60 numbering does not replace 3D milestones |
| [TODO_LIST.md](TODO_LIST.md), [PROGRESS_F6_NEXT.md](PROGRESS_F6_NEXT.md), [fixes m1-29.md](fixes%20m1-29.md) | A01/A05/A09/A13–A15; historical fixes and unresolved claims, not fresh acceptance |
| [2D_READINESS_AUDIT.md](2D_READINESS_AUDIT.md), [2D_GATE_VERIFICATION.md](2D_GATE_VERIFICATION.md) | Baseline history and A15/C06 reconciliation; old G-1…G-6 does not unlock full 3D |
| [M29_RENDERER_PLAN.md](M29_RENDERER_PLAN.md), [M29_EDITOR_3D_PLAN.md](M29_EDITOR_3D_PLAN.md) | B01–B04; design options need implementation and evidence |
| [M29_FEATURE_GATE_VERIFICATION.md](M29_FEATURE_GATE_VERIFICATION.md), [M29_BASELINE_AND_HARDWARE.md](M29_BASELINE_AND_HARDWARE.md) | B01/A13/B03; dependency isolation and real hardware retained, size thresholds superseded |
| [M2_WEB_GAME_LOOP.md](M2_WEB_GAME_LOOP.md) | A01/A05/A09–A11/A14; browser runtime/effect/input parity |
| [ANIMATION_INTEGRATION.md](ANIMATION_INTEGRATION.md), [PHYSICS_INTEGRATION.md](PHYSICS_INTEGRATION.md), [AUDIO_INTEGRATION.md](AUDIO_INTEGRATION.md), [UI_INTEGRATION.md](UI_INTEGRATION.md), [VFX_INTEGRATION.md](VFX_INTEGRATION.md) | A07–A11 and corresponding 3D extensions; historical integration designs |
| [EDITOR_DESIGN.md](EDITOR_DESIGN.md), [ARCHITECTURE.md](ARCHITECTURE.md), [PROJECT_FORMAT.md](PROJECT_FORMAT.md), [DECISIONS.md](DECISIONS.md) | A02/A04, B01/B04, C01; design/format/ADR references remain maintained |
| [PHYSICS_2D.md](PHYSICS_2D.md), [VISUAL_AUTHORING_2D.md](VISUAL_AUTHORING_2D.md), [TILEMAPS.md](TILEMAPS.md), [SPRITE_MATERIALS_2D.md](SPRITE_MATERIALS_2D.md) | A05–A08/A11 and existing tested contracts |
| [AUDIO_AUTHORING_2D.md](AUDIO_AUTHORING_2D.md), [UI_AUTHORING_2D.md](UI_AUTHORING_2D.md), [GAME_SAVING_2D.md](GAME_SAVING_2D.md), [SDF_TEXT.md](SDF_TEXT.md) | A09–A10/C01; distinguish font library capability from saved UI integration |
| [NATIVE_EXPORT_2D.md](NATIVE_EXPORT_2D.md), [BROWSER_EXPORT_2D.md](BROWSER_EXPORT_2D.md), [BROWSER_PHYSICS_2D.md](BROWSER_PHYSICS_2D.md) | A08/A14 and actual runtime capabilities |
| [PORTABLE_EDITOR.md](PORTABLE_EDITOR.md), [WINDOWS_PORTABLE.md](WINDOWS_PORTABLE.md), [BUILD_PROVENANCE.md](BUILD_PROVENANCE.md), [PACKAGING.md](PACKAGING.md) | A14/C05, D01/D05; packaging instructions do not establish signatures or support |
| [ANDROID.md](ANDROID.md), [IOS.md](IOS.md) | D02–D03; instructions/scaffolding do not establish device acceptance |
| [CLEAN_MACHINE_TEST.md](CLEAN_MACHINE_TEST.md), [PHYSICAL_DEVICE_TEST.md](PHYSICAL_DEVICE_TEST.md), [WEB_EXPORT_TESTING.md](WEB_EXPORT_TESTING.md), [BUDGETS.md](BUDGETS.md) | A13–A15, B09, C03–C06, D04; actual target evidence required |
| [GETTING_STARTED.md](GETTING_STARTED.md), [TUTORIAL.md](TUTORIAL.md), [API_REFERENCE.md](API_REFERENCE.md), [KILNSCRIPT.md](KILNSCRIPT.md), [ENGINE_OVERVIEW.md](ENGINE_OVERVIEW.md), [SUMMARY.md](SUMMARY.md), [STATE.md](STATE.md) | A04/A13, C04/C06; reconcile docs/navigation/handoff with current supported behavior |

## 11. Immediate next session

The old instruction to restart A01 is superseded by this queue and `STATE.md`.
Completed software substeps do not accept whole milestones; use STATE.md and
the linked checkpoint evidence for current executed outcomes.

1. **A09 next connected UI batch:** saved text entry and composition, with typed
   script values/events, selection/editing/focus behavior, bounded text/resource
   validation, drafts/history, saves and native/browser parity. Preserve input
   capture and existing controls/scrolling. Localization/shaping/RTL/accessibility,
   very-brief-chord/analog/per-device/multiplayer/physical-device acceptance remain
   open. Continue A09–A12 in substantial connected batches, keeping the exhausted
   interactive-authoring List/Scroll preview gate skipped.
2. **A01/A03/A07 current-source triage (RV02/RV03):** native atlas source-identity
   and renamed-bake pixel failures now reproduce and pass locally with readiness
   checks. Fresh hosted gates and Skybridge's reported clip failure remain open;
   use source-pinned evidence and bounded attempts without blocking independent
   feature work. Do not reset exhausted historical widget gates.
3. **RV01 follow-up:** retain archive contract/adversarial/export regressions.
   Broader platform/power-loss/hostile-filesystem and future live resource-streaming
   acceptance remain separate; do not repeat the completed software batch just
   because unrelated A03 identity/crash gates remain partial.

Keep deferred A02/A03/A04/A08 and sprite-stress checks visible. Hardware/independent
acceptance remains external work; it does not require repeating unavailable tests
before unrelated Phase A features. G2D still gates B01 and integrated 3D.
