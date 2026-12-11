# A09 child scroll-container checkpoint — 2026-12-10

Branch `fix/a01-ci-baseline`, following e89b248, ADR-0140. Adds saved vertical Scroll
containers for ordinary child widgets, nested wheel handling, reachable keyboard
focus/reveal, swipe ownership, content/position authoring and persisted fractions.
The existing inventory gains image/label/button cards and inspection game data.
Runtime **v31**, game saves/preferences version 1, no dependency or release.
[Contract and walkthrough](../UI_SCROLL_CONTAINERS_2D.md).

## Executed validation

- Final locked workspace: **1,200 Rust tests**, 17 new, pass. `just check`, native
  editor/player/CLI builds and strict full/fonts-only WASM Clippy/build/preparation
  pass. Prior v30 SDK is preserved at target/a09-scroll-prior-web-runtime-v30/.
- Fourteen focused UI tests cover finite model/roundtrip/bounds, transformed child
  layout, wheel without focus jumps or events, automatic/explicit directional
  and Tab reveal, focused container pages/endpoints/held edges, deferred button
  clicks versus swipes, nested wheel boundaries and inner/outer reveal, normalized
  setter/legacy/invalid restore, ordinary/partial clipping and disabled ancestry,
  text/resize, clipped image UVs, cancellation on reset/hide/programmatic moves,
  child Slider/List gesture ownership, and off-screen child budget enforcement.
- Two real runtime tests cover rich child card inspection, typed numeric setters,
  wheel position, focus reveal, game data, Start once, save/legacy restoration and
  invalid JSON refusal with unchanged live state. Editor data test covers parented
  children, whole content/position history, save/reopen, cycle refusal and old
  bytes preserved on invalid save. Existing UI control/List runtime suites pass.
- Initial full/fonts-only relocated browser exports pass the complete rich-card
  flow: source hidden, nested deployment, clipped image and viewport-edge pixels,
  wheel retaining off-screen focus without clicks, child inspection, Tab reveal,
  scrollbar/pages/endpoints/held edges, actual CDP touch swipe/cancel, actual F5/F9
  across fresh runtime, independent position/focus restoration, Start once,
  script reset without child events, Back and moving gameplay, with no page errors.
  Final matching SDK replays run after the authored-baseline restore refinement.
- Thirteen native/web CLI refusals check the intended malformed height/offset,
  parent cycle/missing parent, hidden-child quad overflow, unsupported Scroll
  action and old v30 SDK errors before output publication. The cycle assertion
  uses the actual existing `Cyclic/deep UI parent` diagnostic. Native CI runs six
  native cases; browser runs all, with old-contract fallback only when a historical
  SDK is absent.

Final full/fonts-only browser replays pass on rebuilt matching SDKs after the
legacy-baseline fix. The corrected editor replay passes actual Add Scroll,
Save-before-Apply/Cancel, whole content/position Apply in one Undo/exact Redo,
normal save/reopen, reset/delete restoring exact source and guarded preview.
The exact editor-saved project passes relocated native export at 640x480 with
source hidden and developer tools absent from PATH: clipped child image pixels,
wheel without activation, typed inspection, swipe cancellation, scrollbar,
keyboard pages/endpoints/held edges, child reveal, actual F5/F9 across processes,
independent off-screen focus/offset, Start once, script reset and movement.

Existing List and choice/image browser regressions pass, retaining prior pointer/
touch/gamepad/selection/popup/restore/recovery/image/gameplay assertions. Seven
passing receipts are checked in target/a09-scroll-validation.json; prior blocked
preview checks are excluded. Python/JS syntax, CI YAML, Markdown links/whitespace
and pinned mdBook 0.4.52 build pass. No new preview attempt is made.

## Findings and bounded scope

A new test reproduced a legacy restore error after startup focus reveal: the
live fraction was 0.725 instead of the authored 0.0 when an old save omitted the
new field. UiRuntime now retains a private authored-fraction baseline and resets
candidate defaults before applying saved overrides. The map is not serialized;
invalid restores remain atomic. The new case and all workspace tests pass.

The first editor replay passed creation, draft Save/Cancel/Apply, whole Undo/Redo
and normal save/reopen. Its reset step clicked beside the restored widget's actual
selector, leaving its Inspector closed; retained screenshot and saved data expose
that setup error. The corrected replay explicitly selects the visible container
label before editing. No authoring assertion is removed. Image UV comparison
allows normal f32 interpolation rounding; geometry and expected crop stay exact.
Directional focus prefers the same scroll group so off-screen siblings remain
reachable instead of selecting an unrelated overlapping background control.

The prior native interactive-authoring List preview/close gate remains BLOCKED
at three attempts. No attempt is added here. List/Scroll screens disable interactive
Preview and provide static rendering; Play and exports own input acceptance.
Horizontal/inertial scrolling, nested swipe handoff, arbitrary virtualized rows,
filtering/search, text entry/IME, localization/accessibility and physical hardware/
performance remain open. A09/A12/G2D are not accepted.

## Reproduce and receipts

```sh
cargo test --locked --workspace
just check
python3 tests/native/ui_scroll_smoke.py
python3 tests/native/ui_scroll_export_smoke.py
node tests/web/ui_scroll.cjs target/debug/web-runtime
WEB_SCROLL_EVIDENCE=target/a09-scroll-browser-no-physics node tests/web/ui_scroll.cjs target/a09-scroll-no-physics-runtime
python3 tests/native/ui_scroll_refusals.py
```

Builds finish before serial isolated GUI/browser replays. Native checks require
Xvfb/xdotool/ImageMagick; browser uses Chromium/SwiftShader/Playwright. CI uses
its fonts-only SDK at target/web-no-physics-runtime. Optional
KILN_SCROLL_EDITOR_RECEIPT selects a retained editor result if its evidence output
was overridden. Logs/snapshots/screenshots/results stay under target/a09-scroll-*;
SDKs/caches/saves/recovery and failed diagnostics are preserved outside Git.
Local results and CI wiring do not establish fresh hosted CI or release acceptance.
