# Shared export checks

`scenarios.json` is the native/browser scenario catalog used by CI. The runner
uses Python's standard library and executes cases serially, stopping on the first
failure. The existing native and browser players own the actual assertions.

```bash
python3 tests/exports/run_scenarios.py --backend native --dry-run
python3 tests/exports/run_scenarios.py --backend native --case advanced_animation
python3 tests/exports/run_scenarios.py --backend browser --evidence-root target/local-exports
python3 -m unittest discover -s tests/native -p 'test_export_scenarios.py'
```

Use `--case` repeatedly to select several cases; catalog order is retained.
`--runtime` selects the browser SDK directory. Dry runs do not generate fixtures
or launch a player. Evidence overrides must stay under `target/`.

Each case names its source project, assertion environment and separate native and
browser evidence paths. Overrides capture platform differences such as browser
audio checks. Keep blend, bounds, motion, keyboard, pointer, sprite-drop and audio
assertions when editing cases. Per-case flags inherited from the shell are cleared
before launching a player. Toolchain and browser configuration remain inherited.

Only the existing sprite-stress and camera-edge fixture generators are allowed.
Generated projects are rebuilt under fixed `target/` paths; other project folders
are never removed. Generated-atlas authoring and unrelated editor/widget checks
remain separate CI steps. Update both this catalog and runner tests when adding a
new setup kind or assertion key; do not add shell commands to the catalog.
