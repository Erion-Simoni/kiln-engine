# A03 validated archives and atlas replay readiness — 2026-12-08

Branch `fix/a01-ci-baseline`, following `edb3aaf` (merge of `963271f` with identical
tree), under ADR-0134. Implements RV01's software contract and addresses the local
atlas portion of RV03. A03 and broader current-source delivery remain PARTIAL.

## Implemented

- One bounded V1/V2 index parser validates magic/reserved header, metadata JSON,
  exact table/footer extent, normalized unique UTF-8 keys and checked disjoint
  nonempty payload ranges. Empty entries can coincide; gaps are allowed. Metadata
  queries use the same complete parser. Limits: metadata 1 MiB, table 16 MiB,
  count 65,536, keys 4,096 bytes. No dependency or on-disk format change.
- Loaded objects pin the opened file under a mutex; atomic pathname replacement
  retains old reader snapshots. Observed length/mtime changes refuse reads before/
  after extraction. Mmap checks address-space conversions and framing digest,
  including an observed truncation before slicing. Payload authentication and
  protection from simultaneous external mmap truncation are not claimed.
- Buffered extraction is fallible/capped at 64 MiB; streaming copy uses bounded
  buffers and no payload/package ceiling. Packing preflights keys/files/limits,
  streams into uniquely created sibling temporary files, detects observed source
  changes, flushes/syncs/validates and atomically renames. Failures retain the old
  file/object and unrelated temporary files. Non-UTF-8 keys fail without lossy
  renaming. Repeated CLI packing excludes its previous output inside the source.
- Current eager native player preflights per-entry/256 MiB resident payload
  budgets and propagates extraction errors instead of skipping assets. Native
  export uses the same budget contract and refuses unsupported resources before
  publication, preserving existing output. Streaming byte comparison replaces
  two whole-file verification allocations. Generic packing/streaming can handle
  larger valid archives; live resource streaming remains separate A10 work.
- Runtime/gameplay contract remains v25. Native editor/CLI/player rebuilt; strict
  default/fonts-only WASM checks pass. Existing matching browser SDK reused:
  browser exports serve loose HTTP resources and do not execute this `.kar`
  reader. Unsupported WebArchiveLoader HTTP methods remain unsupported.

## Executed validation

- **1,115 locked full-workspace Rust tests pass**, including **16 new** cases:
  12 asset cases (ten integration tests and two writer units), three CLI cases
  and one player case. Logs: `target/a03-archive-final-workspace.log`.
- Covers every truncated prefix of representative V1/V2 archives, malformed
  magic/reserved fields/footer/count/metadata/path/range/overlap, duplicate and
  invalid UTF-8 keys, exact table extent and a deterministic bounded byte-mutation
  corpus without panics. Ordinary V1/V2 nested/Unicode/empty round trips, sorted
  keys, metadata and mmap behavior remain supported. This is not a sustained
  fuzzing or hostile-filesystem campaign.
- Sparse **64 MiB + 1 byte** payload refuses buffered allocation and streams to a
  sink completely; a sparse **4 GiB + 1 byte** payload indexes successfully on
  64-bit. Huge payload allocation is never attempted. Separate eager-player
  fixtures refuse per-entry and aggregate budgets before loading payloads.
- Missing/duplicate/self/nonregular/oversized-metadata inputs and blocked rename
  preserve old output/object, private Unix permission bits and unrelated files. Source growth/shrink after
  preflight refuses copy. Atomic replacement retains an existing opened snapshot.
  Streaming export comparison catches content, short and trailing-byte mismatch;
  actual repeated CLI pack/verify checks both formats and excludes the old output.
  Native export's resource-limit fixture refuses publication and preserves old
  output. Logs: `target/a03-archive-{assets,boundaries,cli-all,player}.log`.
- `just check`, **55 Python checks**, native builds and strict default/fonts-only
  WASM Clippy pass. Logs: `target/a03-archive-{final-check,build,python,wasm-clippy,
  optout-clippy}.log`. New code checks/builds complete before serial GUI runs;
  native exports are rerun after the final consumer-budget change.

## Executed exported games

Ten relocated native/browser exports pass: the exact editor-generated renamed
atlas project, plus platforms_2d, contact_save_2d, rotating_platforms_2d and
advanced_animation. The atlas project retains its saved source/recipe and renders
**1,024 green pixels** at 640x480 on both backends. Other proof bounds/pixels and
fade/tree mixed-texture assertions remain selected. All five native exports are
rerun successfully after the final shared player/export budget check; unaffected
browser-path results are retained. The browser SDK remains matching v25.

Catalog/project: `target/a03-archive-atlas-repro/export-catalog.json`; receipts:
`target/a03-archive-atlas-{native,browser}/`, `target/a03-archive-exports/`; logs:
`target/a03-archive-atlas-{native,browser}.log`,
`target/a03-archive-{native,browser}-exports.log`.

## Atlas failure reproduction and repair

The first focused local run reproduced `KeyError: 'art/hero.png'`. After failure,
the saved file already contained that identity: the replay read before persisted
Import/Save readiness. A second run reached the reported renamed-source pixel
timeout, but its failure screenshot already showed the correct green sprite and
the manifest had the new bake hash. The baseline was taken before the source
browser's previous frame had cleared.

The replay now waits for persisted source identity, the prior blue scene after
closing the source browser, and the saved new bake hash before comparing pixels.
The **third focused run passes**, including actual Import/Move/Rename/Build,
identity/region/source preservation and exact restart/rebuild. Original pixel,
rename and persistence assertions remain; no longer sleeps or synthetic state
replace the checks. Receipts/screenshots/project:
`target/a03-archive-atlas-repro/`; log `target/a03-archive-atlas-repro.log`.
The broader Skybridge clip failure and fresh hosted CI remain open.

## Scope and next work

Final syntax/whitespace checks and all **604** local README/agent/contribution/
changelog/docs links pass. The docs build with pinned mdBook 0.4.52. Receipts:
`target/a03-archive-validation.json`, `target/a03-archive-docs.log`.

These are Linux functional/software checks. External mapped-file mutation,
power-loss durability, Windows filesystem behavior, physical-device performance,
broader A03 identity/override/crash transactions and fresh hosted gates remain
separate. The older A02/A04/A08 and browser sprite-stress deferrals are unchanged.
Continue the connected A09 settings/input batch without repeating unavailable
gates. G2D still gates integrated 3D; no release is published.

See [archive contract](../ARCHIVES.md) for API/resource boundaries.
