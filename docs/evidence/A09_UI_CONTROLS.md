# A09 saved settings-control checkpoint — 2026-12-09

Branch `fix/a01-ci-baseline`, ADR-0135. The connected batch adds authored
Slider/Toggle kinds, atomic slider drafts/history, bounded shared input/drawing,
typed script events, independent player preferences and dynamic UI saves.
Runtime contract **v26**; gameplay save version **1**. [Contract and walkthrough](../UI_CONTROLS_2D.md).

## Executed checks

- All **1,131** locked workspace Rust tests and **55** Python checks pass,
  including 16 new Rust regressions: validation and
  serialization/budgets, typed/nonfinite/out-of-range setters, partial endpoint
  stepping, fully clipped focus/hits, pointer capture/quick edges/coalescing,
  keyboard/gamepad held edges, hide/disable/focus reset, drawing, atomic invalid
  restore and actual legacy JSON without control fields. Real sample scripts
  verify capture, preferences, gameplay effects and Start-once restore. Editor
  tests cover history, Save/Save As refusal and untouched color-picker painting.
- `just check`, native editor/CLI/player build, strict default and fonts-only
  WASM Clippy/build/preparation pass. The unchanged v25 SDK is preserved under
  target/a09-prior-web-runtime-v25; v26 SDKs are separately prepared. Actual v25
  export refuses before output publication.
- Real editor replay passes: select/inspect without changing exact colors,
  unapplied draft excluded from Save, Cancel, invalid range Apply refusal,
  complete valid Apply in one Undo UI/exact Redo UI, save/reopen and ordinary Add
  Slider/Toggle followed by Undo. Live modal input captures gameplay while world
  ticks. Held Space toggles once; speed/tint survives F5/F9 with Start count 1;
  speed 90 drives movement. Stop/Save preserves exact authored UI/source bytes.
- Relocated native export of that editor-saved project passes with source hidden,
  unrelated working directory and empty developer-tool PATH. Actual pointer input
  at 640×480, movement, F5/F9 across process restart and a separate fresh game
  reading preferences pass. Gameplay has **4096 green marker / 256 blue hero
  pixels** at this size.
- Relocated nested browser exports pass with both full and fonts-only v26 SDKs.
  Actual pointer drag, touchscreen tap, keyboard Home/End/steps, held key/toggle
  edges, DOM blur/focus capture cancellation, gameplay capture and actual F5/F9
  pass. Fresh startup uses saved preferences with no synthetic input events.
  Gameplay has **1024 green marker / 64 blue hero pixels**, no page errors.
  Source is hidden; source/Cargo/developer tools are absent from export PATH.

Existing browser menu/Gamepad-API/audio/preferences/quota/corrupt-save checks
also pass. Existing advanced_animation/contact_save_2d exports pass on both
targets (four cases), retaining bounds/fade/tree assertions. All 628 local Markdown
link targets exist; pinned mdBook 0.4.52 builds the documentation.

Replays are serial and isolated; builds finish before GUI tests. Normal editor
close/reopen is used, not serialization-only substitutes. The first browser
harness read snapshot widgets as a map; correcting it to the existing vector
schema resolved that harness error. A live editor probe exposed color drift on
painting; staging picker values until egui reports a user change fixes it and a
repeated-frame regression protects it. No old exhausted gate is retried here.

## Reproduce and receipts

```sh
cargo test --locked --workspace
just check
python3 -m unittest discover -s tests/native -p 'test_*.py'
python3 tests/native/ui_controls_smoke.py
python3 tests/native/ui_controls_export_smoke.py
node tests/web/ui_controls.cjs target/debug/web-runtime
WEB_CONTROLS_EVIDENCE=target/a09-controls-browser-no-physics node tests/web/ui_controls.cjs target/a09-controls-no-physics-runtime
```

Native tests need Xvfb/xdotool/ImageMagick and matching prepared tools; browser
checks need Playwright/Chromium. CI prepares its fonts-only SDK at
`target/web-no-physics-runtime`. CI runs the new replays and retains result,
snapshot, screenshot and failure/log artifacts. Local evidence is generated
under `target/a09-controls-{editor,native,browser,browser-no-physics}/`;
`target/a09-controls-*.log` records builds and suites. Generated binaries and
receipts stay out of Git.

## Scope

Linux Xvfb/software rendering and Chromium/SwiftShader establish this software
workflow. DOM focus events are not OS/hardware acceptance. Unit gamepad tokens
and existing browser Gamepad-API regression do not certify physical controllers.
Font shaping/RTL, localization/accessibility, remapping/multiple players/hot-plug,
other widget types and complete device/performance acceptance remain open. This
is a reusable settings foundation, not a completed reference RPG or A09 sign-off.
G2D still gates integrated 3D; prior A02–A08 and browser sprite-stress deferrals
remain unchanged.
