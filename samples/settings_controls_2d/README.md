# Saved settings controls

Open `kiln.toml` in matching **v26** tools. Set Move speed to **90**, toggle
**Blue hero**, then choose **Play**. The marker turns green and arrows move the
blue hero at the selected speed. Escape reopens settings.

Drag/tap the controls or use Left/Right and Home/End on the slider, Up/Down or Tab
to navigate, and Enter/Space to toggle/activate. The settings screen captures
gameplay input while the world continues ticking. F5 saves and F9 restores values
without restarting the script controller. A fresh game reads independent player
preferences. Runtime changes leave the authored document unchanged.

In UI Designer, slider range/step/value edits require Apply Slider. Cancel
preserves the document; one Undo UI reverses the complete applied edit.
See `docs/UI_CONTROLS_2D.md` in the source repository for contracts and limitations.
