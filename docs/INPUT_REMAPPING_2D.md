# Persistent input remapping

Use matching **v27** tools and open `samples/input_remapping_2d/kiln.toml`.
The project supplies action defaults; each player can override bindings without
changing the project or rolling them back by loading a gameplay save.

## Project defaults

Choose **View → Input Rebinding**. Click a binding, then press a fresh key or
modifier chord. Escape or Cancel Binding cancels without changing the action.
Held/repeated keys are ignored. The panel records Ctrl/Shift/Alt, consumes its
key so editor shortcuts/tools do not also act, and uses the same key names as
Play and both exported runtimes. The native player uses this project map
instead of injecting sample defaults; an empty map means no actions. Undo Bindings/Redo Bindings restores whole edits;
Save Project and reopen preserve them. New action IDs avoid existing IDs even
when earlier actions were removed. Switching projects clears pending capture
and panel history. Gamepad default bindings retain the existing project schema;
this editor picker captures keyboard chords.

Maps allow at most 256 actions and 16 bindings/action. IDs are nonempty, at most
128 bytes, and agree with their map key. Key names are nonempty, at most 64 bytes
and contain no control characters. Gamepad buttons use existing runtime indices
0–16; axes use 0–5 and finite thresholds 0.1–1. Gamepad bindings do not take
keyboard modifiers. Invalid project input refuses Save/Save As, parse/runtime
setup and export without publishing a candidate. Existing defaults remain intact.

`KeyJ`, `J` and `j` normalize to the same logical key; `Num3`/`Digit3` become `3`.
Ctrl/Shift/Alt chords require the exact requested modifiers, so plain J and Ctrl+J
are separate bindings. Gamepad-axis samples must be finite and within ±1; values
below the authored threshold do not act. Digital axis results remain signed ±1.
Multiple merged samples select greatest magnitude with a positive tie break.

## Player settings screen

In the sample, choose **Remap Fire**, then press a fresh key/chord or gamepad
button. The displayed binding and status update after persistence succeeds.
Escape or Cancel Capture cancels. Choose Play: holding the mapped action moves
the blue marker and turns the proof green. Escape reopens settings. Restore
Defaults removes the player's override for Fire while retaining other actions
and preferences. Reload the game without loading a slot to verify preferences.

Capture ignores the opening/held inputs until release, modifier-only presses,
axis drift, and reserved F5/F9 keys. It consumes keyboard/gamepad navigation,
including a button's semantic menu token, while allowing pointer Cancel. Gameplay
axes/actions stay blocked until capture finishes and its held keys/buttons
release. Focus loss, load and scene transition discard transient capture. No
physical input/capture state is serialized. Current input is a merged player
stream; this does not introduce multiple players or analog-axis capture.

| KilnScript | Result |
| --- | --- |
| `input_binding(action, index)` | Current effective plain-text label, or empty if absent |
| `input_rebind(action, index)` | Begin capture; true on acceptance, false if busy/invalid |
| `input_rebind_cancel()` | Cancel a pending capture; true if one existed |
| `input_rebind_status()` | `idle`, `waiting`, `saved`, `cancelled` or `error` |
| `input_rebind_error()` | Latest failure detail, or empty |
| `input_reset_bindings(action)` | Atomically restore authored defaults; false on failure/unknown action |

Indices are zero-based. Capture replaces an existing binding or appends at the
current count, up to the binding limit. Other indices refuse. Unknown actions
cannot create overrides. The host delivers `input_rebind_saved`,
`input_rebind_cancelled` and `input_rebind_error` UI events with an empty widget ID;
a paused settings screen can refresh labels in those callbacks. Shared registry
calls work in scene/entity scripts; capture/preferences return to the parent even
when an attached callback fails. Prefer the existing authored modal UI for menus.

The independent preferences version remains 1, with optional `input_bindings`
containing complete binding lists per overridden action. Legacy documents omit
it and use defaults. Removed action overrides stay stored but inactive. Restart
and scene changes retain overrides. Loading an older F5 slot restores gameplay,
uses current preferences and never restores a pending capture. Resetting one
action preserves other preference fields. Corruption, unsupported versions,
invalid overrides or write/quota failures retain previous valid live bindings
and stored bytes; status/error describes the refusal. F9 never repairs or
overwrites a corrupt preferences file implicitly.

See [executed evidence](evidence/A09_INPUT_REMAPPING.md), [settings controls](UI_CONTROLS_2D.md)
and [game saves](GAME_SAVING_2D.md). Physical-device/hardware acceptance, layouts
beyond logical key names, all extremely brief modifier chords between fixed ticks,
per-device/multiplayer routing, analog capture, device glyphs/dead-zone controls,
localization and accessibility remain open. A09/G2D are not accepted by this batch.
