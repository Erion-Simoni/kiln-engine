# Saved dropdowns and progress bars

Open `samples/inventory_dialogue_2d/kiln.toml` in matching **v29** tools. This
extends the [saved UI](UI_AUTHORING_2D.md) and [value controls](UI_CONTROLS_2D.md)
with stable inventory/dialogue choices and decorative numeric progress.

## Authoring

In View → UI Designer, choose a screen and Add Dropdown or Progress. Both use
ordinary anchors, parents, fonts, colors, clipping, save/recovery and UI Undo.
Select the widget and expand Properties. Control-specific fields appear above
text/font styling. Save Project excludes unapplied drafts.

Dropdown drafts contain stable option IDs, displayed labels, enabled flags and
an initial selected ID. Add/remove options and choose the initial selection,
then Apply Dropdown. Cancel Dropdown Edit discards the draft. Progress drafts
contain Minimum, Maximum and Value; Apply Progress commits them together. One
Undo UI reverses a complete applied draft; Redo UI restores it. Invalid Apply
preserves the document, including when text/geometry exceeds the UI quad budget.

Dropdown permits zero to eight choices, unique nonempty IDs up to 128 bytes and
labels up to 256 characters. Empty selected ID means no selection; otherwise the
ID must exist. Renaming/removing an option requires repairing the selection.
Progress requires finite ordered bounds within ±1,000,000 and an in-range value.
It retains fractions without snapping and never participates in focus/input.

## Input and rendering

Enter/Space or gamepad accept opens a focused Dropdown. Arrows/Home/End move the
pending enabled option. Accept commits it; Escape/gamepad cancel closes only the
popup, even on a screen that disallows Back. Tab closes and moves widget focus.
Closed Left/Right/Home/End directly changes the selected enabled option.
Held inputs act once and must release before another action.

Mouse/touch selects on release over the pressed enabled row. Disabled rows do
not activate underlying widgets. Outside press closes and consumes that click.
The popup draws and hits above ordinary controls, outside ancestor clipping but
inside the logical viewport, placing itself above/below or fitting available
height. This bounded menu is not a scrolling list or an accessibility layout.
Focus loss, hide/disable, screen changes, load and successful script replacement
cancel popup state. Nonmodal popups also capture gameplay and retain that capture
until their held activation inputs release. The popup/highlight/pointer state is
transient and never saved.

Progress draws a background and proportional fill, with optional ordinary text.
Use Focus color for fill. All controls/popup text use existing font resources,
clipping and the 16,384-quad screen budget; hidden controls and all choices count.
Authored choice labels join font baking. Dynamic non-ASCII labels still require
Extra characters or use the existing fallback; shaping/RTL is not added here.

## Scripts and persistence

| Function | Value behavior |
| --- | --- |
| `ui_get_value(id)` | Dropdown stable ID as text; Progress numeric value |
| `ui_set_value(id, value)` | Typed validated assignment; Progress does not snap; Dropdown requires empty/existing ID |
| `ui_event_value()` | Stable ID for an input selection change |
| `ui_set_options(id, options)` | Atomically replace an active-screen Dropdown's `[[id, label, enabled], ...]` choices |

Script setters generate no input events. Progress is script-driven and never
emits an input change event. Dropdown emits one latest typed change per UI tick
when selection changes; opening/cancelling/selecting the same value emits none.
`ui_clicked(id)` also reports that input change. Programmatic assignment may
retain a disabled ID for display; input skips disabled rows.

```ks
let row = array_push(array_push(array_push(array_new(), "key"), "Brass key"), true);
let options = array_push(array_new(), row);
ui_set_options("item", options);
ui_set_value("item", "key");
ui_set_value("health", 66.125);
```

Option replacement preserves an existing selected ID or clears a removed one.
It closes the popup/capture. Update choices when inventory data changes rather
than rebuilding the same menu every update. Invalid type, duplicate/missing ID,
nonfinite range or quad-budget errors return false and retain previous state.

Version-1 gameplay snapshots add optional dynamic option/selected/progress fields.
Missing fields retain authored defaults; invalid values/kind changes refuse the
whole restore. Loading restores consumed inventory choices and progress without
running the UI controller Start again or reopening a popup. Runtime v28 is
required for the new kinds, text-valued control payload and options builtin.

## Walkthrough and acceptance boundary

Use the potion to raise health from 40 to 60; it disappears from the choices.
Select Town map, save with F5, reload with F9 and verify it stays consumed. Open
Dialogue, choose Help and Confirm. Return to inventory: health reaches 100, quest
progress fills, and Brass key becomes enabled. Select/equip the key and choose
Play. The proof turns green and the hero blue; arrows move after leaving the
modal UI. Escape reopens inventory. Save/reload preserves progress and selection.

[Executed evidence](evidence/A09_UI_CHOICES_AND_PROGRESS.md) covers authoring,
history/reopen, typed scripts, snapshots and exported native/browser flows. This
is a reusable bounded UI foundation and teaching flow. [Named images](UI_IMAGES_2D.md)
now extend this example. Longer/scrolling lists, dropdown search, IME/text entry, localization/accessibility, physical
hardware and complete inventory/dialogue content acceptance remain open. A09 and
G2D remain partial.
