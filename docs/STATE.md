# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: A08 combined physics course,
2026-12-08, following 0f6e55c. User requested continuation; ADR-0133 records this
batch. A08 remains PARTIAL. Maximum three focused attempts per blocker; user
explicitly requested moving on from checks that cannot be completed here.
G2D still gates full 3D.

## Done

- Extended existing platforms_2d instead of copying its controllers into another
  example. First nine entity IDs/order, input/settings and original carry/lift/
  one-way jump/landing/drop proofs retained. Add an isolated capsule stair/slope
  probe, a cyan sensor removed at tick 200 while the rider is inside, filtered
  overlap/ray queries, exact rider/root enter/exit counts and a contactless
  limited motorized slider. Trigger bit 8 raises only the orange rider's mask
  from 6 to 14. Other actors retain their masks/settings.
- Live marker is blue during checkpoint overlap; green after tick 240 requires
  every original/new proof. Slider motor speed 12, force 10000, limits 0..30;
  zero motor speed refuses proof. Separate collision layers isolate new probes.
- Actual Inspector replay edits joint drafts, Cancel/Apply, Undo/Redo and restart;
  actual F5/F9 inside continues through one removal exit; completed load replays
  neither event. Stop/Save retains authored poses/source bytes. Replay emits a
  catalog pointing to its exact saved project; native/browser exports use it.
- Guide, runtime course regressions, native/browser UI tests and CI artifacts
  added. Shared catalog retains 27 cases/prior assertions. Existing v25 schema,
  components/APIs and physics-enabled browser SDK reused. Native tools built.
  No dependency, engine contract change or solver-cache serialization.

## Executed validation

- 1,099 locked full-workspace Rust tests pass, including four new cases. Combined
  course agrees exactly at 30/60/144 render Hz. Saves at ticks 100/200/260 continue
  with matching scene identities and positions within 0.005 units, retaining
  callback/query counts, removal and completed proofs.
- Negative motor/sensor/over-height stair runs refuse proof. Low-level joint test
  reverses motor, tightens limits, removes/recreates endpoint collider and joint
  component; one constraint restored and surviving body handle/generation retained.
- 55 Python tests, just check and native editor/CLI/player build pass. All builds
  finished before serial GUI checks. Existing matched v25 SDK reused.
- New actual Editor replay passes first full run: pending Save isolation, Cancel,
  two-field Apply in one Undo, exact Redo, restart of disabled settings, disabled
  motor refuses proof, original settings restore full proof. Actual F5/F9 before
  removal and after completion retain exact counts. Authored source/poses survive.
- Live relocated nested-route Chromium/SwiftShader export passes actual F5/F9
  inside/completed course with source unavailable. Counts/removal/gate/all proof
  flags retained; no page errors. Previous platform-input and controller-authoring/
  starter/history/restart replays pass. Exact editor-saved project exports pass
  native/browser at [144,14,176,46], 950 green pixels.
- Eight shared-catalog native/browser regression exports pass: platforms_2d,
  contact_save_2d, rotating_platforms_2d and advanced_animation. Existing bounds,
  pixel and fade/tree mixed-texture assertions retained. Ten exports pass including
  the exact authored project. Final just check, 55 Python tests, native/browser
  replay syntax, CI YAML and whitespace checks pass. All 554 local README/docs
  links resolve; receipt target/a08-course-doclinks.json.
- Logs target/a08-course-*.log. Receipts: a08-course-editor/ (includes actual saved
  project catalog), a08-course-browser-live/, a08-course-controller/,
  a08-course-authored-{native,browser}/, a08-course-exports/ (all under target/). Guide
  PHYSICS_COURSE_2D.md; evidence evidence/A08_COMBINED_COURSE.md.

## Open / deferred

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

At the next continuation, advance to independent A09 input/UI work under the
user's explicit policy to skip unavailable checks and continue the plan. Retain
A08 as partial: general dynamic-pose and hardware/performance acceptance are
still open; do not repeat exhausted blockers. This session changes only A08;
full integrated 3D remains gated by G2D. Fetched master is 11ea08d; branch was
0 behind/6 ahead before this batch (seven ahead including this checkpoint).
