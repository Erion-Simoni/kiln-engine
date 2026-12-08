# Saving while contacts are active

Use matching **v25** editor/player/CLI and physics-enabled browser SDK. Open
[`samples/contact_save_2d`](../samples/contact_save_2d/README.md). The orange body
enters a sensor and stops inside; the live marker turns green after one enter on
both bodies and in the root query. F5 saves, F9 loads and Right leaves the zone.

## Contact continuity

Current saves retain the physical bridge's delivered logical collision pairs as
sorted stable entity IDs. Loading while still inside a trigger does not emit
another enter. Leaving emits one exit. Saving after leaving retains that completed
state. Ordinary solid contacts use the same history; new contacts still enter.

This also handles completed callbacks that move or remove a body before the next
physics sync. The saved pair can refer to a removed entity, allowing the pending
exit to reach surviving listeners and the root query. No transient solver handle
is stored. Script source stops must finish or abandon their tick before saving,
as before. Completed [swept sensor crossings](SWEPT_SENSORS_2D.md) leave no active
pair and are not replayed.

## Compatibility and limits

Game-save version remains 1. The optional top-level `collision_pairs` field is an
array of two-string pairs. Each pair has distinct IDs in ascending order; the full
list is sorted and unique. At most **65,536** pairs and **256 bytes per ID** are
accepted, within the existing **8 MiB** JSON limit. Invalid history rejects before
candidate sources/world construction. Excess live history refuses a save instead
of dropping pairs. Physics-disabled restore refuses nonempty collision history.

Legacy files without the field deserialize empty. Their previously delivered
callbacks cannot be reconstructed from geometry, so they retain the old cold
contact initialization behavior. The new inside-trigger guarantee applies when
contact history was captured by current tools.

Only logical event continuity is restored. Rapier broad-phase, solver handles and
warm-start/contact caches are rebuilt. This does not guarantee bitwise general
dynamic pose continuation or close the earlier deferred physics-pose gate.

## Verification

```sh
cargo test --locked -p kiln-runtime --features physics --test contact_resume --test contact_save_course
python3 tests/native/contact_save_smoke.py
python3 tests/exports/run_scenarios.py --backend native --case contact_save_2d
python3 tests/exports/run_scenarios.py --backend browser --case contact_save_2d
node tests/web/contact_save.cjs target/debug/web-runtime
```

The [checkpoint evidence](evidence/A08_CONTACT_SAVE.md) records executed native/
browser save/load, callback/query counts, validation and remaining scope.
