# Saved UI images

Use matching **v30** editor, exporter, player and browser tools. Images extend
[the saved UI document](UI_AUTHORING_2D.md), not a separate widget system. The
inventory/dialogue example now displays item icons, a changing portrait and a HUD
badge from two small PNG atlases.

## Authoring

Open View → UI Designer and expand **Fonts / Images**. Supply a unique Image ID
and PNG File path, then Import PNG. A project-local file is registered in place;
an external file copies to `assets/ui/`. Different bytes never overwrite an
existing filename. Undo removes the registration while retaining the copied file.

Select a named resource and edit normalized U0/V0/U1/V1. **Apply image crop**
validates all images and commits one Undo UI; Cancel discards the crop draft.
Save excludes unapplied drafts. Names can share one source file and use separate
atlas regions; each unique source uploads once per UI bank.

Add Image, then select it and expand Properties. Choose a registered name (or
empty), Contain/Cover/Stretch, then **Apply Image**. These fields are a single
Apply/Cancel draft with Undo/Redo. Contain preserves aspect ratio inside bounds;
Cover fills bounds by cropping the source; Stretch fills without preserving
aspect ratio. Tint, anchors, parent clipping, optional caption and visibility
use ordinary widget fields. Images are decorative and do not receive focus or
emit input events. Set Blocks pointer when an image should consume pointer hits.

Referenced registrations cannot be removed. Asset moves rewrite registered paths
through the shared dependency walker while retaining image names and asset IDs;
referenced asset deletion is guarded. Save/reopen retains the registry, UVs and
widget settings. Reload images refreshes externally edited PNGs. Failed preview
reload retains the last valid bank for that project and displays an error.
Switching projects clears the previous owner's bank.

```toml
[ui.images.potion]
path = "assets/ui/items.png"
uv = [0.0, 0.0, 0.33333334, 1.0]

[[ui.screens.inventory.widgets]]
id = "item_icon"
kind = "Image"
image = "potion"
image_fit = "Contain"
layout = { offset = [260.0, 10.0], size = [40.0, 30.0] }
color = [1.0, 1.0, 1.0, 1.0]
blocks_pointer = false
```

## Scripts and saves

`ui_get_value(id)` returns the active-screen image's stable resource ID as text.
`ui_set_value(id, "key")` swaps it; `""` clears the slot. Unknown names, wrong
value types and missing/off-screen widgets return false without mutation.
Assignments create no input events. Runtime scripts select registered names;
they do not open arbitrary paths or upload textures during a tick.

Version-1 game snapshots add an optional image ID per Image widget. They retain
script swaps across F5/F9 and fresh-process restarts. Legacy snapshots without
that field use the authored image. Invalid names or changed widget kinds refuse
the restore atomically. Static UVs/fit, encoded PNGs, GPU handles and transient
preview data are not serialized. Moving a PNG preserves saved resource names.

## Limits and readiness

A document allows 64 named images, relative exported paths up to 1024 bytes and
finite nonempty UV rectangles within 0–1. Sources must be PNG, at most **16 MiB
encoded**, **4096 pixels per dimension**, and **64 MiB aggregate unique RGBA8**
per prepared UI bank. Shared paths count once. All sources decode before any
GPU upload or successful export publication. Native reads are bounded and refuse
observed symlink/escape paths. This is not a hostile-filesystem race guarantee.

Editor Play, native player and browser prepare their own overlay image banks.
Missing/corrupt/over-budget resources refuse export/startup with a resource error;
the browser remains at its error gate with Reload game for recovery. The low-level draw API displays
a magenta checker for a referenced name absent from its supplied bank. Empty
slots remain blank. PNG color uses sRGB with linear alpha; optional mip colors
average in linear light. Image geometry and optional text count against existing UI
quad budgets. Scene and UI texture ownership remain separate.

[Executed checks and receipts](evidence/A09_UI_IMAGES.md) describe the actual
software acceptance. Nine-slice, UI animation, drag/drop, scrolling lists, text
entry/IME, localization/accessibility, physical devices and full A09/A12/G2D
acceptance remain open.
