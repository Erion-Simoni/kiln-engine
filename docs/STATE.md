# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 logical contact save
continuity, 2026-12-08, following 49fedb0. User requested continuation. ADR-0132
records this batch. A08 remains PARTIAL; earlier gates remain partial/deferred.
G2D still gates full 3D. Maximum three focused attempts per blocker.

## Done

- Reproduced duplicate trigger enter after saving/loading inside an overlap
  (count 2 instead of 1). Current GameSave captures delivered logical collision
  pairs by stable source IDs; fresh restore seeds the physical bridge's existing
  active-pair set. Staying inside keeps one enter; moving away/mask changes or
  removed endpoints retain one pending exit. New contacts still enter. Solids
  share this history; swept crossings completed in one tick leave no active pair.
- Optional collision_pairs field, save version remains 1. Legacy files without
  history default empty and retain previous cold initialization; no reconstruction
  of past callbacks. Removed endpoints remain valid tombstone IDs for future exits.
  Strict canonical/unique/sorted pairs, at most 65,536 pairs/256 bytes per ID,
  existing 8 MiB JSON bound. Corrupt metadata rejects before source reads; capture
  refuses overflow. Nonempty history refuses no-physics restoration.
- No solver handles/warm-start/contact caches serialized, extra physics tick/query
  pass, dependency, component or script API. Saved contact_save_2d demonstrates
  live listener/query proof, actual F5/F9 and Right departure. Shared catalog adds
  case 27, portable example, guide and CI native/browser replays/artifacts.
- Runtime contract v25. Matching native tools/default SDK and fonts-only fixture
  rebuilt. Prior v24 preserved: target/a08-prior-web-runtime-v24/. Matched fonts-only
  v25: target/a08-contact-no-physics-runtime/. Default raw WASM restored afterward.
  Previous bounded rotating/translation carry, CCD and sensor features retained.

## Executed validation

- 1,095 locked full-workspace Rust tests pass, including nine new tests (seven
  contact regressions/two saved-course cases). Covers inside/exit, first-tick and
  legacy initialization, saved movement/removal tombstones, mask/re-entry, resting
  solids, malformed history and rejection before source reads. Saved course at
  30/60/144 Hz and inside/outside saves retains exact listener/query counts.
  Separate no-physics restore-refusal unit passes.
- 55 Python checks, just check, strict default/fonts-only WASM Clippy, native and
  default/fonts-only SDK builds pass. Builds finished before serial GUI replays.
- Actual Editor replay passes mask edit/one Undo/exact Redo, exclusion persistence
  through restart and refusal of live proof while excluded. Mask restoration waits
  for the persisted manifest; F5/F9 inside keeps one enter/no exit; Right exits
  once; outside save/load replays neither event. Listener/root counts exact,
  root frames advance, authored poses/source bytes unchanged after Stop/Save.
- Live Chromium/SwiftShader test passes actual F5/F9 inside/outside, ArrowRight
  departure and exact listener/root counts in a relocated nested-route export
  with source unavailable. Pair metadata and live green proof remain correct;
  no page errors. Prior v24/matched no-physics v25 SDKs reject before publication.
- Previous rotating-platform editor replay passes angular authoring/history/
  restart, carry/jump and F5/F9 support continuation with v25. Eight relocated
  native/browser exports pass: contact_save_2d, rotating_platforms_2d,
  swept_sensors_2d and advanced_animation. Contact bounds [144,14,176,46], 950 green
  pixels. Existing fade/tree mixed-texture assertions retained and passing.
- Broad browser physics regression passes, including matched minimal-runtime
  rejection, contacts/masks/sensors/rays, tiles/kinematics/three joints, checkpoint
  velocity/load/start-once, restored colliders and cross-scene cleanup/load.
- Final pre-commit just check, 55 Python tests, replay/packaging syntax, CI YAML
  and whitespace checks pass. All 546 local README/docs links resolve;
  receipt target/a08-contact-doclinks.json.
- Logs: target/a08-contact-*.log. Native receipts: a08-contact-editor/; live browser:
  a08-contact-browser-live/; exports: a08-contact-exports/; broad browser:
  a08-contact-physics-browser/; SDK boundary receipts: a08-contact-rejections/run-*/
  (all under target/). Guide CONTACT_SAVE_2D.md; evidence evidence/A08_CONTACT_SAVE.md.

## Open / deferred

- A08: complete authored obstacle-course/general dynamic save-load/hardware/
  performance acceptance. Logical contact history does not serialize Rapier
  warm-start/contact caches or prove exact general dynamic continuation. Legacy
  saves without history retain previous cold contact initialization.
- Arbitrary spinning motion, rotating one-way carrying and crushing/damage remain
  open. Character carry queries the completed snapshot, not continuous multi-body
  geometry. One-way planes target horizontal character surfaces. Swept sensor
  paths follow dynamic CCD tiers, not teleports/character position commits.
- A07 full OS authoring/reimport, external rig import and hardware/performance
  acceptance remain open. A05/A06 gaps remain.
- A04 source widget gate exhausted three attempts; older general saved-physics
  divergence remains. A03 identity/override/crash-transaction and A02 combined
  Inspector gates remain deferred; do not retry in the next feature batch.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed; assertions and strict first-failure CI behavior are unchanged.
- Preserve APIs, samples/history, SDKs, caches, recovery and saves. Use matching v25
  tools/SDK. Older SDKs and opt-out fixtures remain in target/. Controllers assume
  stationary ancestors and one movement owner per body.

## Next

Continue independent A08 course/acceptance work, finishing feasible features/checks
and skipping documented blockers after bounded attempts. Do not start A09 unasked;
G2D still gates integrated 3D work. Branch was 0 behind/5 ahead of master before
this batch (six ahead including this checkpoint); fetched origin/master is 11ea08d.
