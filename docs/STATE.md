# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A09 saved scrolling List,
2026-12-10, following 9ee5c6f (named images). The user authorizes larger connected
batches and skipping exhausted/unavailable gates. ADR-0139 owns this batch.
A09/A12/G2D remain PARTIAL; integrated 3D stays gated.

## Done

- List kind on existing UI document, layout, fonts, drawing, input, scripts and
  snapshots. Up to 256 stable-ID choices, 1–12 visible rows, optional empty
  selection and independent integer first-visible row. Dropdown remains capped
  at eight. Only the visible window draws; worst-window budgeting stays within
  16,384 screen quads. All labels still enter font baking and validation.
- Selection and scrolling are separate. Up/Down/Home/End/PageUp/PageDown skip
  disabled choices and reveal selection. Tab/Left/Right use normal navigation;
  held directions act once. Matching pointer release selects; disabled/blank rows
  do not click through. Wheel, swipe and scrollbar scrolling do not select or
  create value events. Capture cancels on reset/hide/disable/options/screen/load,
  including nonmodal gameplay capture through release. Parent clips apply to
  row backgrounds, text, scrollbar and hits.
- Wheel positions and bounded row events survive host/fixed-tick boundaries in
  editor Play, player and browser. Queues cap at 64 events, +/-256 rows/event.
  Touch cancellation clears pending gesture input rather than selecting a row.
- ui_get_value/ui_set_value share strict active-screen text IDs. Setters reveal
  selection and create no synthetic event. ui_set_options supports List's larger
  count, preserves surviving selection/first-visible anchor and clamps position.
  Invalid types/IDs/count/budget replacements remain atomic. Version-1 snapshots
  add optional options/selection/first-row fields; authored visible-row count
  stays static. Legacy defaults and invalid/kind-changed atomic restore work.
- UI Designer Add List and compact choices/viewport drafts use Apply/Cancel,
  one UI Undo/exact Redo, invalid publication refusal and normal save/reopen.
  Static authoring preview renders lists. Interactive List authoring Preview is
  disabled with guidance to use Play/exports, because its native preview/close
  gate exhausted three attempts. Other screen types keep interactive preview.
- Existing inventory/dialogue sample gains HUD Browse items -> catalogue with
  twenty choices, locked key, seventeen relics, image selection preview,
  inspection game data and Back to moving gameplay. No disconnected example or
  parallel widget model. Guide/evidence/budgets/plan/sample provenance/CI updated.
- Runtime v30; game save/preferences stay version 1. No dependency or release.
  Native editor/player/CLI and full/fonts-only WASM SDKs rebuilt. Prior v29 SDK
  preserved at target/a09-lists-prior-web-runtime-v29/; old SDKs/caches/saves kept.

## Executed validation

- Locked full workspace: 1,183 Rust tests pass (13 new). Ten UI behavior/model/
  drawing tests, two real runtime/script/save tests and one editor history/
  persistence test. just check passes; final focused editor data/Clippy/build
  passes after guarding unsupported interactive authoring preview. Strict full/
  fonts-only WASM Clippy/build/preparation and 55 Python checks pass.
- Tests cover bounds/IDs/roundtrip/budget/virtualized draw, disabled/held/page
  navigation, independent wheel/clamping, row matching and outside release,
  swipe/scrollbar capture, anchored dynamic replacement, invalid atomic typed
  mutation/restore, legacy fields, input cancellation and parent text/hit clipping.
  Runtime verifies 30 dynamic options, actual catalogue scripts, icon swaps,
  inspection values, save/legacy restoration and controller Start count 1.
- Guarded real editor replay passes draft Save/Cancel/Apply, invalid offset,
  one Apply/Undo/exact Redo, normal save/reopen, Add/Undo and exact source
  restoration. Clicking the disabled interactive Preview leaves authoring usable.
  Receipt: target/a09-lists-editor-guarded/result.json. Earlier authoring-only
  replay also passes; failed interactive attempts retain screenshots/logs.
