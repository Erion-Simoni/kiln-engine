# A08 saved platformer jump assistance — 2026-12-03

Branch `fix/a01-ci-baseline`, following `324e6c2`, under ADR-0126. This batch
continues A08; no earlier deferred gate or complete milestone acceptance is claimed.

## Implemented

- `platformer_move` (host ID 144): fixed-tick gravity, terminal fall speed, coyote
  time, buffered presses, one jump per held edge and variable height through a
  release speed cut. The helper reuses real character geometry/masks/slopes/stairs/
  snap/wall/ceiling queries. A ceiling stops ascent; landing clears downward speed.
  Zero grace windows retain immediate grounded jumps and discard existing grace.
- Strict numeric configuration dictionary, named result dictionary and reusable
  settings helper reading saved Script properties. `platformer_reset` (ID 145)
  queues a caller-owned reset after teleport/ownership changes. Scene-root and
  attachment Update callbacks work; Start/events/zero-delta callbacks cannot advance.
- Versioned private controller dictionary persists through existing script-state
  game saves: vertical speed, ground, held input edge and coyote/buffer timers.
  Pose/state publish together after callback success and an unchanged start pose.
  Reset is queued too. Duplicate requests share the lower-level mover's guard.
  Typed controller-state validation supplements generic save capture/candidate
  restore so malformed reserved dictionaries cannot replace live state.
- Saved `platformer_jumps` example has four automatic proof actors plus a manual
  arrows/Space character, authored Script properties and shared imported settings.
  Added to the shared catalog (22 cases, existing order/assertions retained),
  portable examples and actual Editor input/save/restart CI with artifacts.
- Runtime/host contract **v20**; matching native tools/default browser SDK rebuilt.
  Prior v19 SDK preserved at `target/a08-prior-web-runtime-v19/`; fonts-only v20
  SDK at `target/a08-platformer-no-physics-runtime/`. Default WASM build restored
  after that fixture. No new dependency or component/project/game-save format.

## Executed validation

- **1,033 locked workspace Rust tests** pass: **18 new** policy/integration cases,
  plus a separate physics-disabled refusal unit. Coverage includes strict config,
  zero/expired/consumed windows, released buffered taps, held rearming, jump cut,
  real ceiling stopping, terminal fall speed, invalid/unsupported bodies, mixed
  movement duplicates, failed/stale callbacks, queued reset, Start refusal and
  corrupted state capture/candidate restore.
- Automatic coyote/buffer/held/cut scene runs at **30/60/144 render Hz** through
  the fixed clock with exactly equal end positions. Disabling each grace feature
  prevents its corresponding positive probe. Held actors each jump exactly once.
- Actual tagged JSON mid-jump save restores controller edge/timer state exactly;
  another 90 fixed ticks match both controller dictionaries and all five actor
  positions exactly. This test is scoped to the saved kinematic example.
- **55 Python checks**, `just check`, strict default/opt-out WASM Clippy and native/
  default/fonts-only browser runtime builds pass.
  Final pre-commit quality/whitespace, Python syntax and CI YAML checks pass;
  all 463 local documentation links resolve.
- Real Editor input replay passes first run: automatic proof goes green, physical
  Space press moves the manual character, holding through landing never repeats,
  release/repress rearms, and Stop/Save/reopen preserve exact authored geometry,
  Script properties and script bytes. Prior character-course Editor Play replay passes.
- Six relocated native/browser exports pass for platformer_jumps, character_course and
  advanced_animation. New marker retains exact `[144,14,176,46]` bounds; intermediate
  fade/tree texture mixing remains asserted.
- Old v19 SDK and matched v20 physics-disabled SDK reject the new example before
  publishing output, with verified incompatibility/capability reasons.
- The broad browser physics/query/sensor/tile/joint/checkpoint/scene regression
  passes with v20. Its optional minimal-SDK branch was not selected; the separate
  matching-v20 CLI capability check above verifies rejection before publication.

Initial integration checks found that scene-root callbacks expose Update while
holding an empty internal phase; the adapter now accepts that existing convention.
The minimal test fixture was corrected to use the solver gap based on the capsule's
full height. No assertion, timeout or deferred acceptance gate was weakened.

Local generated evidence:

- `target/a08-platformer-{policy,integration,optout-test,quality,workspace,python,
  wasm,wasm-optout,tools,web-build,web-prepare,no-physics-build,default-restore}.log`.
- `target/a08-platformer-editor/{result.json,editor/,reopened/}` and driver log.
- `target/a08-character-editor/` and `target/a08-platformer-course-regression.log`.
- `target/a08-platformer-exports/` and native/browser scenario logs.
- `target/a08-platformer-rejections.json` identifies exact rejection logs/receipts.
- `target/a08-platformer-physics-browser/result.json` and driver log.

Linux Xvfb/software graphics and browser software rendering do not establish
physical-device/performance acceptance. Platform carrying/one-way collision,
dedicated controller widgets and full obstacle-course/save-load acceptance remain
open. Older saved-physics divergence and earlier deferred gates remain explicit;
the new kinematic save test does not claim general future Rapier determinism.
