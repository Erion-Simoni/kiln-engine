# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A09 saved child Scroll containers,
2026-12-10, following e89b248 (scrolling List). ADR-0140 owns this connected batch.
The user continues to authorize larger batches, feasible checks and moving past
exhausted/unavailable gates. A09/A12/G2D remain PARTIAL; integrated 3D stays gated.

## Done

- Saved vertical Scroll kind holds ordinary child widgets, including image/
  label/button Panels, Slider/List controls and nested Scroll. Finite content
  height 0..1,000,000 logical pixels and normalized 0..1 offset. Effective range
  is max(content height - viewport height,0); fraction survives viewport resize.
- Shared layout transforms virtual content and clips every ancestor for drawing,
  text/image UVs and hits. Reachable focus clips distinguish off-screen children
  that can be revealed from content blocked by ordinary/partial clipping or hidden/
  disabled ancestry. Directional navigation prefers the same scroll group; Tab/
  explicit links reveal inner-to-outer parents minimally. Wheel browsing preserves
  current focus; keyboard interaction reveals it again. Containers support focused
  arrows/pages/Home/End with held-edge behavior.
- Wheel follows the top pointer owner to enabled scroll ancestors and bubbles
  when the nearest cannot move. Background/button swipes defer activation and
  cancel child clicks when panning begins; track/thumb drag is consumed. Child
  Slider/List gestures remain local. Reset/hide/disable/screen/load/programmatic
  moves cancel captured children and owned popups. Nonmodal interaction consumes
  gameplay input through release. No synthetic child/value events from scrolling.
- Numeric ui_get_value/ui_set_value access normalized active-screen positions;
  invalid types/ranges/nonfinite values preserve old state. Optional snapshot
  scroll_offset retains position independently of focus. Legacy snapshots restore
  authored fractions even after initial focus reveal: a private per-document
  baseline resets candidate defaults before applying overrides. Invalid/kind-
  changed restoration stays atomic; map/captures are not serialized.
- Editor Add Scroll, Parent relationships and content/position Apply/Cancel use
  existing history and source persistence. Save excludes drafts, one Apply is
  one Undo/exact Redo, and bad parent/offset publication preserves old bytes.
  Static authoring preview works. Interactive Scroll/List authoring preview stays
  disabled under the prior exhausted List preview/close gate; no retry here.
- Existing inventory adds HUD Inventory cards -> satchel with six rich child
  Panels, image/label/inspection Button, Back to top script setter and Back to
  moving gameplay. Inspection and normalized position connect to saved game data;
  previous catalogue/equipment/choices remain available. Guide/evidence/plan,
  budgets/changelog/sample/CI are updated. No parallel UI or disconnected demo.
- Runtime v31; game saves/preferences version 1. No dependency or release. Matching
  editor/player/CLI and full/fonts-only WASM SDKs rebuilt. Prior v30 is preserved
  at target/a09-scroll-prior-web-runtime-v30/; earlier SDKs/caches/saves remain.

## Executed validation

- Final locked workspace: 1,200 Rust tests pass (17 new: 14 focused UI, 2 runtime,
  1 editor data). just check and strict full/fonts-only WASM Clippy/build/runtime
  preparation pass. Final focused text clipping assertion and 55 Python checks
  pass. Builds precede serial isolated editor/native/browser replays.
- Tests cover finite bounds/roundtrip, transformed children, wheel/focus separation,
  minimal Tab/directional/explicit reveal, pages/held edges, button click versus
  swipe, nested boundary bubbling and reveal, typed/atomic/legacy snapshots,
  partial/ordinary clipping/disabled ancestry, resize/text/image UV clipping,
  reset/hide/programmatic cancellation, child Slider/List ownership and hidden
  child quad budgets. Scrolling does not remove existing widget/quad/font limits.
- New legacy case first reproduced fraction 0.725 instead of authored 0.0 when
  startup focus reveal preceded restoration of a save lacking scroll fields.
  Retaining authored baselines resolves it; full suite and matching SDK rebuilds
  repeat for this real save-path fix. Log a09-scroll-legacy-observation.log.
- Real runtime scripts cover rich-card inspection, wheel and keyboard reveal,
  normalized builtins, game data, Start once and exact/legacy/invalid JSON saves.
  Editor data checks parented children, grouped history, reopen, cycle rejection
  and failed Save preserving previous file bytes.
- Actual editor replay passes Add, draft Save/Cancel/Apply, whole content/position
  Undo/exact Redo, normal save/reopen and reset/delete restoring source. Initial
  replay clicked beside the restored selector, leaving Properties closed; saved
  data/screenshot expose the harness issue. Corrected replay selects the actual
  visible label; all assertions pass. Receipt a09-scroll-editor-final/result.json.
