# A08 translating supports and one-way character platforms — 2026-12-07

Branch `fix/a01-ci-baseline`, following `11ea08d`, under ADR-0127. PR #27 merged
the previous `413ad32` checkpoint; the branch fast-forwarded to its identical
source tree before this feature commit. This batch
continues A08; older deferred gates and complete milestone acceptance remain open.

## Implemented

- Record actual Kinematic translation around each physics step in transient
  storage. The platformer helper acquires initial support at its prior pose,
  collision-clips the support translation, then resolves input against the current
  snapshot. It stores stable support IDs rather than serialized solver handles.
- Wall-clipped horizontal carry retains usable ground. Vertical compression
  detaches and ignores that support until separation, preventing a rider from
  teleporting through a ceiling. Current-tick carry precedes a jump; subsequent
  ticks detach. Requested one-way drop-through detaches immediately.
- Strict `one_way_mask` integer bitset plus boolean `ignore_one_way` and
  `carry_platforms` config. One-way policy uses the upper world-bound plane and
  real cast geometry, intended for horizontal platforms. Jump up, land on top,
  hold drop until below; solid floors retain collision. Ordinary queries/events
  and dynamic-body contacts retain their existing geometric behavior.
- Version-2 controller dictionaries retain support and ignored-support IDs.
  Version 1 remains accepted without losing jump velocity/timers/input edges;
  support reacquires on its next Update. Publication stays callback-atomic and
  support removal, masks, sensors and ambiguous IDs are revalidated.
- Saved `platforms_2d` scene demonstrates carrying, a lift, jump-through, landing
  and drop, with an arrows/Space/Down character and authored Layer/Mask/Script
  properties. Shared catalog has **23 scenarios**, preserving prior order and
  assertions; portable packaging includes the example. Native input replay and
  CI evidence artifacts added; [guide](../MOVING_PLATFORMS_2D.md) documents scope.
- Runtime contract **v21** for the config/behavior change. Native tools and default
  browser SDK rebuilt. Prior v20 SDK at `target/a08-prior-web-runtime-v20/`; matched
  fonts-only v21 fixture at `target/a08-platforms-no-physics-runtime/`. Default
  WASM build restored afterward. No dependency or component/game-save format change.

## Executed validation

- **1,046 locked Rust workspace tests** pass, including **13 new** policy/scene
  cases. Separate physics-disabled refusal check passes. Cases cover first-tick
  horizontal/rising/descending acquisition, masks/sensors/removal, duplicate IDs,
  jump detachment/drop, actual upper/lower passability, default solid behavior,
  independent ray geometry, clipped walls, ceiling compression/separation,
  carry opt-out and callback failure without controller publication.
- New saved scene runs at **30/60/144 render Hz** with exactly equal final
  positions and all actual carrying/lift/landing/drop flags asserted. A translating
  support save resumes with exact future rider/platform poses and controller
  memory; an old version-1 dictionary migrates to the same continuation. Invalid
  support fields reject; existing jump and low-level geometry regressions pass.
- **55 Python checks**, `just check`, strict default/opt-out WASM Clippy and native/
  default/fonts-only browser runtime builds pass.
  Final pre-commit quality/whitespace, Python syntax and CI YAML pass; all 478
  local documentation links resolve.
- Real Editor replay passes first run: automatic proof, actual Space through the
  shelf, landing while Space stays held without retrigger, actual Down drop to the
  solid floor, exact Stop/Save/restart properties and unchanged script bytes.
  Prior jump-assistance editor input/held/rearm/save/restart replay also passes.
- Six relocated native/browser exports pass: platforms_2d, platformer_jumps and
  advanced_animation. New marker retains exact `[144,14,176,46]` bounds and actual
  intermediate fade/tree texture assertions remain unchanged.
- Broad browser physics/query/sensor/tile/joint/checkpoint/scene regression passes
  with v21. Optional minimal-SDK branch was not selected; separate CLI checks
  reject old v20 and matched v21 physics-disabled bundles before publishing output.

Generated evidence:

- `target/a08-platforms-{policy,regression,tests,optout-test,quality,workspace,
  python,wasm,wasm-optout,tools,web-build,web-prepare,default-restore}.log`.
- `target/a08-platforms-editor/{result.json,editor/,reopened/}` and editor driver log.
- `target/a08-platformer-editor/` and `target/a08-platforms-jump-regression.log`.
- `target/a08-platforms-exports/` and native/browser driver logs.
- `target/a08-platforms-physics-browser/result.json` and driver log.
- `target/a08-platforms-rejections.json` identifies exact SDK rejection receipts.

Linux Xvfb/software graphics and browser software rendering do not establish
other OS/hardware/performance acceptance. Angular carrying, crushing/damage,
dedicated controller widgets and complete obstacle-course/save-load acceptance
remain open. The scoped support-save continuation does not close older general
saved-physics divergence. No deferred gate, assertion or timeout was weakened.
