# A07 boundary events and saved clocks — 2026-11-30

Branch `fix/a01-ci-baseline`, after `2020eb7`; ADR-0122 records the behavior.
This is A07 defect repair. A07/G2D acceptance remains open.

## Behavior

Previously, an update ending exactly at a loop or Next-clip boundary displayed
frame zero but left its entry event until the next positive tick. Pausing or
saving immediately after that tick therefore observed callbacks behind the visible
pose. Boundary entry now queues those events immediately and sets the entry latch.
The following tick does not emit them again. An authored zero-speed destination
still waits silently until resumed. Seek, zero/invalid dt, stopped players and
crossfade source clocks retain their silence rules.

Restore now rejects elapsed time beyond the current clip, a looping clock at its
terminal duration, an unstarted clip with advanced time, and a stopped player with
elapsed time or a started latch. It still accepts paused playback, normal graph/
fade snapshots and completed one-shots holding their last frame. There are no new
snapshot fields, dependencies or format/ABI changes; runtime contract remains v17.

## Regression validation

Seven new Rust regressions cover exact loop and Next/self-Next boundaries,
zero-speed destination entry, destination-only crossfade events, tick partitioning
and ping-pong boundary behavior, corrupt clock refusal, valid paused/stopped/
terminal snapshots and real attached-script callbacks with logical save/resume.

Six failed before the fix: the attached script observed two events where its
visible rollover required three, and impossible clocks restored successfully.
The paused-entry compatibility test passed before and after the fix.

After the fix, the attached-script test receives three callbacks in the same
0.25-second tick, preserves that count through JSON save/restore and a quiet
0.0625-second update, then receives exactly one further callback at the next frame.

- Full locked Rust workspace: **976 tests pass**.
- Native Python discovery: **55 pass**.
- `just check`, including final pre-commit verification, and strict
  default/opt-out WASM Clippy pass.
- Native editor/CLI/player and matching browser SDK rebuilds pass.

Before-fix log: `target/a07-clock-before.log`. Targeted/full logs:
`target/a07-clock-{targeted,workspace,python,quality,wasm,wasm-optout,tools,
web-build,precommit}.log`.

## Fresh export results

All eight relocated replays pass: ping-pong, character states, advanced animation
and rigged cutscene, each native/browser. Ping-pong validates its five one-shot
frame events and speed checkpoint; character input covers run/idle/action/return.
Advanced animation observes timed-fade and tree intermediate texture mixes and
final mesh bounds; the browser rig sound starts exactly once.

## Export execution scope

Relocated native/browser replays use the shared catalog with `ping_pong`,
`character_states`, `advanced_animation` and `rigged_cutscene`. Generated receipts
are in `target/a07-clock-exports/`, with driver logs
`target/a07-clock-{native,browser}.log`.

The deterministic Rust session test establishes exact-boundary callback timing.
Export replays cover existing actual rendered playback/input/texture mixes and
once-only browser audio; they do not replace that fixed-clock test. Export scope
is Linux Xvfb/software graphics and Chromium/SwiftShader. No new OS authoring,
Windows/hardware/performance or external rig import acceptance is claimed.
Previously deferred A02/A03/A04 and browser stress screenshot checks were not retried.

All 424 local documentation links resolve; whitespace checks pass.
