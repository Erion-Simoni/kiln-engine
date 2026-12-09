# A09 dropdown/progress checkpoint — 2026-12-09

Branch `fix/a01-ci-baseline`, ADR-0137, following 3b24bb9. This connected batch
adds authored Dropdown/Progress kinds, Apply/Cancel history, text-valued stable
choices, a bounded popup, dynamic script options and version-1 game snapshots.
Runtime **v28**, no dependencies/preferences/game-save version change.
[Contract and walkthrough](../UI_CHOICES_AND_PROGRESS_2D.md).

## Executed checks

- Locked full workspace: **1,156 Rust tests** pass (15 new). Focused final UI/font
  and editor checks pass after focus-color/draft-layout refinements. `just check`,
  native tools, strict full/fonts-only WASM Clippy/build/preparation and **55**
  Python checks pass. Matching SDKs are rebuilt; prior v27 remains cached.
- Model/input tests cover option IDs/labels/count/budgets, finite progress ranges,
  typed setters, no synthetic events, stable-ID preservation/removal, disabled
  choices, pending versus committed selection, popup cancel/Tab/held release,
  pointer priority/outside consumption, clipped/bounded geometry, focus/reset,
  exact fill geometry, legacy/default/invalid restore and nonfinite viewport
  refusal. Custom fonts bake authored choice characters through the same atlas.
- Actual inventory/dialogue scripts consume a potion and remove it from choices,
  update health, deliver text events, skip disabled replies, earn/enable/equip a
  key and drive the proof. JSON save/load retains dynamic options/selection/
  progress with Start count 1 and no popup; missing new fields default to authored
  state. Invalid restore/options and wrong widget/types preserve candidates.
- Real editor replay passes Save-before-Apply, Cancel, invalid bounds/duplicate
  ID refusal, whole Progress/Dropdown Apply in one Undo UI/exact Redo UI, save/
  reopen, restoration of exact authored data, Add controls and Undo. Live Play
  consumes items, saves an open popup, loads with it closed, completes dialogue/
  equipment and moves the hero. Sources and authored document remain exact.
- Both relocated nested browser variants pass pointer/touch, keyboard and software
  Gamepad-API selection, disabled rows without click-through, outside consumption,
  held-key edges, popup-only Cancel and dynamic items/progress across actual F5/F9.
  The final proof has **1024 green / 64 blue pixels**, no page errors. Source is
  hidden and export PATH contains no developer tools. Final replays use the
  focused dropdown color and rebuilt matching v28 runtimes.

The exact editor-saved project also passes relocated native export with source
hidden, unrelated cwd and no developer-tool PATH. At 640×480, actual resized
pointer selection blocks disabled/outside click-through; consumed options and
progress survive process restart/F9 with no popup and Start count 1. Dialogue
unlocks the key, equipment drives gameplay and the proof has **4096 green / 256
blue pixels**. Existing slider/toggle native/browser exports, browser remapping
and menu/audio/controller/save checks pass. Four shared exports (projectile_range
and advanced_animation on both targets) retain their bounds/fade/tree assertions.
Four malformed Dropdown/Progress exports and an old v27 SDK refuse before
publication; receipts are under target/a09-choices-refusals/.

## Replay refinements and boundaries

The first browser replay captured F5 while Enter was still queued behind Home.
The shared host intentionally processes one queued key edge per UI tick. Waiting
for the saved pending-selection state before Enter fixes the replay and also
verifies that Home alone does not commit a popup choice. Assertions remain exact.

An initial font test was run without the optional fonts feature; feature-gating
that resource test and explicitly running the fonts-enabled suite fixes the
harness. Snapshot legacy JSON stays in runtime tests, which already depend on
serde_json; UI tests use snapshot data directly. No dependency was added.
Editor observation exposed cramped option fields; sized ID/label fields and
control drafts above styling make options readable and reachable. Closed
Dropdown focus now uses its focus color. Affected targets/suites are rebuilt
before final GUI replays; old SDKs, saves, caches and recovery are preserved.

Syntax/YAML/whitespace pass; all 649 local Markdown targets exist and pinned
mdBook 0.4.52 builds. Thirteen live/export/refusal result receipts are checked in
target/a09-choices-validation.json. Master's PR #30 merge contains the previous
feature commit with an identical tree; the local feature branch fast-forwards
before committing this batch, preserving its working changes.

## Reproduce and receipts

```sh
cargo test --locked --workspace
cargo test --locked -p kiln-ui --features fonts
just check
python3 tests/native/ui_choices_smoke.py
python3 tests/native/ui_choices_export_smoke.py
node tests/web/ui_choices.cjs target/debug/web-runtime
WEB_CHOICES_EVIDENCE=target/a09-choices-browser-no-physics node tests/web/ui_choices.cjs target/a09-choices-no-physics-runtime
```

Native replay needs Xvfb/xdotool/ImageMagick and matching tools. Browser replay
needs Playwright/Chromium. CI prepares its fonts-only SDK at
`target/web-no-physics-runtime` and retains logs, failures, snapshots/screenshots
and result receipts from all four new replays. Local evidence is under
`target/a09-choices-{editor,native,browser,browser-no-physics}/`; build/suite logs
are `target/a09-choices-*.log`. Generated artifacts stay outside Git. Replays
are serial after builds, using isolated project/browser/player data.

This is Linux Xvfb/software graphics and Chromium/SwiftShader software acceptance.
No physical controller/touch/display, full accessibility, RTL/shaping or hardware
performance acceptance is inferred. Menus have at most eight choices; long/
scrolling lists, images, text entry/IME and full inventory/dialogue content remain
open. A09/A12/G2D are not accepted; old deferred gate attempt counts are unchanged.