- Exact editor-saved project passes relocated native export at 640x480, authoring
  source hidden, unrelated cwd and empty developer-tool PATH. Child image pixels/
  clipping, wheel without activation, typed inspection, swipe cancellation,
  scrollbar/pages/endpoints/held edge, focus reveal, actual F5/F9 across process
  restart, independent position/off-screen focus, Start once, script reset and
  movement pass. Native wheel uses the measured platform step and inverse scroll;
  it does not assume a universal notch size.
- Both final relocated nested browser variants pass four exact image/edge pixels,
  wheel retaining off-screen focus, typed child clicks, Tab reveal, scrollbar/
  pages/endpoints/held edge, actual CDP touch swipe/cancel, F5/F9/fresh runtime,
  independent saved focus/position, Start once, script reset without child events,
  inspection/back/movement and zero page errors. Source is hidden after export;
  developer-tool PATH is empty. Matching v31 full/fonts-only SDKs are used.
- Thirteen actual native/web refusals check specific bad height/offset, cyclic or
  missing parents, hidden-child quad overflow, Scroll action and old v30 SDK
  errors before output publication. Native CI runs six native cases without SDK;
  browser runs all with old-contract fallback only if historical SDK is absent.
- Existing List and choice/image browser regressions pass with prior touch/
  keyboard/software-gamepad/popup/capture/save/recovery/pixel/movement assertions.
  Seven passing receipts are checked in target/a09-scroll-validation.json;
  blocked authoring preview is excluded. Python/JS syntax, YAML, local Markdown
  links/whitespace and pinned mdBook 0.4.52 build pass.
- Logs target/a09-scroll-*.log; snapshots/screenshots/results under target/
  a09-scroll-{editor-final,native,browser,browser-no-physics,refusals}/, regressions
  a09-scroll-{list-regression,choices-regression}/. Contract
  UI_SCROLL_CONTAINERS_2D.md; checkpoint evidence/A09_UI_SCROLL_CONTAINERS.md.
  Generated artifacts remain outside Git. Local checks/CI wiring do not establish
  fresh hosted CI, physical reference hardware or release acceptance.

## Remaining acceptance and prior limitations

- Native interactive-authoring List preview/close remains BLOCKED at 3 attempts
  from the prior session. No attempt is added here. Scroll/List screens use static
  authoring and disabled interactive Preview with guidance to Play/exports.
  Preserve earlier screenshots/logs and do not retry without changed evidence or
  explicit user direction. Normal authoring/save/reopen and exported input pass.
- General vertical child containers and specialized List are implemented software
  batches. Horizontal/inertial scrolling, nested swipe handoff, arbitrary virtualized
  row widgets, filtering/search, tooltips/nine-slice/drag-drop/UI animation, text
  entry/IME, localization/font fallback/shaping/RTL/plurals/accessibility and full
  content/device/performance acceptance remain open. A09/A12/G2D are not accepted.
- Input remains merged: all very brief modifier chords between ticks, Meta/layout
  breadth, analog capture, per-device/multiplayer routing, glyphs/vibration/
  dead-zone controls and full touch/hot-plug/physical hardware acceptance remain
  open. Project picker captures keyboard chords; player also captures buttons.
- A03 RV01 software contract remains implemented: 64 MiB buffered entry/256 MiB
  current player payload, streaming without a package ceiling. Immutable mmap,
  hostile-filesystem/power-loss/Windows/performance and HTTP WebArchiveLoader
  remain open. Local atlas resolved on attempt 3; fresh hosted CI and reported
  Skybridge clip failure remain open. Prior CI-log HTTP403 is one unavailable
  attempt; do not loop without changed access.
- A08 obstacle-course/general dynamic save-load/hardware/performance acceptance
  remains open. Logical pairs do not serialize solver caches; arbitrary spinning,
  rotating one-way carrying/crushing remain open. One-way policy targets horizontal
  surfaces and carrying uses completed snapshots.
- A07 full OS authoring/reimport/external rigs/hardware and A05/A06 gaps remain.
  A04 source widget exhausted three attempts; older general saved-physics pose
  divergence remains deferred. A03 identity/override/crash-transaction and A02
  combined Inspector remain deferred. Browser sprite_offscreen/sprite_overflow
  timeouts stay blocked, not passed. New prompts do not reset attempt counts.
- Preserve APIs/history/samples, SDKs/caches/saves/recovery. Controllers assume
  stationary ancestors and one movement owner per body. No G2D sign-off.

## Next

Continue a connected A09 saved text-entry/composition batch with typed values/
events, selection/editing/focus, bounded validation, scripts, drafts/history,
saves and native/browser parity. Reuse input capture/scrolling/font foundations;
keep localization/shaping/RTL/accessibility and physical device breadth visible.
Advance independent Phase A work when only exhausted/external gates remain;
preserve G2D and all attempt counts. Do not repeat completed scroll/List batches
or the exhausted interactive-authoring preview gate on the next continuation.
