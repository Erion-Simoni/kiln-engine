# A08 controller Inspector and starter — 2026-12-07

Branch `fix/a01-ci-baseline`, following `0fb3ec5`, under ADR-0128. This checkpoint
continues A08. Full milestone acceptance and older deferred gates remain open.

## Implemented

- Explicit numeric `__kiln_platformer=1` Script-property opt-in. Eleven labelled
  numeric fields plus a carrying checkbox use the existing saved property map.
  The runtime PlatformerConfig validator enforces bounds, integer one-way masks
  and exact numeric 0/1 carrying before authored component edits publish.
- Inspector drafts have Apply/Cancel and controller defaults. One Apply is one
  SetScript/history command. Defaults preserve custom properties and source paths;
  changing selection/project or entering Play discards a pending draft. Changes
  to its saved baseline replace stale drafts. Unmarked custom scripts keep their
  original editor and validation behavior.
- Create Platformer Controller attaches a complete, uniquely named source asset
  only to a Transform with a solid Kinematic collider and no current Script.
  The generated script wires all settings to platformer_move, with horizontal
  movement, Up/W or jump-action input and Down/S or drop-action input. Existing
  files/source are preserved. Undo detaches the component and retains the asset.
- Both saved platformer examples opt in. Custom demonstration mode properties
  remain visible; the jump example now explicitly reads its one-way/carry fields.
  New guide, native replay and CI artifact/export step document the workflow.
- Runtime/SDK contract remains **v21**. No dependency, component or save-format
  change. Native tools rebuilt; the matching browser SDK is reused.

## Executed validation

- **1,051 locked Rust workspace tests pass**, including five new authoring cases.
  Validation rejects missing/out-of-range/nonfinite settings, fractional masks,
  unsupported markers and nonboolean carrying. Invalid commands leave the scene
  and history unchanged. Apply/no-op/undo/redo, custom fields, source preservation,
  locked entities and exact disk reload are covered. Both saved examples validate.
- The generated source itself executes against real physics: saved run speed,
  upward passage, held-input landing on a one-way shelf and Down drop to a solid
  floor. Unique starter creation preserves earlier files. Body prerequisites reject
  sensors/dynamic bodies and missing Transforms.
- **55 Python checks**, `just check`, native editor/player/CLI builds, new replay
  syntax and CI YAML pass. Builds finished before serial GUI replays began.
- New real Editor replay passes on its first full run: pending Save isolation,
  Cancel, four-setting Apply in one Undo, exact Redo, defaults retaining custom
  mode/source, selection draft discard, actual Remove/Create controls, attachment
  undo retaining the source, tuning the new starter, Up jump-through and held
  landing, Down drop, exact Stop/Save/restart and unchanged existing source bytes.
  Evidence: `target/a08-controller-authoring/result.json`, `editor/*.png`,
  `reopened/*.png` and logs. The replay emits an export catalog for the actual
  editor-created project, rather than recreating that project in a test fixture.
- Existing platformer-jump and moving-platform Editor/input replays pass on their
  first runs with the newly opted-in samples.
- Six relocated native/browser exports pass: both saved examples and the exact
  project produced by the new real Editor replay. The latter is exported from its
  saved manifest/source, with no fixture replacement. All retain the automatic
  proof marker bounds `[144,14,176,46]` and 950 green pixels. These export checks
  prove loading/rendered automatic scenarios; the new starter's interactive input
  is exercised by the native Editor replay above.
  Logs: `target/a08-authoring-{native,browser}-exports.log`,
  `target/a08-authoring-created-{native,browser}.log`; receipts/screenshots:
  `target/a08-authoring-exports/`.
- Final pre-commit `just check` and whitespace check pass; all **490** local
  README/docs links resolve. Prior assertions and deferred gates are unchanged.

## Scope and remaining work

These checks cover the Linux Xvfb/software-graphics workflow. They do not close
complete obstacle-course/save-load/hardware/performance acceptance, angular
carrying or crushing/damage. Controller ownership still assumes stationary
ancestors and one movement owner. A08 remains PARTIAL; A09 is not started. G2D
still gates full 3D. Older A02/A03/A04 and browser sprite-stress deferrals retain
their assertions and bounded-attempt status.

Reproduce the new authoring/export workflow after building matching native tools:

```sh
python3 tests/native/platformer_authoring_smoke.py
python3 tests/exports/run_scenarios.py --backend native --catalog target/a08-controller-authoring/export-catalog.json
python3 tests/exports/run_scenarios.py --backend browser --catalog target/a08-controller-authoring/export-catalog.json
```
