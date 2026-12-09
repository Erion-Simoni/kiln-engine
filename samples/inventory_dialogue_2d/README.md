# Saved inventory and dialogue UI

Open `kiln.toml` in matching **v29** tools. Use the potion: health rises from 40 to
60 and the potion disappears. Select Town map, F5/F9 and verify it stays consumed.
Open Dialogue, choose Help and Confirm. Return to Inventory, select/equip Brass
key and choose Play. The proof becomes green and the hero blue; arrows move it.
Escape reopens inventory.

Dropdowns support pointer/touch, keyboard and gamepad navigation; Escape closes
the popup before a screen. Disabled rows and outside clicks do not click through.
F5/F9 preserves choices/progress and does not resume a transient popup or rerun
Start. Progress bars are decorative, script-driven numeric values.

UI Designer uses Apply/Cancel drafts for option/selection or range/value changes,
with one complete Undo UI/Redo UI. See `docs/UI_CHOICES_AND_PROGRESS_2D.md` in the
source repository for contracts and acceptance limits.

Icons and portraits are named crops from `assets/ui/items.png` and `portraits.png`.
The potion/map/key icon follows selection; Help/Confirm changes the portrait;
F5/F9 preserves named image swaps. The HUD badge remains visible during gameplay.
These tiny fixtures are original generated solid-color RGBA PNGs with transparent
borders, authored for this repository; no third-party artwork/license is required.
Use Fonts / Images to import/crop resources and Image Properties Apply/Cancel to
assign names and fit. See `docs/UI_IMAGES_2D.md` for limits and error handling.
