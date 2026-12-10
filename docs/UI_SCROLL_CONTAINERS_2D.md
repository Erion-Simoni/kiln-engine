# Saved scroll containers

Use matching **v31** editor/exporter/player/browser tools. Scroll adds a vertical
viewport for ordinary child widgets to the [saved UI](UI_AUTHORING_2D.md).
Buttons, labels, [images](UI_IMAGES_2D.md), panels, value controls and nested
containers use the existing Parent field. [List](UI_LISTS_2D.md) remains a
specialized choice control with its own gestures and visible-row limit.

## Authoring and layout

Add Scroll in UI Designer and expand Properties. The Scroll draft stages Content
height and Position together. Apply Scroll validates and commits one UI Undo;
Cancel Scroll Edit discards it. Save excludes drafts. Parent ordinary widgets to
the Scroll ID, or parent a Panel containing a card's image/label/button. Nested
Scroll uses the same parent relationship; missing parents and cycles refuse
publication. Save/reopen preserves the hierarchy and viewport settings.

Content height is finite within 0–1,000,000 logical pixels. Position is a finite
0–1 fraction. Effective pixel offset is `position * max(content_height -
viewport_height, 0)`. The fraction survives resizing; content that fits has no
effective movement. Children lay out in the virtual content height and viewport
width minus a reserved 12-pixel scrollbar strip. Anchors/stretch use that virtual
space. Every ancestor clips rendering and pointer hits; clipping adjusts image
and glyph UVs as well as geometry. Scrolling does not expand the existing screen
widget, font or 16,384-quad budgets: hidden/off-screen children still count.

```toml
[[ui.screens.inventory.widgets]]
id = "cards"
kind = "Scroll"
text = ""
layout = { offset = [20.0, 40.0], size = [280.0, 136.0] }
scroll = { content_height = 480.0, offset = 0.0 }

[[ui.screens.inventory.widgets]]
id = "inspect_map"
parent = "cards"
text = "Inspect map"
layout = { offset = [52.0, 168.0], size = [200.0, 24.0] }
event = "inspect_map"
```

Authoring preview renders Scroll/List screens statically. Their interactive
Preview is disabled because the native List preview/close gate exhausted three
attempts. Use Play or an exported game for input. Other screen kinds keep their
existing preview; this batch does not retry that blocked gate.

## Input and focus

Wheel goes to the nearest enabled scroll ancestor under the top pointer owner.
When it cannot move at its boundary, an enclosing Scroll can handle the event.
One queued row step pans 40 logical pixels; hosts retain wheel position and
bounded steps through fixed ticks. The platform supplies the notch's line count.
An unrelated overlay does not route wheel input to a viewport behind it.

A button press can activate on release. Once a vertical swipe starts, it pans and
cancels the pending child click. Background swipes and scrollbar track/thumb drags
also pan. Child sliders and Lists retain their own gestures. Reset/focus loss,
hide/disable, screen changes, load and programmatic viewport moves cancel capture.
Nonmodal scroll interactions consume gameplay input through release. Wheel/swipe/
keyboard panning creates no synthetic child or value-change events.

Tab and directional links can reach off-screen children that scroll ancestors
can reveal. Spatial navigation prefers candidates in the same scroll group;
ordinary clipping, hidden and disabled ancestry still exclude unreachable targets.
Reveal works from the inner container outward, scrolling only as far as needed.
Oversized targets align to the reachable viewport top. Wheel browsing preserves
existing focus, even when it becomes off screen. Interacting by keyboard reveals
that focused control again. A focused Scroll itself supports Up/Down, PageUp/
PageDown and Home/End; held keys act once. Tab/Left/Right leave it normally.

## Scripts and saves

`ui_get_value("cards")` returns the normalized fraction on the active screen.
`ui_set_value("cards", 0.5)` sets it without a value event; invalid type/range/
nonfinite input returns false and preserves state. Moving a viewport cancels
pending child captures and owned dropdowns. Content height remains authored.

Version-1 game snapshots add an optional `scroll_offset` per Scroll. They retain
fraction and focused widget independently across F5/F9 and fresh processes;
loading does not scroll a saved off-screen focus into view until navigation or
activation. Missing fields use the authored initial fraction, including when
startup focus reveal had moved the live copy. Invalid fractions and changed kinds
refuse restoration atomically. Pointer/drag state and authored-default metadata
are not serialized; the controller Start callback does not run again.

## Connected example and limits

In `samples/inventory_dialogue_2d`, choose Play, then Inventory cards on the HUD.
The satchel contains six Panels, each with an image, description and inspection
button. Wheel without activating a card, tab to reveal later buttons, swipe over
a button without inspecting it, save/load at a different browsing position, then
inspect the final chart. Back to top uses the script setter; Back to game resumes
movement. The original catalogue/choices/equipment workflows remain available.

[Executed evidence](evidence/A09_UI_SCROLL_CONTAINERS.md) records the checks and
limits. This batch covers vertical child containers and nested wheel/focus logic.
Horizontal/inertial scrolling, gesture handoff during a nested swipe, grids with
virtualized arbitrary row widgets, searching/filtering, text entry/IME,
localization/accessibility and physical device/performance acceptance remain
open. A09/A12/G2D remain partial.
