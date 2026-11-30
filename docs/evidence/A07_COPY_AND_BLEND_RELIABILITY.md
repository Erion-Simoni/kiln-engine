# A07 rig copy and blend reliability — 2026-11-30

Branch `fix/a01-ci-baseline`, following `5f430f8`. ADR-0120 records the scope.
These fix existing A07 workflows; G2D and full A07 acceptance remain open.

## Defects and resulting behavior

- Clipboard paste previously retained original bone IDs. A pasted mesh followed
  the source rig; pasting the complete rig into another scene failed because the
  original bones were absent. Selected bones now receive the clipboard identity
  mapping. Captured world binds, mesh vertices, weights and triangles stay intact;
  the copied bones' normal 16-pixel paste offset moves the mesh once.
- Duplicated self-bound skins and document prefab instantiate/apply/propagate/revert
  paths retained the previous owner's bone ID. The existing owner-reference helper
  now remaps skin self-bindings as well as joints, preserving external bone IDs.
- Finite tree thresholds could overflow their difference, losing the texture mix
  or producing a NaN weight. Overflowing intervals use half-scaled arithmetic.
  Ordinary ratios and endpoint selection retain their behavior. Formats and the
  v17 runtime contract are unchanged; matching rebuilt tools/SDK used below.

A mesh copied without its bones intentionally keeps those external dependencies.
They must exist in the destination. Missing bones reject the staged command
without publishing any partial entities or history entries. Skin motion still
comes from bones rather than changes to the skin owner's transform alone.

## Regression and static validation

Before the fix, tests reproduced old bone references, cross-scene missing-bone
rejection, duplicate self-binding and lost extreme-range blending. Six new Rust
regressions cover independent deformation, pose/offset preservation, full-rig
cross-scene paste, mesh-only dependencies/atomic failure, undo/redo and TOML reopen,
self-bound duplicate/prefab lifecycle, and extreme weights with logical resume.

- Full locked Rust workspace: **959 passed**.
- Native Python discovery: **55 passed**.
- `just check` passes, including final pre-commit validation. All 420 local
  documentation links resolve and whitespace checks pass.
- Strict WASM Clippy with default features and `--no-default-features` passes.
- Native editor/CLI/player builds and `just web-runtime` pass.

## Actual editor and export execution

`python3 tests/native/skin_clipboard_smoke.py` passed on its first run:
select the root through Hierarchy, copy/paste a soft rig, save, verify all copied
bone IDs, undo/redo the whole operation, create an empty second scene, paste the
complete rig there, save, restart and verify unchanged project properties.
Original entities, binds, weights and triangles remain unchanged. Added the replay
and its result/failure/screenshots/log artifact paths to native CI.

| Exported project | Native | Browser | Observations |
| --- | --- | --- | --- |
| `samples/advanced_animation` | PASS | PASS | Both timed fade and automatic-tree intermediate mixes; exact final bounds `[80,104,272,136]` |
| `samples/rigged_cutscene` | PASS | PASS | Rig final bounds `[224,104,256,136]`; browser sound starts exactly once |
| Generated extreme-range animation | PASS | PASS | Both intermediate mixes and exact final mesh bounds despite overflowing threshold interval |

The extreme fixture copies `samples/advanced_animation` into
`target/a07-extreme-blend-project`. In its TOML, change the tree's red/green
thresholds to `-1.7976931348623157e308` / `1.7976931348623157e308`. In the script,
replace only `set_animation_parameter("tree","speed",1.0)` with the maximum
finite f64 literal formatted as a decimal (`format(sys.float_info.max, '.1f')`).
The existing halfway request stays near the midpoint of this range. Both pixel
players run with `KILN_PIXEL_SCENARIO=advanced-animation`, required blue/blend flags
and bounds `80,104,272,136`; their assertions and timeouts are unchanged.

Local generated evidence:

- `target/a07-skin-clipboard/result.json`, editor/reopened screenshots and logs.
- `target/a07-fixes-exports/{advanced_animation,rigged_cutscene}-{native,browser}/`.
- `target/a07-fixes-extreme-{native,browser}/`.
- `target/a07-fixes-{workspace,python,quality,wasm,wasm-optout,tools,web-build,precommit}.log`.
- Before-fix receipts: `target/a07-fixes-before-{clipboard,animation}.log`.

Execution uses Linux Xvfb/software graphics and Chromium/SwiftShader. It does not
establish physical performance or Windows certification. Deferred A02 combined
inspector/A03/A04 gates and the two blocked browser stress screenshots were not
retried. External rig import and broader authoring/reimport acceptance remain open.
