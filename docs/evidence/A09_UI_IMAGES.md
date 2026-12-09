# A09 saved image checkpoint — 2026-12-09

Branch `fix/a01-ci-baseline`, following 4b3f0b3, ADR-0138. This connected batch
adds shared saved Image widgets/resources, bounded PNG/atlas preparation, import/
crop/fit history, strict script swaps and legacy-compatible snapshots. It extends
the existing inventory/dialogue workflow with icons, portraits and a HUD badge.
Runtime **v29**; game saves/preferences stay version 1. No dependency or release.
[Contract and walkthrough](../UI_IMAGES_2D.md).

## Executed checks

- Locked workspace: **1,170 Rust tests** pass, 14 new. Final editor image tests
  pass after hardening observed destination-link checks; fonts-enabled UI tests,
  `just check` and **55 Python checks** pass. Native tools and strict full/fonts-only
  WASM Clippy/build/preparation complete before GUI replays. Prior v28 SDK remains
  at `target/a09-images-prior-web-runtime-v28/`.
- Model/drawing tests cover IDs/paths/UVs/counts, zero-upload refusal, shared-source
  upload deduplication, corrupt/oversized/dimension/aggregate bounds, Contain/Cover/
  Stretch and parent UV clipping, tint/disabled alpha, extreme finite crops,
  decorative input, empty slots and visible missing-bank fallback. Editor data
  tests cover import collision safety, Undo/file retention, guarded removal,
  persistence, dependency/path rewriting with stable asset identity and observed
  symlink refusal without creating directories outside the project.
- Actual inventory/dialogue scripts update icons and portraits. Runtime tests
  cover strict text builtins, absent/off-screen IDs, no synthetic events, named
  snapshot restoration across asset moves, legacy defaults, invalid-name refusal
  and unchanged live state after failed restore. Scene/UI texture banks stay
  separate; resources prepare before upload/startup/export publication.
- Real editor replay passes external PNG import, Undo retaining its copied file,
  crop and resource/fit Save-before-Apply/Cancel, invalid crop refusal, whole Apply
  in one Undo/exact Redo, referenced removal disabled, unassigned removal retaining
  bytes, Add Image/Undo, actual cropped preview and normal save/reopen. The exact
  saved project is retained for the native export replay.
- Eleven actual CLI refusals cover missing/corrupt/oversized PNG, invalid crop,
  unknown registration and old v28 SDK compatibility, before native/web output
  publication. The CI native job executes five native cases without requiring a
  browser SDK; the browser job runs all cases. If no historical SDK exists there,
  its compatibility case gives a copied current bundle a v28 contract declaration.

The exact editor-saved project passes relocated native export with source hidden,
unrelated cwd and no developer-tool PATH. Eight source-color checks pass at
640x480: potion/map/key icons, keeper/happy portraits, restored map and HUD badge.
Actual F5/F9 across processes restores image IDs, dynamic choices/progress and
Start count 1; disabled/outside/popup/gameplay assertions remain. Final proof has
**4096 green / 256 blue pixels**.

Both full/fonts-only relocated nested browser exports pass nine source-color
checks, pointer/touch/keyboard/software Gamepad API, inventory/dialogue, actual
F5/F9/Start-once and movement. Each has **1024 green / 64 blue pixels** and no page
errors. Missing/corrupt PNG responses retain hidden gameplay and unchanged slot
storage at the error gate; repairing the response and Reload -> Ready -> Play
recovers the original icon. Existing slider/toggle browser drag, focus cancellation,
held keys, preferences and actual save/load gameplay regression passes.

The prior Dropdown/Progress editor replay also passes its complete draft/history/
reopen/Play/F5/F9/dialogue/equipment/movement and source-preservation assertions.
Its first run timed out at normal Quit; another exposed a fixed resize corner
clicking inside a wider dock. The helper now observes the painted frame before
resizing, verifies width and retains close-timeout screenshots. The final fresh
replay passes on attempt 3, without dropping assertions. No new gate is exhausted.
Seven editor/export/refusal/regression receipts are verified in
`target/a09-images-validation.json`; Python/JS syntax, YAML, local Markdown links,
whitespace and pinned mdBook 0.4.52 build pass.

## Replay findings and boundaries

The native image assertion exposed `[255,188,0]` for a PNG's `[255,128,0]`:
linear-texture upload double-encoded midtones on the sRGB surface. An explicit
sRGBA artwork upload fixes the image path while retaining existing linear RGBA/
font contracts. A new test checks linear-light sRGB mip colors and linear alpha;
full workspace/check/builds repeat because this touches the shared renderer.
Source-color assertions stay exact, with the same small dithering tolerance.


The first editor replay correctly changed the currently selected resource, but
its harness assumed Redo also restored the resource-picker selection. The picker
is transient: Undoing import selected the first surviving resource. Explicitly
reselecting the imported resource after Redo fixes the harness. Expected saved
UVs use the exact authored f32 roundtrip. The second complete editor replay passes;
no assertion is dropped and no product failure is hidden.

The browser startup harness initially expected a disabled Play button after
resource failure. The established shell replaces it with Reload game. The replay
now asserts that label, hidden gameplay and unchanged storage, then repairs the
response and exercises Reload → Ready → Play. This retains the existing recovery
contract rather than disabling it for images.

Runtime builtin tests initially tried an off-screen portrait. Entering Dialogue
first preserves the existing active-screen-only API contract. The script itself
already performed the swap on that screen. Initial Clippy/borrow errors are
fixed before matching builds and all GUI replays. These are resolved findings;
old deferred gate attempt counts remain unchanged.

Native evidence uses Linux Xvfb/software graphics; browser evidence uses
Chromium/SwiftShader and software Gamepad API. It does not certify physical
hardware, performance, localization/accessibility, IME, scrolling lists or full
inventory/dialogue content. A09/A12/G2D remain PARTIAL. General source restart,
physics restore and previously exhausted/external gates retain their old status.

## Reproduce and receipts

```sh
cargo test --locked --workspace
cargo test --locked -p kiln-ui --features fonts
just check
python3 tests/native/ui_images_smoke.py
KILN_CHOICES_EXPORT_EVIDENCE=target/a09-images-native python3 tests/native/ui_choices_export_smoke.py
WEB_CHOICES_EVIDENCE=target/a09-images-browser node tests/web/ui_choices.cjs target/debug/web-runtime
WEB_CHOICES_EVIDENCE=target/a09-images-browser-no-physics node tests/web/ui_choices.cjs target/a09-images-no-physics-runtime
python3 tests/native/ui_image_refusals.py
```

Replays run serially after builds with isolated projects/player data/browser
profiles. Xvfb/xdotool/ImageMagick and Playwright/Chromium are required. Full and
fonts-only SDKs must match v29. Native CI can use `ui_image_refusals.py
--native-only`; web CI uses its prepared SDK and retains all refusal artifacts.
Existing inventory/browser replays gain image-pixel and startup-error assertions,
retaining their earlier input/gameplay/save assertions. New editor replay and
refusal cases join CI. Screenshots/snapshots/results stay under
`target/a09-images-{editor,native,browser,browser-no-physics,refusals}/`; logs are
`target/a09-images-*.log`. These generated files are not committed.
