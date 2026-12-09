# Validated packed archives

RV01/A03 hardens `.kar` loading and packing while retaining V1/V2 framing.
Guarantees apply to the build implementing ADR-0134; older v25 binaries do not
acquire them automatically. No project migration or gameplay/SDK contract change.

## Reader contract

Loading validates magic/reserved header, V2 JSON metadata, table/footer extent,
every key/range and nonempty payload overlap. Keys are case-sensitive UTF-8 with
forward slashes. Empty segments, traversal, absolute paths, backslashes, colons,
controls and duplicate keys are rejected. Empty entries may share offsets; gaps
are allowed. Metadata queries validate the full index; valid V1 returns None.

| Resource | Bound / behavior |
| --- | --- |
| Entry count | 65,536 |
| V2 JSON metadata | 1 MiB before allocation/parsing |
| Entry table | 16 MiB |
| Key | 4,096 UTF-8 bytes |
| `extract` | 64 MiB per entry, fallible allocation |
| `copy_entry_to` | Bounded streaming into a supplied writer; no payload-size ceiling |
| Current eager player's packed resources | 256 MiB total payload bytes and the per-entry bound |
| Whole-file mmap | Must fit address space and match validated framing |

There is **no archive/package-size ceiling**. Large valid files can be packed,
indexed and streamed. The current eager player explicitly refuses resources that
need streaming instead of silently starting with missing assets. Its bound is
resident payload bytes, not total process RAM. Live resource streaming remains
A10 work. Native export compares packed/source bytes through the streaming API
instead of two whole-file allocations. It checks the eager player's entry/total
budgets before publishing, preserving existing output on refusal. Generic `pack`
and streaming APIs remain available for larger valid archives.

`copy_entry_to(key, writer)` returns copied bytes. The caller owns output limits
and must discard partial output on error; a Vec writer still opts into allocating
the payload. Sink errors propagate.

Loaded archives retain the opened file. Atomic pathname replacement leaves an
existing reader on the previous snapshot; a new load sees the replacement.
Observed in-place length/mtime changes refuse reads. Mmap slicing checks the
source and framing digest. These checks are not payload authentication or file
locks. As required by memmap2, keep files immutable while mappings live: a
simultaneous external truncation cannot be prevented by a pre-read check.
Same-length mutations with forged/restored timestamps are not claimed detectable.

## Writer contract

Packing preflights regular files, keys/counts/metadata and self-inclusion before
touching the destination. Non-UTF-8 keys are refused instead of renamed lossily.
Sources stream through a uniquely created sibling temporary file; observed
growth/shrink/metadata changes abort. The writer flushes/syncs and validates the
completed archive before atomic rename. Failures preserve the previous destination
and Archive instance, clean only this invocation's temporary file and retain
unrelated temporary files. This is not multi-file isolation or a universal
power-loss durability guarantee.
Repacking also retains existing Unix permission bits, including private 0600
archives; replacement must not widen their access.

CLI directory packing excludes its existing output when repacking inside the
source directory. Explicit library self-inclusion still errors. Existing valid
V1/V2 archives remain readable; malformed inputs are rejected.

## Verification

```sh
cargo test --locked -p kiln-assets
cargo test --locked -p kiln-cli
cargo test --locked -p kiln-player sparse_packed_resources
```

See [checkpoint evidence](evidence/A03_ARCHIVE_BOUNDARIES.md). Browser exports
serve loose HTTP resources and do not exercise a browser `.kar` HTTP reader;
`WebArchiveLoader` remains unsupported.
