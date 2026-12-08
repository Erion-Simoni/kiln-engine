# Moving and one-way character platforms

Open `kiln.toml` in matching **v25** tools. Play shows horizontal carrying, an
upward lift followed by a drop, and a jump through a shelf followed by landing and
drop-through. The marker turns green only after those automatic probes pass.

The yellow character is yours: arrows move, **Space** jumps and **Down** drops
through the shelf. Hold Space long enough to rise above the shelf, then land on
top. Hold Down until your feet pass below it. The solid floor remains blocking.

Author supports with existing Kinematic Physics velocity/transform controls.
Translating supports carry riders through collision checks; the v24
`rotating_platforms_2d` example adds bounded angular carrying on solid supports.
Rotating one-way surfaces remain excluded from angular carrying. One-way platforms here use
Layer `4`; actors use Layer `1`, Mask `6`, and `one_way_mask=4`. Floor uses Layer
`2`. This is a character-query policy; raycasts, overlaps and dynamic-body contacts
retain their usual geometry behavior.

Select a character to edit the **Platformer Controller** settings, then Apply
Controller and Save. The carrying checkbox stores `carry_platforms=1` when enabled;
the custom property `mode=3` enables player input. The settings script turns the numeric
carry property into a boolean and passes Down as `ignore_one_way`. Initial support,
jump detachment and saved support IDs are handled by the platformer helper.

One-way top planes are intended for horizontal platforms. Crushing/damage,
arbitrary spinning and complete A08 hardware/course acceptance remain open.
