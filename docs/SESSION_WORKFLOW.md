# Larger, complete development sessions

User-directed policy, 2026-12-08. This changes batching and stopping conditions;
it does not relax acceptance. [AGENTS.md](../AGENTS.md) and the
[completion plan](ENGINE_COMPLETION_PLAN.md) are the governing instructions.

## Choose a useful batch

Read the handoff, inspect the current tree/tools and choose a primary milestone.
Use a short plan, usually with **3–5 connected deliverables**. Prefer a complete
user workflow: authored controls, validation/saved data, runtime/script behavior,
native/browser integration, and meaningful regression/error checks. A complex
feature can be one batch; avoid filler changes to satisfy a count.

For example, an A09 settings-screen batch can integrate saved Slider/Toggle
controls, pointer/keyboard navigation and value-change events, then prove Save/
reopen, gameplay input capture and exported behavior. Split only when the actual
dependency or size requires it. It is not necessary to finish all A09 at once.

Urgent correctness work can precede feature order. The review's archive reader/
writer checks are a coherent A03 batch with parser fixtures and ordinary packed
export verification. Record why it takes priority over the scheduled A09 work.

## Keep progressing inside a prompt

1. Inspect and reproduce only what is needed for the chosen batch; reuse existing
   implementations rather than recreate foundations or copy another demo.
2. Implement connected deliverables and focused regression checks together. Do
   not end merely because discovery or the first small substep is complete.
3. Bound a blocker to **three focused attempts in total across continuations**.
   Preserve the failure, attempt count, source/target and prerequisite for retry.
   Reopen only with new evidence or a changed prerequisite, recording that reason.
4. Continue independent feasible work immediately. If a milestone has only
   unavailable/exhausted checks, proceed to the next independent Phase A batch
   under the user's continue/skip-blockers instruction. Dependencies still need
   working prerequisites; a missing library needed for a feature is not bypassed.
5. Preserve PARTIAL/BLOCKED milestones and their assertions. G2D/G3D and public
   publication require their existing acceptance/authorization. Moving past a
   blocker does not establish release readiness or authorize 3D early.

## Spend verification effort where it matters

- Batch independent source reads and checks. Keep dependent operations ordered.
- Run focused checks during implementation; run appropriate broader tests and
  `just check` for the completed batch. Repeat only for changed code, failures or
  unresolved concerns. Documentation-only edits need link/syntax checks and the
  repository's required `just check`, not a new full runtime/device campaign.
- Reuse matching unchanged tools/SDKs. Rebuild when affected source/features or
  runtime contracts change. New examples alone do not require a new SDK contract.
- Finish builds before GUI replays, and run GUI/browser workloads serially with
  isolated profiles. Preserve real widget actions, persistence, input, rendered
  assertions and relocated-export checks. A model test is not GUI acceptance.
- Use observed state/readiness and persisted results, rather than longer sleeps
  or repeated launches. Distinguish code defects, automation synchronization,
  target incompatibility and inaccessible external services before changing code.
- Measure physical performance on named hardware. Software rendering, test
  counts and scheduler stage declarations are not hardware/parallelism evidence.

## Complete the handoff

Commit reviewable batches, rewrite `STATE.md` and report working behavior, checks,
remaining limitations and the next batch. A normal continuation should not end
with an offer to do already-authorized remaining work in another prompt.
Report several completed connected outcomes when feasible; do not promise a
fixed amount per prompt or invent completion percentages. A user-requested
review/planning session can close with an evidence-backed plan and workflow.
