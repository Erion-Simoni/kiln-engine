# A08 logical contact save continuity — 2026-12-08

Branch `fix/a01-ci-baseline`, following `49fedb0`, under ADR-0132. A08 remains
PARTIAL; broader course, general dynamic-pose and hardware gates remain open.

## Implemented

- Reproduced a duplicate trigger enter after loading a save made inside the
  overlap: script count **2**, expected **1**. Receipt:
  `target/a08-contact-repro.log`. The same regression passes with the fix.
- Current snapshots capture delivered logical collision pairs by stable source
  IDs. Fresh restore seeds only the physical bridge's logical overlap history;
  the next normal synchronization computes enters/exits. Staying inside does not
  repeat enter; moving away, changing masks or removing endpoints retains the
  pending exit. New contacts still enter normally. Ordinary solid contacts use
  the same logical history.
- Optional `collision_pairs` field; game-save version remains **1**. Legacy files
  without it deserialize empty and retain previous cold initialization behavior.
  Past callbacks cannot be inferred from geometry. Removed endpoints can remain
  as tombstone IDs so surviving listeners/root queries receive pending exits.
- Validate canonical distinct ascending IDs, strict pair order/uniqueness,
  **65,536 pairs**, **256 bytes per ID**, within the existing **8 MiB** document
  bound. Invalid history rejects before candidate source reads/construction.
  Capture copies at most one excess pair before refusing overflow. Nonempty
  history refuses restoration without physics. No solver handles/caches stored,
  additional tick/query pass, dependency, component or script API added.
- Saved `contact_save_2d` course has live actor/sensor/root-query proof, actual
  F5/F9 and Right departure. Catalog appends case **27**, preserving existing
  ordering/assertions. Portable example, guide and CI replays/artifacts added.
- Runtime contract **v25**. Matching native editor/player/CLI, default browser SDK
  and fonts-only fixture rebuilt. Prior v24 SDK preserved at
  `target/a08-prior-web-runtime-v24/`; matched fonts-only v25 fixture at
  `target/a08-contact-no-physics-runtime/`. Default raw WASM restored afterward.

## Executed validation

- **1,095 locked full-workspace Rust tests pass**, including **nine new** cases:
  seven focused contact tests and two saved-course tests. Inside/exit continuity,
  first-tick and legacy initialization, saved movement/removal tombstones,
  mask/re-entry, resting solids and corrupt metadata/source-read ordering covered.
  Course passes at **30/60/144 render Hz**, with exact callback/root-query counts
  across inside and outside saves. Separate no-physics unit test passes.
- `just check`, **55 Python checks**, strict default/fonts-only WASM Clippy,
  native/default/fonts-only builds pass. All builds finished before serial GUI
  replays. Logs: `target/a08-contact-{check,workspace,build,wasm-clippy,wasm-build,
  sdk,optout-clippy,optout-build,optout-sdk,wasm-restored,python}.log`.
- Real Editor replay passes: mask edits only its field, one Undo/exact Redo,
  exclusion survives restart and cannot pass the live overlap proof. Restoring
  mask 1 restores proof. Actual F5/F9 inside retains one enter/no exit; Right
  produces one exit; saving/loading outside replays neither event. Counts match
  both listeners and the root query. Root frames advance; authored poses/source
  bytes survive Stop/Save. Replay waits for the restored manifest to be persisted.
  Receipts/screenshots: `target/a08-contact-editor/`; log
  `target/a08-contact-native.log`.
- Chromium/SwiftShader runs a relocated nested-route export with authoring source
  unavailable. Actual F5/F9 inside and after departure retain exact listener/root
  counts and logical pair metadata. Real ArrowRight input exits once. Live pixel
  proof remains green and no page errors occur. Receipts/snapshots/screenshots:
  `target/a08-contact-browser-live/`; log `target/a08-contact-browser-live.log`.
- Prior v24 and matched physics-disabled v25 SDKs reject before output
  publication. Receipts: `target/a08-contact-rejections/run-*/results.json`.
- Previous rotating-platform editor replay passes with v25: angular authoring,
  exact history/restart, carry/jump and F5/F9 support continuation. Log:
  `target/a08-contact-rotating-regression.log`; receipts in
  `target/a08-angular-editor/`.
- Eight relocated native/browser exports pass: contact_save_2d,
  rotating_platforms_2d, swept_sensors_2d and advanced_animation. Contact proof
  bounds `[144,14,176,46]`, **950 green pixels**. Existing fade/tree mixed-texture
  assertions remain selected and pass. Logs:
  `target/a08-contact-{native,browser}-exports.log`; receipts/screenshots:
  `target/a08-contact-exports/`.
- Broad browser physics regression passes, including the matched minimal-runtime
  rejection branch, contact/filter/sensor/rays, tiles/kinematics/three joint types,
  checkpoint velocity/load/start-once, restored colliders and cross-scene cleanup/
  load. Receipt: `target/a08-contact-physics-browser/`; log:
  `target/a08-contact-browser-regression.log`.
- Final pre-commit `just check`, 55 Python tests, replay/packaging syntax, CI YAML
  and whitespace checks pass. All **546** local README/docs links resolve;
  receipt `target/a08-contact-doclinks.json`. Logs:
  `target/a08-contact-final-{check,python}.log`.

## Scope

Only delivered logical event history is restored. Rapier broad-phase/solver
handles and warm-start/contact caches are rebuilt. This does not guarantee exact
general dynamic poses, reconstruct missing history from old saves, complete the
broader obstacle course or establish physical-device/performance acceptance.
Previous A02/A03/A04 and sprite-stress deferrals remain unchanged. A09 is not
started; G2D still gates integrated 3D work.

See [contact guide](../CONTACT_SAVE_2D.md) and
[game-save contract](../GAME_SAVING_2D.md).
