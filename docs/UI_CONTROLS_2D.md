# Saved sliders and toggles

Open `samples/settings_controls_2d/kiln.toml` with matching **v28** editor,
exporter, player and prepared browser runtime. This checkpoint extends the
[shared saved UI](UI_AUTHORING_2D.md), using its layout, fonts, clipping, navigation,
script callbacks and game saves. No additional widget library is required.

In **View → UI Designer**, choose the settings screen and select speed. Expand
Properties. Minimum, Maximum, Step and Value form a draft: **Apply Slider**
validates and commits all four together; **Cancel Slider Edit** discards changes.
Save does not publish an unapplied draft. One Undo UI restores the previous range
and value; Redo UI restores the entire edit. Invalid Apply leaves authored data
unchanged. Toggle has an **Initially checked** property. Both Add buttons create
ordinary saved widgets. Merely opening Properties preserves exact saved colors.

A slider requires finite ordered bounds within ±1,000,000, a finite step between
0.000001 and 1,000,000, and an in-range value. Input and script assignments snap
to steps anchored at Minimum; both endpoints remain reachable when the final
step is partial. Authored initial values may lie between steps. Values outside
the range, nonfinite values and mismatched types refuse the whole assignment.
Saving invalid UI also refuses publication before altering the destination.

Mouse/touch presses a slider and captures its drag; releasing outside the
control commits the bounded final position. Toggles activate once on release
inside. Left/Right adjusts a focused slider by one adjacent step; Home/End selects
an endpoint. Up/Down and Tab/Shift+Tab navigate. Enter/Space or gamepad South
activates a toggle; holding a key does not repeat it. Hide, disable, screen
changes, focus loss and load cancel capture. Focus reentry waits for held inputs
to release. Modal screens capture gameplay axes/actions even when gameplay keeps
ticking behind them.

| Script function | Contract |
| --- | --- |
| `ui_get_value(id)` | Active-screen slider number or toggle boolean; false for missing/other widgets |
| `ui_set_value(id, value)` | Typed, validated, snapped assignment; returns success and emits no input event |
| `ui_event_value()` | Latest typed control value in its change callback; false for ordinary events/outside callbacks |
| `ui_clicked(id)` | Also true for a control changed by input during this UI tick |

Controls use their Value-change event name, falling back to widget ID. Multiple
changes to the same control in one UI tick coalesce into one callback carrying
the latest value. No event fires when the value stays unchanged, including at an
endpoint. Explicit screen actions remain button actions.

```ks
if script_phase() == "ui_event" {
    if ui_event_widget() == "speed" {
        let speed = ui_event_value();
        game_set("speed", speed);
        setting_set("control_speed", speed);
    }
}
```

The sample stores speed and tint independently as player preferences. During
Play, select speed **90** and enable **Blue hero**, then activate Play. The marker
turns green; arrows move the blue hero at the selected speed. Escape reopens the
settings screen. F5/F9 retains dynamic values and does not run the UI controller's
Start again. Restarting without loading reads preferences while starting a fresh
game. Preferences and gameplay slots have separate responsibilities; see
[game saving](GAME_SAVING_2D.md).

Gameplay save version remains 1. New optional widget fields preserve slider and
toggle state; old saves without those fields use authored defaults. Invalid
restores leave the current runtime untouched. Pointer captures and held input
are never serialized. Slider/Toggle first required runtime v26. Current tools use
v28, including later remapping/choice controls; use a matching prepared SDK.

See [executed evidence](evidence/A09_UI_CONTROLS.md). [Persistent remapping](INPUT_REMAPPING_2D.md) extends these settings foundations.
[Dropdowns and progress](UI_CHOICES_AND_PROGRESS_2D.md) extend these controls.
Images, text entry, scrolling lists/tooltips/containers, localization/shaping/RTL,
accessibility and complete multiplayer/device input acceptance remain open.
Software-input replay does not certify physical controllers, touch hardware or
all display sizes. A09 and G2D remain partial.
