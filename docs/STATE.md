# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 translating supports and one-way
character platforms, 2026-12-07, following 11ea08d. User requested continuation.
ADR-0127 records this batch. A08 remains PARTIAL; earlier gates remain partial/
deferred. G2D still gates full 3D. Maximum three focused attempts per blocker.

## Done

- PR #27 merged the previous 413ad32 checkpoint into master. Fast-forwarded this
  branch to 11ea08d after verifying identical source trees; no source conflict or
  history rewrite. The new batch follows that synchronized baseline.

- Actual Kinematic translation recorded around each physics step. Initial support
  is acquired against the prior platform pose, then carry is collision-clipped
  before solving input at the current snapshot. Stable source IDs persist; solver
  handles/motion caches are transient. Jump applies this tick's translation then
  detaches; explicit one-way drop detaches immediately.
- Horizontal wall clipping retains usable platform ground. Vertical compression
  detaches and ignores that support until separation, preventing ceiling teleport.
  Removal, masks, sensors and duplicate identities are revalidated. Platforms
  continue their authored motion; crushing/damage and angular carrying are excluded.
- New config: integer one_way_mask, boolean ignore_one_way/carry_platforms. One-way
  character policy uses the upper world-bound plane with actual cast geometry,
  intended for horizontal platforms. Ordinary ray/overlap/events/dynamic contacts
  retain geometric behavior. Existing move_character script API defaults solid.
- Private controller state version 2 adds support/ignored-support IDs. Version 1
  remains accepted and reacquires support without losing jump velocity/timers/edges.
  Pose/support publish together after successful non-stale callbacks. Named results
  add support_entity and actual carry_dx/dy. No component or game-save format change.
- Saved platforms_2d includes translating support, one-way lift/shelf, automatic
  carry/jump/landing/drop checks and an arrows/Space/Down character. Existing saved
  Physics Layer/Mask/velocity and Script properties author settings. Shared catalog
  now has 23 scenarios, with prior order/assertions retained; portable example added.
  Native input replay and CI artifacts added. New MOVING_PLATFORMS_2D.md and evidence
  plus current compatibility/progress/navigation/plan docs updated.
- Runtime contract is v21. Matching native tools/default browser SDK rebuilt.
  Prior v20 SDK at target/a08-prior-web-runtime-v20/; matched fonts-only v21 SDK
  at target/a08-platforms-no-physics-runtime/. Default WASM build restored after
  the fixture. Dependencies unchanged; prior SDKs/caches/receipts preserved.

## Executed validation

- 1,046 locked full-workspace Rust tests pass, including 13 new policy/scene tests.
  Separate no-physics refusal unit passes. 55 Python checks, just check, strict
  default/opt-out WASM Clippy and native/default/opt-out runtime builds pass.
- First-tick horizontal/up/down acquisition, one-way passage/landing/drop/default
  solid behavior, ray geometry, masked/sensor/removed/duplicate support, jump
  detachment, carry opt-out, wall clipping, ceiling compression/separation and
  callback failure covered. Existing geometry and jump regressions pass.
- Saved scene matches exact final positions at 30/60/144 render Hz with all real
  carry/lift/landing/drop flags asserted. Translating-support JSON save resumes
  exact future rider/platform poses and controller memory; old version-1 state
  migrates to that same continuation. This is scoped kinematic replay evidence.
- Real Editor replay passes first run: automatic scene proof, actual Space up
  through shelf, landing/held safety, actual Down drop to solid floor, exact
  Stop/Save/restart properties and unchanged script bytes. Prior jump replay passes.
- Six relocated native/browser exports pass: platforms_2d, platformer_jumps and
  advanced_animation. New marker bounds [144,14,176,46]; fade/tree mixes retained.
  Broad browser physics/query/sensor/tile/joint/checkpoint/scene regression passes.
- Old v20 and matched v21 physics-disabled SDKs reject before output publication.
  Broad physics replay's optional minimal branch unselected; separate CLI boundary
  verified. Logs/receipts under target/a08-platforms-*.log, a08-platforms-editor/,
  a08-platforms-exports/, a08-platforms-physics-browser/ and rejection JSON.
- Final pre-commit just check, whitespace, Python syntax and CI YAML pass; all
  478 local documentation links resolve. No deferred assertion/gate was weakened.

## Open / deferred

- A08: dedicated controller Inspector widgets, complete authored obstacle-course/
  save-load/hardware/performance acceptance. Carry supports translation; angular
  carrying/crushing remains open. One-way planes are intended for horizontal
  character surfaces, not a global dynamic-body one-way solver.
- A07 full OS authoring/reimport, external rig import and hardware/performance
  acceptance remain open. A05/A06 gaps remain.
- A04 source widget gate exhausted three attempts; older general saved-physics
  divergence remains. A03 identity/override/crash-transaction and A02 combined
  Inspector gates remain deferred; do not retry in the next feature batch.
- Browser sprite_offscreen/sprite_overflow screenshot timeouts remain blocked,
  not passed; their assertions and strict first-failure CI behavior are unchanged.
- Preserve APIs, samples/history, SDKs, caches, recovery and saves. Use matching v21
  tools/SDK. Controllers assume stationary ancestors and one movement owner per body.

## Next

Continue A08 controller authoring/acceptance work. Finish independent features/checks
and skip documented blockers after bounded attempts. Do not start A09 unasked;
G2D still gates integrated 3D work.
