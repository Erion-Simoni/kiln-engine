# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 controller Inspector and
starter, 2026-12-07, following 0fb3ec5. User requested continuation. ADR-0128 records
this batch. A08 remains PARTIAL; earlier gates remain partial/deferred. G2D still
gates full 3D. Maximum three focused attempts per blocker.

## Done

- Dedicated Platformer Controller Inspector for explicit __kiln_platformer=1 Script
  properties. Eleven numeric fields and a carrying checkbox cover movement, jump,
  coyote/buffer/release, slope/stairs/snap and one-way layers. Runtime config
  validation rejects invalid/missing fields, fractional masks and non-0/1 carrying
  before component commands publish. Unmarked custom scripts retain their behavior.
- Apply/Cancel drafts, controller defaults and one-command history. Defaults retain
  custom properties/source paths. Selection/project changes or entering Play drop
  pending drafts; saved-baseline changes replace stale drafts. Pending values are
  not saved or played until Apply. Existing lock/nested/Play restrictions remain.
- Create Platformer Controller generates a uniquely named source asset and attaches
  complete saved defaults to an existing Transform/solid Kinematic body without a
  Script. The starter wires all settings to platformer_move and horizontal/Up/Down
  or configured jump/drop actions. Undo detaches and retains the source file.
- Both platformer examples opt in. Custom demonstration mode properties remain
  available. Jump example explicitly reads one-way/carry settings. New guide,
  native Inspector/create/input/restart replay, CI step and artifacts added. The
  replay emits an export catalog pointing to its actual authored saved project.
- Runtime/SDK remains v21. Native editor/player/CLI rebuilt; matching default
  target/debug/web-runtime reused. No dependency/component/game-save format change.
  Existing translating support, one-way policy, saved controller version-2 state
  and version-1 migration are retained. See A08_MOVING_PLATFORMS evidence for their
  previous acceptance and exact scoped kinematic save-continuation checks.

## Executed validation

- 1,051 locked full-workspace Rust tests pass, including five new authoring cases.
  Runtime-backed config rejection, command atomicity/no-op/history, custom fields,
  source preservation, locked entities, exact disk reload and both saved examples
  covered. The generated starter itself runs actual speed/jump/one-way/drop physics.
  Unique creation preserves earlier source files; invalid body prerequisites refuse.
- 55 Python checks, just check, native builds, Python syntax and CI YAML pass.
  All builds finished before serial GUI runs. No new WASM host ABI was introduced.
  Final pre-commit quality/whitespace passes; all 490 local README/docs links resolve.
- New real Editor replay passes its first full run: pending Save isolation, Cancel,
  multi-setting Apply in one Undo, exact Redo, defaults preserving mode/source,
  selection discard, actual Remove/Create, attachment undo retaining the asset,
  tuning, actual Up jump-through/held landing, actual Down drop, exact Stop/Save/
  restart and unchanged original scripts. Older platformer-jump and platform input
  replays also pass first runs with the updated samples.
- Six relocated native/browser exports pass: platformer_jumps, platforms_2d and
  the exact Editor-created controller project. Each retains the expected automatic
  proof marker bounds and 950 green pixels. Interactive starter input is proved in
  native Editor, not separately by the browser screenshot checks.
- Logs: target/a08-authoring-*.log. New UI receipts/screenshots/project/export
  catalog: target/a08-controller-authoring/. Exports: target/a08-authoring-exports/.
  Documentation: PLATFORMER_AUTHORING_2D.md and evidence/A08_CONTROLLER_AUTHORING.md.

## Open / deferred

- A08: complete authored obstacle-course/save-load/hardware/performance acceptance.
  Carry supports translation; angular carrying/crushing remains open. One-way
  planes target horizontal character surfaces, not global dynamic-body behavior.
- A07 full OS authoring/reimport, external rig import and hardware/performance
  acceptance remain open. A05/A06 gaps remain.
- A04 source widget gate exhausted three attempts; older general saved-physics
  divergence remains. A03 identity/override/crash-transaction and A02 combined
  Inspector gates remain deferred; do not retry in the next feature batch.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed; assertions and strict first-failure CI behavior are unchanged.
- Preserve APIs, samples/history, SDKs, caches, recovery and saves. Use matching v21
  tools/SDK. Prior v20 SDK: target/a08-prior-web-runtime-v20/. Matched fonts-only v21:
  target/a08-platforms-no-physics-runtime/. Default WASM build remains restored.
  Controllers assume stationary ancestors and one movement owner per body.

## Next

Continue independent A08 course/acceptance work. Finish feasible features/checks
and skip documented blockers after bounded attempts. Do not start A09 unasked;
G2D still gates integrated 3D work. Working branch was 0 behind/1 ahead of master
before this new checkpoint; origin/master remained 11ea08d when fetched.
