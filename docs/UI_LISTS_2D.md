# Saved scrolling lists

Use matching **v31** editor/exporter/player/browser tools. List extends the
[authored UI](UI_AUTHORING_2D.md), [typed choices](UI_CHOICES_AND_PROGRESS_2D.md)
and [named images](UI_IMAGES_2D.md) with a scrolling viewport containing up to
256 stable-ID choices. It is a specialized vertical list container. Dropdown
retains its eight-choice bound; use [Scroll containers](UI_SCROLL_CONTAINERS_2D.md) for ordinary child widget
hierarchies.

## Authoring

In UI Designer choose a screen and Add List. Expand Properties. The List draft
stages Visible rows (1–12), First row and Selected together. Expand List choices
to edit stable IDs, labels and Enabled or add/remove rows. The editor's choices
table scrolls independently of the runtime viewport. Apply List validates the
whole candidate and commits one UI Undo; Cancel List Edit discards the draft.
Save excludes unapplied drafts. Normal save/reopen retains all authored fields.

Each choice has a unique nonempty ID up to 128 bytes and a label up to 256
characters. Empty selected ID is allowed; other selections must exist. First row
is an integer between zero and `max(option_count - visible_rows, 0)`. A selection
may remain off screen while browsing. Layout controls the viewport dimensions;
rows divide its height equally. Parent clips apply to row backgrounds, glyphs,
scrollbar and hit testing. Only visible rows draw, even with 256 choices. The
16,384-quad screen budget covers the worst visible label window and ordinary
widgets; long labels may require an atlas font or fewer visible rows. All choice
characters still join custom-font baking.

```toml
[[ui.screens.inventory.widgets]]
id = "items"
kind = "List"
font_size = 12.0
layout = { offset = [20.0, 40.0], size = [240.0, 120.0] }
list = { visible_rows = 3, first_visible = 0, choices = { selected = "map", options = [
  { id = "potion", text = "Health potion", enabled = true },
  { id = "key", text = "Brass key (locked)", enabled = false },
  { id = "map", text = "Town map", enabled = true }
] } }
```

## Input, scripts and snapshots

- Up/Down and controller D-pad move among enabled choices. Home/End select an
  endpoint; PageUp/PageDown move by a viewport of enabled choices. Selection is
  revealed automatically. Held directions act once until release.
- Tab/Shift+Tab and Left/Right use normal widget navigation. Enter/accept retains
  an enabled current choice or selects the first enabled choice.
- Pointer/touch selects on matching press/release. Disabled/blank rows and the
  scrollbar consume the gesture without activating underlying widgets. Vertical
  swipes and scrollbar drags scroll without selecting. Cancel/focus loss/hide/
  disable/screen/load/option replacement clear capture.
- Wheel input preserves its target position and bounded row steps through the
  next UI tick. Scrolling does not change selection or produce a value event.
  Nonmodal list gestures consume gameplay input through release.

`ui_get_value(id)` returns the active-screen stable selected ID.
`ui_set_value(id, "map")` validates and reveals it without an input event.
`ui_set_options(id, [[id,label,enabled],...])` supports up to 256 rows on List,
keeps a surviving selection or clears a removed one, preserves a surviving first
visible ID as anchor and clamps its position. Invalid types/IDs/counts/budgets
leave the document unchanged. Successful replacement cancels capture. Input
selection changes emit the existing typed text event and `ui_clicked`; scrolling
alone emits neither. The same-value assignment can reveal a hidden selection.

Version-1 gameplay snapshots add optional List options/selection/first-row fields.
Visible-row count and layout remain authored. F5/F9 and process restarts preserve
independent selection and browsing position. Missing fields retain authored
legacy defaults; invalid values/kind changes refuse the entire restore. Pointer
capture, held keys and touch gestures are not serialized or resumed.

The authoring canvas renders List screens statically. Interactive Preview is
disabled on those screens; use Play or an exported game for List input. The
native interactive-authoring preview/close gate remains blocked after three
attempts. Other screen types keep their existing interactive preview.

## Connected example and remaining work

Open `samples/inventory_dialogue_2d`, choose Play and Browse items on the HUD.
The catalogue contains potion, locked key, map and seventeen relics. Browse with
wheel/swipe without changing selection; choose a relic to update the named icon.
End reaches the final relic, Inspect records it in game data and Back returns to
moving gameplay. Save/load retains browsing position and selection without
rerunning the controller Start callback.

[Executed evidence](evidence/A09_UI_LISTS.md) covers the actual software checks.
Horizontal/inertial scrolling and virtualized arbitrary row
widgets, list filtering/search, nine-slice/tooltips/drag-drop/UI animation,
text entry/IME, localization/accessibility and physical hardware acceptance remain
open. This batch does not accept A09/A12/G2D.
