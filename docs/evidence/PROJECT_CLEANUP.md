# Project cleanup checkpoint — 2026-11-28

Maintenance on `fix/a01-ci-baseline`, following `4295412`. This checkpoint does
not accept a new milestone or close G2D. Runtime compatibility remains v17.

## Changes

- Editor `app.rs`: 7555 → 995 lines, with private document, play, interaction,
  rendering, panel and test modules. Existing state ownership and public API remain.
- CI workflow: 789 → 556 lines. Two serial runner steps replace 30 repeated
  steps; a shared 19-case catalog supplies native/browser assertions and setup.
  All 38 configurations, evidence paths and ordering match the expanded workflow;
  unrelated jobs, settings and widget checks are unchanged.
- Legacy animation helper types live in a compatibility module with original
  public paths and layouts. No new dependency or runtime/save format change.
- Current guides explain module boundaries, catalog maintenance and output
  retention. Both cleanup batches removed 14 recognized obsolete browser SDK
  copies (687.7 MiB); manifests archived, live SDK/caches/evidence/user state kept.

## Validation

- Final pre-commit `just check` and whitespace checks pass. Local documentation
  audit: 418 paths checked, none missing.
- `just check`, full locked Rust workspace (953 tests), native Python discovery
  (55 tests), strict default/opt-out WASM Clippy and native tool builds pass.
- Editor startup/floating Source reopen passes. Overlapping foreground Animation
  widgets create and save a clip without editing source files. The replay's first
  attempt used coordinates predating the rig shortcut; corrected coordinates pass
  on the second attempt. Engine widget behavior was not changed for the replay.
- All 19 relocated native and 17 of 19 browser catalog exports pass, including
  intermediate fades/trees, once-only rig audio, keyboard/pointer and camera cases.
  Browser stress cases
  `sprite_offscreen` and `sprite_overflow` time out waiting for a stable canvas
  screenshot in SwiftShader. Each was attempted once; neither is marked passed
  and assertions/timeouts were not weakened. Remaining browser cases ran serially
  through explicit case selection after the strict runner stopped at first failure.
- CI parity audit confirms 38 identical environments/evidence paths/order and all
  unrelated job settings. Panel extraction audit covers 27 widget bodies; differences
  are formatting, optional commas and rustfmt match-arm brace simplifications.

Generated local receipts: `target/cleanup2-{quality,workspace,python,wasm,
wasm-optout,tools,editor-startup,panel-origin-replay,native,browser,precommit}.log`,
`target/cleanup2-exports/`, `target/cleanup2-browser-remaining.log`,
`target/cleanup2-export-summary.json`, `target/cleanup2-ci-parity.log`,
`target/cleanup2-panel-parity.json` and `target/cleanup2-doc-audit.json`.
These are local generated evidence, not committed binaries or screenshots.

## Limits

GUI/export execution uses Linux Xvfb/software graphics and Chromium/SwiftShader.
It does not establish Windows, physical hardware, performance or production
acceptance. A02 combined inspector and A03/A04 deferred gates were not retried.
External rig import, OS authoring/reimport and other existing acceptance gaps
remain tracked in the completion plan and session handoff.
