# Saved inventory and dialogue UI

Open `kiln.toml` in matching **v31** tools. Use the potion: health rises from 40 to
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

From the HUD, Browse items opens a twenty-choice scrolling catalogue. Wheel/swipe
browses without selecting. Up/Down, Home/End and PageUp/PageDown select enabled
items; the locked key is skipped. Select the final relic and Inspect to record
it, then Back to game. F5/F9 preserves selection and first visible row separately.
UI Designer's List Properties stages viewport and choices in one Apply/Cancel.
See `docs/UI_LISTS_2D.md`; arbitrary nested scroll containers remain open.

Inventory cards on the HUD opens a general Scroll viewport containing six image/
label/button Panels. Wheel browses without selecting, Tab reveals off-screen
buttons, and vertical swipes cancel a pending button click. Inspection updates
saved game data; Back to top uses a script fraction setter. F5/F9 preserves
position and focus independently. See `docs/UI_SCROLL_CONTAINERS_2D.md`.
