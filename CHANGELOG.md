# Changelog

All entries below are **unreleased**. Workspace version `0.1.0` does not establish
a published application release. Historical implementation records are in
[PLAN_PROGRESS.md](docs/PLAN_PROGRESS.md) and Git history; release support and
remaining gates are in the [completion plan](docs/ENGINE_COMPLETION_PLAN.md).

## Unreleased

### Added

- Combined platform example covering stairs/slopes, one-way/moving supports,
  trigger removal, queries and a limited motorized joint. Includes actual joint
  draft/history/restart and native/browser save/load/export checks.
- Contribution guide and structured bug/feature reports.

### Fixed

- V1/V2 archive framing, metadata, paths and ranges validate before allocation.
  Atomic packing preserves existing archives on failure; repeated CLI packing
  excludes its previous output. Streaming handles large valid payloads. Native
  player/export enforces 64 MiB per buffered entry/256 MiB resident payload and
  refuses unsupported resources before publishing a game.
- Atlas replay waits for persisted identities/bake state and the prior scene
  frame before pixel comparisons, retaining rename/rebuild/restart assertions.
- Current gameplay saves retain delivered logical collision pairs, preventing
  duplicate trigger enters after loading inside an overlap and retaining pending
  exits. Legacy saves without history keep their previous cold initialization.

### Development workflow

- Review-driven archive/CI/reliability tasks have explicit milestone ownership.
  Sessions target larger connected batches, reuse unaffected validation and move
  past documented blockers while preserving acceptance requirements.

### Compatibility and limitations

- The current checked feature checkpoint uses runtime contract **v25**; use
  matching editor/exporter/player/browser tools. The documentation/workflow update
  does not change that contract or introduce a migration.
- G2D remains open. General exact dynamic-physics restoration, physical reference
  hardware and independent developer acceptance remain incomplete. Existing 3D
  types/preview are scaffolding; they are not an integrated 3D game runtime.
