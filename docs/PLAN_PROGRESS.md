# Implementation and acceptance progress

Updated 2026-12-09 on `fix/a01-ci-baseline`, at the A09 dropdown/progress inventory/dialogue checkpoint. The larger-session
policy remains active. The
[engine completion plan](ENGINE_COMPLETION_PLAN.md) owns milestone status and
release gates. This summary separates available features from acceptance work.
G2D has not passed; full 3D remains paused. Historical checkpoints below retain
their original dates and claims as evidence of incremental work.

| Area | Available capabilities | Remaining acceptance / work |
| --- | --- | --- |
| A01 baseline | Historical configured baseline accepted in the plan | Current-source atlas/reference-game/artifact follow-ups remain open; see [review evidence](REVIEW_2026_12_08.md#hosted-checks-observed). |
| A02 project editing | Scene editing, transactions, undo, guarded saves and recovery | Combined inspector, multi-scene and crash/recovery acceptance. |
| A03 assets/prefabs | Asset refresh, atlases, dependency-aware moves, sprite overrides and validated/atomic streaming archives | Archive contract implemented; identity/variant propagation, arbitrary overrides and multi-file crash transactions; deferred gates remain open. |
| A04 scripting | Shared VM/host registry, functions/modules, collections/tasks, gameplay graphs and source debugging | Full debug/export acceptance and saved-physics pose divergence; bounded-attempt deferrals retained. |
| A05 rendering | Culling/capacity diagnostics, camera effects, parallax, prepared views and pointer mapping | Full split-screen authoring/host and remaining rendering/hardware acceptance. |
| A06 tilemaps | Sparse chunk traversal, terrain/collision and saved editing | Stamps/streaming and complete level-authoring/reimport acceptance. |
| A07 animation | State graphs, property timelines, cues, Scene View preview, soft skins, FK/IK, texture fades and automatic 1D trees | Full OS authoring/reimport and hardware/performance acceptance; external rig import is separate. See [advanced animation](ADVANCED_ANIMATION_2D.md). |
| A08 physics | Saved collider editing, shared queries, kinematic slopes/stairs/snap/walls, jump assistance, translating/solid rotating supports, one-way character policy, controller Inspector/starter, authored full CCD, swept sensor callbacks, contact save continuity and a combined stair/slope/platform/trigger/joint course | Arbitrary spinning/crushing and complete obstacle-course/general dynamic save-load/hardware acceptance. See [shapes](COLLIDER_SHAPES_2D.md), [movement](CHARACTER_MOVEMENT_2D.md), [jumps](PLATFORMER_JUMPS_2D.md), [platforms](MOVING_PLATFORMS_2D.md), [controller authoring](PLATFORMER_AUTHORING_2D.md), [CCD](CONTINUOUS_COLLISION_2D.md), [sensors](SWEPT_SENSORS_2D.md), [rotating supports](ROTATING_PLATFORMS_2D.md), [contact saves](CONTACT_SAVE_2D.md) and [combined course](PHYSICS_COURSE_2D.md). |
| A09 | Shared saved UI with Slider/Toggle/Dropdown/Progress drafts, stable text IDs, dynamic choices, typed events, drag/key/touch input and persistent action remapping | Images/scrolled lists/text entry, analog/per-device/multiplayer/device breadth, localization, accessibility and full acceptance. See [controls](UI_CONTROLS_2D.md). |
| A10–A12 | Existing audio, persistence, VFX and gameplay foundations | Complete the required persistence, lighting/VFX and navigation/content workflows in the plan. |
| A13–A15 | Existing diagnostics, export and reference-game checks | Runtime/editor maintenance, verified newcomer/distribution path, soak/performance/independent usability, clean-machine delivery and named G2D sign-off. |

RV01 archive software work is implemented under ADR-0134, including native
player/export resource-budget checks and atomic packing. The atlas authoring
replay now passes locally with persisted-state/scene readiness checks; fresh
hosted and Skybridge evidence remain open. See [archive evidence](evidence/A03_ARCHIVE_BOUNDARIES.md).
The first A09 settings-control batch now passes authoring/history/restart and
native/browser save/input exports; see [evidence](evidence/A09_UI_CONTROLS.md).
Persistent remapping now extends this path through capture, reset, independent
preferences and input-default history; see [remapping evidence](evidence/A09_INPUT_REMAPPING.md).
Bounded inventory/dialogue choices and progress now connect consumed items,
rewards/equipment, typed events and dynamic game saves; see [choice/progress evidence](evidence/A09_UI_CHOICES_AND_PROGRESS.md).
Next is images, longer/scrolled lists or text entry with the same complete workflows. [Session workflow](SESSION_WORKFLOW.md)
keeps unavailable gates open while independent Phase A work progresses.

Project maintenance now separates editor orchestration/panels, isolates legacy
animation helpers and shares native/browser export scenario configuration. This
does not change milestone acceptance; see [cleanup evidence](evidence/PROJECT_CLEANUP.md).

A07 reliability fixes remap copied skin bones and self-bindings and keep extreme
blend ranges finite. Real editor cross-scene rig copy/save/reopen and matching
native/browser export checks pass; see [reliability evidence](evidence/A07_COPY_AND_BLEND_RELIABILITY.md).

A07 dependency publication now protects graph/tree clip users during atlas rebuild
and clip history, and rejects prefab changes that strand skins or their bones.
See [dependency safety](evidence/A07_ANIMATION_DEPENDENCY_SAFETY.md).

A07 exact loop/Next boundary callbacks now match the visible frame, and impossible
saved clocks reject while valid paused/terminal snapshots remain compatible.
See [boundary-clock evidence](evidence/A07_BOUNDARY_EVENTS_AND_CLOCKS.md).

Recent checkpoint history:

- 5bc6e0a: saved atlas recipes and persisted asset identity allocation.
- c58b5ef: interrupted generated-atlas recovery, including actual crash/restore widgets.
- 0431883: explicit texture-clear persistence through TOML/JSON.
- cc3c971: staged joint propagation, owner remapping and atomic reference rejection.
- cebb055: per-instance sprite geometry overrides.
- 653f5ad: material/clip overrides and generated-clip reference protection.
- b186177: safe saved-source Restart preserves old run on preparation failure.
- 465328d: named allocated locals from real executing gameplay VMs.
- bb337cb: read-only watches on actual scene/entity data.
- de8c42d: shared instruction work across a gameplay tick, configuration,
  diagnostics, usage display and callback/reset/cleanup coverage.
- Current ADR-0099 checkpoint: shared function bodies, real imported call frames,
  depth/recursion guards, save-layout compatibility, and matching native/browser
  exports of the imported-function sample.

Evidence files under docs/evidence describe validation boundaries for each step.
Earlier atlas work includes actual Linux widgets and relocated native/Chromium
pixels. The shared-budget checkpoint also has actual Linux editor budget failure,
live watch and corrected-source Restart proof with unchanged manifest. Other
recent debugger paths retain headless/compiled-UI scope. No physical GPU or new
browser-runtime certification is claimed for the budget checkpoint.
A03 stays deferred. Continue A04 against the open acceptance gates above.

Current locally executable checks also pass for actual imported frame/watch/Restart
widgets and relocated native/Chromium function-call exports (4096 green pixels in
each). New native/browser CI steps retain these receipts. External hardware/device
certification is outside the user's current request; it does not block continuing
A04 software work.

Current ADR-0100 checkpoint replaces exponential graph source expansion with one
lazy case per reachable node. Depth/cycle/bounds validation and inactive branch
semantics remain guarded. Canonical v1 documents and previously oversized drafts
load without rewriting; explicit visual save upgrades to v2. See
[evidence](evidence/A04_SHARED_GRAPH_DEPENDENCIES.md).

2026-11-24 ADR-0101 checkpoint: script and editable graph projectile range, real
sensor/input parity and logical-save victory outcomes; text/boolean graph equality
pins; prevent non-stop callbacks after same-tick self-despawn. Exact resumed physics
poses diverge and remain blocked rather than retried. User policy: maximum three
focused attempts per blocked step, retain evidence and continue independent work.
See [range evidence](evidence/A04_PROJECTILE_RANGE.md).

2026-11-24 ADR-0102 checkpoint: isolated bounded expression watches over allocated
locals, explicit slots, instance state and shared game data. Normal compiler/VM
operator semantics and shared pure container reads; mutation/statement rejection,
copy/AST/instruction limits, and unchanged gameplay state/allowance regressions.
Active lexical scopes and scheduler/source stepping remain open. See
[expression evidence](evidence/A04_EXPRESSION_WATCHES.md).

2026-11-24 ADR-0103 checkpoint: compiler lexical binding ranges, current-frame
active local inspection, strict active:NAME/scope(name) watches and shadowing
resolution. Preserve allocated views; filter before preview bounds. Initialized
parameter/local lifetimes and loop exits/continue/completion are checked. See
[scope evidence](evidence/A04_LEXICAL_SCOPES.md).

2026-11-24 ADR-0104 checkpoint: actual source-line breakpoints, imported statement
stops and resumable scene/attachment ticks with frozen events/input/time and
unchanged remaining budgets. Stop abandons pending commands; unfinished saves
reject. Widget functional checks were observed, but the whole replay gate remains
incomplete after three attempts (setup-baseline assertion). Per user policy stop
retrying that gate and continue to A05; A04 remains PARTIAL with UI-debug/production
and saved-physics continuation limits. See [source evidence](evidence/A04_SOURCE_CONTINUATION.md).

2026-11-25 ADR-0105 checkpoint: offscreen sprites no longer starve visible queue
slots; conservative actual-quad bounds include pivot, scale and rotation. Invalid
views reject before world traversal. Renderer counters and world-capacity/fallback
warnings are exposed in all three hosts. Stress fixtures are generated, not checked
in as large TOMLs. See [A05 evidence](evidence/A05_CULLING_AND_CAPACITY.md).

2026-11-25 ADR-0106 checkpoint: authored full-width/height world dead zones,
minimal follow outside the box, validation before camera-state commit, finite
projection/mapping arithmetic and v7 tool compatibility. Native/browser exact
inside/outside pixel bounds plus default-game replays pass. See
[camera evidence](evidence/A05_CAMERA_DEAD_ZONES.md).

2026-11-25 ADR-0107 checkpoint: script-triggered deterministic bounded camera
shake, cancellation and shared editor/native/browser delivery, without follow
feedback. Runtime v8 tools rebuilt; v7 export rejected. Native/browser motion and
exact-rest replays pass for expiry and cancellation. A05 remains PARTIAL; next
transitions/parallax/split views. See [shake evidence](evidence/A05_CAMERA_SHAKE.md).

2026-11-27 ADR-0108 checkpoint: interruptible smooth scripted camera pan/zoom,
endpoint holding, cuts and cancellation to current authored follow. Shared effect
queue/adapter provides editor/native/browser parity, pause and callback atomicity.
Contract v9 tools rebuilt. See [transition evidence](evidence/A05_CAMERA_TRANSITIONS.md).
A05 stays PARTIAL; parallax/multiple views and deferred A03/A04 gates remain open.

2026-11-27 ADR-0109 checkpoint: authored per-sprite parallax factors/anchors,
validated editor controls/undo, logical-save preservation and shared pre-cull
geometry adjustment. Authoring stays in world coordinates; Play previews camera
scrolling. Contract v10 tools rebuilt; old runtime rejected. A05 remains PARTIAL;
tile/particle/repeated backgrounds and split views remain separate work. See
[parallax evidence](evidence/A05_SPRITE_PARALLAX.md).

2026-11-27 ADR-0110 checkpoint: independent prepared sprite-view uploads, stale/
foreign resource rejection and pending-queue cleanup on texture replacement.
Bounded viewport routing and clipped gameplay pointer validity reach all current
hosts; source-debug/UI/attached callbacks retain captured validity. Real two-view
GPU pixels and native/browser pointer phases pass. Contract v11 tools rebuilt.
Authored split-screen scheduling/configuration remains open; A05 stays PARTIAL.
See [view/input evidence](evidence/A05_VIEW_UPLOADS_AND_POINTERS.md).

2026-11-27 A05 checkpoint: reject gameplay pointer mapping for collapsed/nonfinite
projections and clear stale draw-call diagnostics on texture replacement. User
now authorizes advancing sequentially through A07; A05 remains PARTIAL with
remaining split-screen/rendering acceptance open.

2026-11-27 A06 ADR-0111: sparse render/collision queries visit stored chunks,
retain deterministic order and reject invalid geometry. Saturating map extents
and checked atlas dimensions remove overflow paths. Focused core/runtime tests
and just check PASS. A06 remains PARTIAL; advancing to authorized A07 work.

2026-11-27 A07 ADR-0112: authored ping-pong and speed, canonical f64 frame/event/
seek timeline, silent pause and speed-correct transition leftovers. Nondefault
controls survive snapshots and editor undo/redo. Full workspace 907 Rust /49
Python, quality/WASM and native/browser sparse-map/playback/pointer fixtures PASS.
A05/A06/A07 stay PARTIAL; requested progression stops at A07. See
[A06/A07 evidence](evidence/A06_A07_SPARSE_MAPS_AND_PLAYBACK.md).

2026-11-27 ADR-0113: character animation state machines with ordered conditions,
finite numeric/bool parameters, wildcard interrupts and one-shot finish edges.
Validated inspector drafts, component undo/redo, script callback atomicity and
logical saves are integrated. Native/browser real-keyboard movement/action/idle
replays pass. v13 tools rebuilt. A07 stays PARTIAL; blend/timeline/rig acceptance
remains open. See [character-state evidence](evidence/A07_CHARACTER_STATES.md).

2026-11-27 A07 ADR-0114: saved script cutscene movement/tint tracks with four
curves, pause/seek/cancel and shared bounded ownership. Camera-follow rig demo
passes native/browser exports. 924 Rust tests, 49 Python helpers, quality and
strict WASM checks pass; v14 rejects stale SDKs. A07 remains PARTIAL; graphical
timeline, general/audio/event tracks, blending and skeletal rigs/IK remain open.
See [cutscene evidence](evidence/A07_CUTSCENE_TWEENS.md).

2026-11-28 A07 ADR-0115: local rotation and XY scale join saved cutscene tracks.
Multi-turn spins and positive squash/stretch share pause/seek/cancel and capacity.
Fixed script Transform/Sprite removal using single-component ECS removal.
Contract v15; A07 remains PARTIAL. See
[transform evidence](evidence/A07_TRANSFORM_TWEENS.md).

2026-11-28 A07 ADR-0116: graphical source-backed cutscene keyframes, easing,
value scrubbing and undo/redo in Animation Editor. Embedded authoring data reloads
from canonical generated scripts; guarded source staging/saving preserves manual
and external edits. 934 Rust tests and quality checks pass. Existing v15 runtime
contract retained. A07 stays PARTIAL; scene preview, broad/audio/event tracks,
blending and skeletal rigs/IK remain open. See
[composer evidence](evidence/A07_CUTSCENE_COMPOSER.md).

2026-11-28 A07 ADR-0117: Scene View draw-only preview/restoration, saved once-only
sound/signal cues, two-take property blending and cutout skeletal creation plus
weighted FK/IK. Runtime v16; 946 Rust tests, quality and strict WASM checks pass.
The supported skeleton uses rigid single-bone sprite skins. Soft weighted vertex
meshes, atlas crossfades, automatic blend trees and full OS/performance acceptance
remain open. See [workflow evidence](evidence/A07_ANIMATION_WORKFLOWS.md).

2026-11-28 A07 ADR-0118: actual soft multi-influence vertex skins, dual-texture
crossfades and automatic parameter-driven 1D clip trees. Bind/weight/threshold/fade
controls persist through project transactions and logical saves. 953 Rust tests,
49 Python helpers, quality/WASM and native/browser intermediate-pixel checks pass.
Runtime v17; requested features implemented with documented bounds. Full OS and
hardware acceptance remains open. See [evidence](evidence/A07_ADVANCED_ANIMATION.md).
