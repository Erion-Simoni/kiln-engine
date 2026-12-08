# Kiln Session Handoff

Branch fix/a01-ci-baseline. Current checkpoint: review adoption and larger-session
policy, 2026-12-08, following master 5dc9978. User supplied a full project review
and requested useful additions to the A01–A... plan plus more work per prompt.
This is a review/planning/documentation batch; no engine feature or gate closes.
Latest completed feature checkpoint remains A08 combined course, 0e9dcd6.

## Done

- Read the full supplied review and checked its snapshot against local source.
  Fast-forwarded to merge 5dc9978 (identical tree to 0e9dcd6). Reviewed archive
  reader/writer, scheduler, renderer capacity, saved UI kinds and existing plan.
  Separated source-confirmed concerns, reported CI symptoms, existing scope and
  subjective scores. Ratings/percentages are not project acceptance or estimates.
- Added owned RV01–RV14 follow-ups to ENGINE_COMPLETION_PLAN.md. Urgent A03
  archive validation/atomic packing precedes scheduled A09. Current-source atlas/
  reference-game/artifact triage is source-pinned; existing API/animation/input/
  audio/VFX/navigation tasks are refined rather than duplicated. Maintenance,
  capacity/scheduler measurement and public newcomer/security evidence are explicit.
- Source inspection confirms unchecked archive metadata/ranges and size-based
  allocations, duplicate entries and truncation-before-validation packing. No
  exploit or dangerous allocation was attempted, and these engineering fixes
  remain OPEN. Parser resource contracts must not become a blanket package-size
  ceiling. No new dependencies/runtime contract/schema changes.
- AGENTS.md/SESSION_WORKFLOW.md now target substantial connected batches, usually
  3–5 deliverables (not a quota), complete feasible work within the prompt, carry
  three-attempt limits across sessions and permit the next independent Phase A
  work when only unavailable/exhausted gates remain. Reuse matching tools/evidence,
  batch checks, keep builds before serial GUI replays and retain release gates.
- Replaced the stale Immediate next session instruction to restart A01. Added
  CONTRIBUTING.md, structured bug/feature issue forms, an explicitly unreleased
  CHANGELOG.md and navigation links. Corrected stale A07-only repository-guide
  wording. Existing three reference games remain the integration target; an extra
  RPG is optional. G2D still gates 3D; publication remains separately authorized.

## Validation and evidence

- Full review assessment/source links and hosted observation table:
  docs/REVIEW_2026_12_08.md. Authoritative actions: completion plan RV01–RV14.
- GitHub metadata: master 5dc9978 CI/reference games were in progress; Windows
  candidate successful; release candidate 48035994415 failed Download artifact
  probe before building. Previous-source 0e9dcd6 CI 48027852911 failed native/
  browser atlas recipe steps; reference run 48027852607 failed authoring. Supplied
  KeyError/pixel timeout causes remain reported, not reproduced here. Releases
  endpoint returned zero. Metadata receipts: target/review-2026-12-08/.
- Direct log fetch returned HTTP 403 (one attempt); job metadata provided the
  failed steps instead. Do not loop on unavailable log downloads or infer a Linux
  compilation defect from the artifact probe.
- Required just check, documentation links, issue-form shape/YAML, workflow YAML,
  plan milestone/action IDs and whitespace checks pass. All 595 local links
  resolve; two issue forms/four workflow YAML files validate. CI-pinned mdBook
  0.4.52 builds the docs including new review/session chapters. Receipts/logs:
  target/review-2026-12-08/{validation.json,check.log,mdbook.log,observations.json}.
  No runtime code changed, so the unchanged full workspace/GUI/hardware
  campaign is not rerun. Prior A08 evidence is 1,099 Rust/55 Python tests and ten
  exports; those counts are historical, not fresh results for this docs batch.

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

1. Complete the urgent A03 archive batch: define bounded reader/writer contracts,
   add safe malformed V1/V2/metadata/mmap/changed-file fixtures, implement checked
   pre-allocation validation, preflight inputs/atomic pack publication and verify
   valid packed native/browser exports. Use existing dependencies; keep valid
   old archives and source data intact.
2. Refresh source-pinned A01/A03/A07 atlas/reference failures and reproduce only
   actionable symptoms. Record attempts/new prerequisites, never reset old
   exhausted gates. Current service access is not compilation evidence.
3. Proceed to the connected A09 settings/input batch (saved Slider/Toggle controls,
   authored data/validation, focus/events/script wiring, capture/focus-loss and
   reopen/export checks). Follow A09–A12 feature order, advancing independent
   feasible Phase A work in the same prompt when appropriate.

Do not stop after the first tiny fix or require another continue to move past a
known unavailable gate. Keep test assertions, saves/recovery/SDKs and release
acceptance intact. Use matching v25 tools until an actual semantic change needs
another contract. Master at review inspection is 5dc9978.
