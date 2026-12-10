# A09 scrolling list checkpoint — 2026-12-10

Branch `fix/a01-ci-baseline`, following 9ee5c6f, ADR-0139. Adds a specialized
vertical List container on the existing document/runtime/editor, with bounded
visible rows, typed choices, independent scroll and selection, shared fonts/input
and legacy-compatible snapshots. Runtime **v30**; game saves/preferences remain
version 1. No dependency, release or A09/G2D acceptance.
[Contract and walkthrough](../UI_LISTS_2D.md).

## Executed checks

- Locked full workspace: **1,183 Rust tests**, 13 new, pass. `just check`, strict
  full/fonts-only WASM Clippy/build/preparation and rebuilt native tools pass.
  Final focused editor Clippy/data/build passes after optional authoring wheel
  routing is removed. Matching v30 SDKs are prepared; prior v29 remains preserved.
- Ten UI tests cover model bounds/roundtrip, duplicate IDs and worst-visible-window
  quad budgeting, keyboard skip/endpoints/pages/held edges, independent wheel
  movement/clamping, row matching/disabled/outside hits, swipes/scrollbar capture,
  nonmodal input consumption, anchored option replacement, typed mutation refusal,
  legacy/invalid/kind-changed snapshots, reset/hide/option-replacement cancellation,
  bounded drawing with 256 choices and parent geometry/text/hit clipping.
- Real catalogue scripts and host builtins cover more than eight dynamic options,
  selection/reveal, text events, icon swaps, inspection game data, saved options/
  independent position, legacy missing fields, invalid restore with unchanged live
  state, and Start count 1. Editor data test covers Add/List defaults, whole draft
  history, save/reopen and failed save preserving old bytes.
- Both relocated nested browser variants pass pointer selection, disabled rows,
  wheel browsing without selection, keyboard endpoints/pages/held edge, software
  Gamepad API, actual touch swipe/cancel, actual F5/F9 across fresh runtime,
  independent selected/first-visible restoration and Start once. Inspection feeds
  game data; Back returns to moving gameplay. Five exact pixel checks cover row
  selection, clipping below the viewport, scrolled unselected row, original icon
  and script-swapped icon; no page errors. Authoring source is hidden after export,
  deployment is nested and developer-tool PATH is empty.
- Thirteen CLI native/web refusals cover invalid visible rows, out-of-range first
  row, duplicated/missing selected ID, more than 256 choices, visible-window quad
  overflow and actual old v29 SDK. Each checks its specific error and absent output;
  a generic unrelated failure cannot satisfy it. CI native runs six native cases;
  browser runs all and can synthesize an old contract if no historical SDK exists.

The guarded editor replay passes actual draft Save-before-Apply/Cancel, invalid
first-row refusal, one whole Apply/Undo/exact Redo, normal save/reopen, Add/Undo
and restoration of the exact authored source. It clicks the disabled List Preview
control and remains editable. The exact editor-saved project then passes relocated
native export with source hidden, unrelated cwd, no developer-tool PATH and resized
pointer/wheel input. Five pixel checks verify selection, clipping and image swaps.
Keyboard endpoints/pages/held edge, swipe without selection, actual F5/F9 across
process restart, independent saved position/selection, inspection data and return
to moving gameplay all pass.

The initial native harness assumed one X11 wheel notch was one row. This backend
reports three lines per notch. The final test measures one positive step, asserts
that the next equal notch doubles/clamps that position and derives the clicked
row's stable ID from the visible window. It retains independent-selection, typed
event, pixel and persistence assertions. This is a harness refinement, not a
product input failure.

Existing choice/image and slider/toggle browser regressions pass without dropping
popup/capture/persistence/preferences/image/source-refusal recovery assertions.
Seven result receipts are verified in `target/a09-lists-validation.json`; blocked
preview attempts are excluded. Python/JS syntax, YAML, local Markdown links,
whitespace and pinned mdBook 0.4.52 build pass. Master PR #31 contains the prior
feature with an identical tree; ancestry/tree checks allow a safe fast-forward
before this batch's commit, preserving working changes.

## Replay findings

The initial browser harness waited for different localStorage bytes after F5.
A paused unchanged catalogue legitimately produces identical snapshots. The final
harness observes successful standard Storage.setItem calls, then reads and
asserts actual slot data. It executes F5 through normal keyboard input and does
not invoke engine internals. Both full and fonts-only complete browser replays
pass after this correction, without weakening saved-state assertions.

The native interactive-authoring List preview/close gate exhausted three attempts.
Draft/history checks and visible preview updates passed, then normal close timed
out; screenshots and logs remain for all attempts. Optional canvas wheel routing
was removed. List screens now render statically and disable interactive Preview,
with guidance to use Play or exported games; other screen types retain preview.
This prevents exposing the unaccepted path. The separate authoring-only replay
passes full drafts/history, normal save/reopen and Add/Undo without that dependency.
Do not count the blocked preview as passed or repeat it on a new prompt. Other
previously exhausted/external gates retain their counts.

## Reproduce and scope

```sh
cargo test --locked --workspace
just check
python3 tests/native/ui_lists_smoke.py
python3 tests/native/ui_lists_export_smoke.py
node tests/web/ui_lists.cjs target/debug/web-runtime
WEB_LISTS_EVIDENCE=target/a09-lists-browser-no-physics node tests/web/ui_lists.cjs target/a09-lists-no-physics-runtime
python3 tests/native/ui_list_refusals.py
```

Builds precede serial GUI replays with isolated player/browser/editor profiles.
Native checks require Xvfb/xdotool/ImageMagick; browser checks need Chromium/
Playwright. CI uses its fonts-only SDK at `target/web-no-physics-runtime`.
Logs/snapshots/screenshots/results remain under `target/a09-lists-*`; sources,
SDKs, saves, recovery and caches are preserved. Optional native
`KILN_LISTS_EDITOR_RECEIPT` selects a retained editor result when its output path
is overridden. `ui_list_refusals.py --native-only` needs no browser SDK.

The List is specialized, bounded to 256 choices/12 visible rows and uses integer
scrolling without inertia or arbitrary nested row widgets. General containers,
search/filtering, horizontal/inertial scrolling, text entry/IME, localization/
accessibility and physical input/performance acceptance remain open. Software
Chromium touch/gamepad checks do not certify physical devices. G2D stays open.
