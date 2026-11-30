# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A07 boundary events/saved clocks,
2026-11-30, following 2020eb7. User asked to continue functional fixes.
A07 remains PARTIAL; A08 not started. Full 3D stays behind G2D. Maximum three
focused attempts per blocked check; existing deferred gates were not retried.

## Done

- Fixed exact loop and Next/self-Next boundary timing: a positive update now
  queues the visible new first frame's events in the same tick and latches entry.
  Next positive updates, pause/resume and completed-tick save/restore do not
  duplicate the event. Authored zero-speed destinations remain silent until resumed.
  Seek/stop/zero or invalid dt and crossfade source clocks remain silent.
- Animation restore rejects impossible clocks: overshooting a clip, looping at its
  terminal duration, advanced unstarted clips and active stopped-player clocks.
  Paused snapshots, graphs/fades and terminal one-shot holds retain their layout.
  No dependency, field, save format or ABI change; runtime contract remains v17.
- Seven new runtime regressions cover loop/Next/self-Next, paused destinations,
  crossfade destination ownership, tick partitioning/ping-pong, invalid clocks,
  valid pause/stop/terminal resume and real attached callbacks across JSON save/load.
  Before-fix gameplay callback count was two instead of three in the boundary tick.
- ADR-0122, advanced guide/completion plan and checkpoint evidence updated:
  evidence/A07_BOUNDARY_EVENTS_AND_CLOCKS.md.
- Previous dependency/copy cleanup remains intact: protected clip references and
  history, staged prefab skin validation, independent copied rig IDs, self-bound
  document copies/prefabs, finite extreme blends and focused editor/CI modules.

## Executed validation

- Full locked Rust workspace: 976 pass. Native Python discovery: 55 pass.
  just check and strict default/opt-out WASM Clippy pass. Native editor/CLI/player
  and matching browser SDK builds pass. Final pre-commit just check also passes.
- Targeted runtime boundary/graph/IK suites pass. Attached callbacks fire on the
  correct fixed tick, preserve the count through save/resume and do not repeat.
- All eight native/browser replays pass: ping-pong events/speed, character input,
  intermediate fade/tree mixes, final mesh bounds and once-only browser rig audio.
- All 424 local documentation links resolve; whitespace checks pass.
- Fresh export results are recorded in checkpoint evidence.
  Logs/receipts live under target/a07-clock-*. Assertions/timeouts/gates unchanged.

## Open / deferred

- A07 features include soft skins, two-texture fades, 1D trees, property timelines,
  cues, Scene View preview and FK/IK. Full OS authoring/reimport, external rig import
  and physical hardware/performance acceptance remain open. A05/A06 acceptance
  gaps remain; full 3D requires G2D acceptance.
- A04 source widget gate exhausted three attempts; saved-physics pose divergence
  remains. A03 identity/override/crash-transaction and A02 combined inspector gates
  stay deferred. This checkpoint does not close broader prefab/asset acceptance.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed; their assertions and strict first-failure CI behavior are unchanged.
- Preserve compatibility APIs, regression samples, historical evidence, current/
  prior SDKs, build/tool caches, recovery sidecars and user saves.

## Next

Continue user-directed fixes in the current scope. Do not start A08 or retry
bounded-attempt deferred gates without direction. Keep current acceptance status
explicit; this is playback reliability rather than a new milestone or 3D release.
