# Saved inventory and dialogue UI

Open `kiln.toml` in matching **v28** tools. Use the potion: health rises from 40 to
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
