# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A03 validated archives and atlas
replay readiness, 2026-12-08, following edb3aaf (master merge of 963271f; identical
tree). User requested continuation under the larger-session policy. ADR-0134
records the connected archive reader/writer/player/export/replay batch. A03 and
broader release acceptance remain PARTIAL; G2D still gates integrated 3D.

## Done

- RV01 software contract implemented: one bounded V1/V2 index/metadata parser,
  normalized unique UTF-8 keys, checked disjoint ranges/table framing, pinned
  opened-file readers, changed-source refusal and mmap framing/address checks.
  Metadata 1 MiB/index 16 MiB/count 65,536/key 4096 bytes. Format/runtime stays v25.
- Fallible buffered extraction caps entries at 64 MiB; copy_entry_to streams
  without a payload/package ceiling. Current eager player's 256 MiB total payload
  budget is shared with native export; unsupported resources refuse publication
  and original output is preserved. Errors no longer silently drop packed assets.
- Packing preflights inputs/keys, rejects self-inclusion, streams to a unique
  sibling temp, detects observed source changes, flushes/syncs/validates and
  atomically publishes. Failures preserve old output/object and unrelated files;
  repacking retains existing private Unix permissions.
  Non-UTF-8 keys refuse lossy renaming. CLI repacking excludes its prior output;
  native verification compares bytes through a streaming sink.
- Native atlas replay reproduced the reported source-ID KeyError and renamed-source
  pixel timeout. Saved identity/bake and correct green sprite were present after
  failure; replay read persistence/scene frames too early. Added state/scene-ready
  waits without dropping thresholds/assertions. Third focused attempt passes
  Import/Rename/Build, source/identity/region preservation and exact restart.
- Updated archive guide/budgets/changelog/plan/progress. Existing dependencies,
  APIs and samples retained. Native tools rebuilt; browser SDK unchanged/matching
  v25 because browser exports serve loose resources and do not execute this reader.

## Executed validation

- 1,115 locked full-workspace Rust tests pass, including 16 new regressions:
  malformed/truncated/mutated V1/V2 framing and metadata, bad/duplicate keys and
  ranges, Unicode/empty round trips, mmap/changed sources, failure preservation,
  large streaming, real repeated CLI pack/verify and eager native resource refusal.
  Sparse 64 MiB+1 payload streams without buffered allocation; sparse 4 GiB+1
  payload indexes on 64-bit. This is a bounded corpus, not a full fuzz campaign.
- just check, 55 Python checks, native editor/CLI/player build and strict default/
  fonts-only WASM Clippy pass. All builds/checks finish before GUI batches. Native
  consumer budget refinement triggers an affected rebuild/test and native rerun.
- Atlas replay passes on attempt 3 (resolved, no blind retry). Exact saved
  renamed-atlas project exports native/browser with 1024 green pixels at 640x480.
  Eight other exports pass: platforms_2d, contact_save_2d, rotating_platforms_2d and
  advanced_animation on both targets. Ten unique exported cases pass; five native
  cases rerun after final code, existing bounds/fade/tree assertions retained.
- Logs target/a03-archive-*.log. Receipts/project/catalog/screenshots:
  a03-archive-atlas-repro/, a03-archive-atlas-{native,browser}/,
  a03-archive-exports/ (under target/). Contract ARCHIVES.md; evidence
  evidence/A03_ARCHIVE_BOUNDARIES.md. Final syntax/whitespace and all 604 local
  links pass; pinned mdBook 0.4.52 builds the docs. Receipts:
  target/a03-archive-validation.json and target/a03-archive-docs.log.

## Scope and current-source triage

- Mmaps require immutable files while alive; simultaneous external truncation,
  forged/restored timestamps, payload authentication, power-loss durability,
  Windows filesystem/hardware/performance acceptance and live streaming are not
  established. Native resident limits are technical contracts, not release-size
  goals. WebArchiveLoader HTTP support remains unimplemented.
- RV02/RV03: check-run annotations corroborated native atlas failure; actual local
  replay now passes with readiness fixes. Fresh hosted CI and the reported
  Skybridge animation-clip failure remain open. Prior direct log fetch HTTP403
  remains unavailable (one attempt); do not loop on it without changed access.
- Master advanced to edb3aaf; safely fast-forwarded identical source before commit.
  Current CI for that merge was in progress when inspected; do not claim hosted
  green from local tests or the historically accepted A01 baseline.

## Prior engine limitations retained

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

Start the connected A09 settings/input batch: saved Slider/Toggle values,
editor/data validation, pointer/keyboard focus, script/value events, input
capture/focus-loss and native/browser Save/reopen/export. Reuse current action/
glyph/preferences/UI foundations. Continue independent feasible Phase A work in
the same prompt when useful, without repeating completed RV01 or exhausted old
gates merely because A03 remains partial. Preserve saves/recovery/SDKs/caches and
all strict assertions; release/publication gates stay intact.