- Exact editor-saved project passes relocated native export at 640x480, source
  hidden, unrelated cwd, empty developer-tool PATH. Typed pointer selection,
  wheel without selection, clipping, keyboard pages/endpoints/held edge, swipe,
  actual F5/F9 across fresh processes, independent position/selection, inspection
  and Back/movement pass. Five image/row/clipping pixels match expected bytes.
  Initial wheel harness assumed one notch = one row; X11 reports three lines.
  Final test measures the step and asserts proportional/clamped browsing and
  typed selected row identity, without changing the product or dropping checks.
- Both relocated nested browser variants pass five exact pixel checks, disabled
  rows, wheel without selection, typed pointer selection, keyboard endpoints/
  pages/held edges, software Gamepad API and actual CDP touch swipe/cancel.
  Actual F5/F9 across fresh runtime restores independent first-row/selection with
  Start once; inspection/back/movement pass, with no page errors. The first
  harness required changed localStorage bytes for unchanged paused saves. Final
  replay observes actual successful Storage.setItem calls from F5, then asserts
  saved data; identical valid snapshots no longer time out.
- Thirteen native/web invalid exports refuse before output publication for the
  intended error: visible-row/offset limits, duplicate/missing selection, >256
  choices, quad overflow and old v29 SDK. Native CI runs six native cases without
  SDK; browser runs all and can synthesize an old contract if historical SDK is
  absent. Result: target/a09-lists-refusals/result.json.
- Existing choice/image and slider/toggle browser regressions pass, retaining
  old image pixels, popup/input isolation, preferences, source-refusal recovery,
  actual saves and movement assertions. Seven passing receipts are verified in
  target/a09-lists-validation.json; blocked preview attempts are excluded.
  Python/JS syntax, CI YAML, 644 local Markdown targets/whitespace and pinned
  mdBook 0.4.52 build pass. Builds precede serial isolated GUI/browser replays.
- Logs and receipts: target/a09-lists-*.log and a09-lists-{editor-guarded,native,
  browser,browser-no-physics,refusals}/ under target/. Contract UI_LISTS_2D.md;
  evidence evidence/A09_UI_LISTS.md. Generated artifacts remain outside Git;
  local checks and CI wiring are not fresh hosted CI or release acceptance.

## Remaining acceptance and prior limitations

- Native interactive-authoring List preview/close: BLOCKED after 3 attempts this
  session. Attempts 1/2 exercised wheel routing and attempt 3 pointer preview;
  draft/history/preview rendering passed, then normal close timed out. All
  screenshots/logs retained in a09-lists-editor*, including normal-close-timeout.
  Optional canvas wheel routing was removed and List interactive Preview is
  disabled. Do not retry without changed evidence or explicit direction. Normal
  authoring/save/reopen and native/browser runtime input pass independently.
- List is a specialized vertical container, not arbitrary nested scroll widgets.
  General containers, horizontal/inertial scrolling, arbitrary row widgets,
  searching/filtering, tooltips/nine-slice/drag-drop/UI animation, text entry/IME,
  localization/font fallback/shaping/RTL/plurals/accessibility and full content/
  physical hardware acceptance remain open. A09/A12/G2D are not accepted.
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

Continue a connected A09 general saved scroll-container batch, using clipped
child widgets and focus reveal on the existing resource/input/save foundations.
Keep drafts/history/validation, scripts and matching native/browser exports
connected. Text entry/IME and localization/accessibility remain separate work.
Advance independent Phase A work when only exhausted/external gates remain;
preserve G2D and all attempt counts. Do not repeat this completed List batch or
the exhausted List preview/close gate on the next continuation.

Master advanced to d44e258 (PR #31), containing 9ee5c6f with an identical committed
tree. Verified ancestry/tree equality and safely fast-forwarded the feature
branch with working changes preserved. No rebase or force push.
