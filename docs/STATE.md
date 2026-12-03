# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 saved platformer jump assistance,
2026-12-03, following 324e6c2. User requested continued project work. ADR-0126 records
this batch. A08 remains PARTIAL; earlier gates remain partial/deferred. Full 3D
remains behind G2D. Maximum three focused attempts per blocker.

## Done

- Added platformer_move (host ID 144): fixed-tick gravity/fall limit, coyote time,
  buffered presses, held-input edge handling and release-cut variable jump height.
  Reuses the existing actual character geometry/masks/slopes/stairs/snap/wall/
  ceiling solver. Ceiling cancels ascent; landing clears downward speed. Zero
  windows retain immediate grounded presses and discard existing grace.
- Strict numeric config dictionary and named motion results. Saved Script properties
  author all ten settings; the example imports a reusable settings helper.
  platformer_reset (ID 145) queues explicit reset after teleport/owner changes.
- Versioned private controller dictionary persists through existing logical saves:
  velocity, ground, held edge and coyote/buffer timers. Pose/state publish together
  only after callback success and non-stale geometry. Reset is queued too; mixed
  movement calls share the duplicate guard. Typed reserved-state validation rejects
  malformed saves/candidate restores before replacing live state. Update-only;
  scene-root callbacks honor their existing empty-internal-phase convention.
- Saved platformer_jumps has four automatic probes plus an arrows/Space character.
  Shared catalog now has 22 scenarios in preserved order. Portable packaging adds
  examples/platformer_jumps. Native input/held/rearm/save/restart replay added to CI
  with evidence artifacts. New PLATFORMER_JUMPS_2D.md and evidence updated with plan,
  progress, navigation and active compatibility guides.
- Runtime contract is now v20 for the host calls. Native tools/default web SDK
  rebuilt. Prior v19 SDK archived at target/a08-prior-web-runtime-v19/. Matched
  fonts-only v20 SDK at target/a08-platformer-no-physics-runtime/. Default WASM
  build restored after that fixture. No new dependency or component/save format.

## Executed validation

- 1,033 full locked Rust workspace tests pass, including 18 new policy/integration
  cases. Separate physics-disabled refusal unit passes. 55 Python tests, just check,
  strict default/opt-out WASM Clippy and native/default/opt-out SDK builds pass.
- Automatic positive/disabled-window, held/cut and coyote/buffer probes run through
  the fixed clock at 30/60/144 render Hz with exactly identical final positions.
  Tests also cover real ceiling/fall cap, unsupported/invalid bodies, duplicate,
  failed/stale callbacks, queued reset, Start refusal and corrupt state boundaries.
- Tagged JSON mid-jump save restores edges/timers exactly; 90 further fixed ticks
  match both controller dictionaries and all five kinematic positions exactly.
  This is a scoped kinematic example, not general future Rapier determinism.
- Real Editor replay passes first run: auto proof, actual Space launch, no held
  bunny-hopping after landing, release/repress rearm, Stop/Save/reopen exact authored
  geometry/properties and script bytes. Previous character-course editor replay passes.
- Six relocated native/browser exports pass: platformer_jumps, character_course,
  advanced_animation. New marker bounds are [144,14,176,46]; fade/tree mixes retained.
  Broad browser physics/query/sensor/tile/joint/checkpoint/scene regression passes.
- Old v19 SDK and matched v20 physics-disabled SDK reject before publishing output.
  Optional minimal branch in broad physics replay unselected; separate matching SDK
  rejection covers the CLI boundary. CI YAML, Python syntax and whitespace pass.
  Final pre-commit just check passes; all 463 local documentation links resolve.
- Evidence under target/a08-platformer-*.log, target/a08-platformer-editor/,
  target/a08-platformer-exports/, target/a08-platformer-physics-browser/ and
  target/a08-platformer-rejections.json. Prior course receipts remain available.
- Initial root-phase adapter and full-height solver-gap fixture corrections are
  recorded. No assertion, timeout or deferred gate weakened.

## Open / deferred

- A08 next: platform carrying/one-way collision, dedicated controller Inspector
  widgets and full authored obstacle-course/save-load/hardware acceptance.
  Controllers assume stationary ancestors and one movement owner per body.
- A07 full OS authoring/reimport, external rig import and hardware/performance
  acceptance remain open. A05/A06 gaps remain.
- A04 source widget gate exhausted three attempts; older general saved-physics pose
  divergence remains. A03 identity/override/crash-transaction and A02 combined
  Inspector gates remain deferred; do not retry them in the next feature batch.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed. Their assertions and strict first-failure CI behavior are unchanged.
- Preserve APIs, samples/history, SDKs, caches, recovery and saves. Use matching v20
  tools/SDK; prior SDK and physics-disabled fixtures remain for compatibility checks.

## Next

Continue A08 platform carrying/one-way tools and complete course/save-load acceptance.
Finish independent work/checks and skip documented blockers after bounded attempts.
Do not start A09 unasked. G2D still gates integrated 3D work.
