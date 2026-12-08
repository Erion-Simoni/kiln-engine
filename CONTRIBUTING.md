# Contributing to Kiln

Kiln is developing a standalone 2D editor/runtime/export workflow. The
[completion plan](docs/ENGINE_COMPLETION_PLAN.md) owns scope and acceptance;
[progress](docs/PLAN_PROGRESS.md) distinguishes working features from open gates.
Integrated 3D remains gated by G2D. Published releases and temporary Actions
candidates are different; use the [download/provenance guide](docs/BUILD_PROVENANCE.md).

## Get started

- Follow [Getting Started](docs/GETTING_STARTED.md) for build requirements and
  [the tutorial](docs/TUTORIAL.md) for editor use.
- Open one of the [reference games](games/README.md), Play, make a small change,
  Save and export/run it. This exercises the same project/runtime path as users.
- Report a bug with source/version, target, exact steps, expected/actual behavior
  and relevant logs. Include GPU/backend/DPI for visual issues; source/tool/runtime
  identities for export/CI failures. A test count is not a reproduction.

## Make a change

Choose a connected user workflow and check whether its milestone already has an
implementation. Retain existing APIs/data and behavior unless a documented change
is needed. Keep patches reviewable; avoid unrelated cleanup, copied example
systems and rewrites based only on file length. Explain dependencies/architecture
changes in `docs/DECISIONS.md` before introducing them.

When a feature crosses editor/data/runtime/export boundaries, implement and check
those affected paths together. Preserve old projects or describe migration and
failure behavior. Unavailable platform checks remain explicitly unrun. For agent
sessions, follow [AGENTS.md](AGENTS.md) and the
[larger-session workflow](docs/SESSION_WORKFLOW.md).

## Validate and submit

```sh
just check
just test
```

Run focused regression checks during implementation and the appropriate broader
tests for affected code. Validate affected feature-off and browser builds; reuse
unchanged matching SDKs. Documentation-only edits need links/syntax and the
required `just check`; they do not need an unchanged full gameplay campaign.
Finish builds before GUI tests and keep GUI replays serial/isolated. Actual
widgets, Save/reopen and relocated exports are required for claims about those
workflows; model tests do not establish GUI/hardware acceptance.

Describe the problem, resulting behavior, meaningful validation and limitations
in a pull request. Include human-facing changes in [CHANGELOG.md](CHANGELOG.md)
under **Unreleased** and update relevant guides/evidence. Do not commit generated
`target/` files, caches, SDK binaries, game saves or recovery artifacts. Preserve
existing test assertions and report failed/unrun checks honestly.
