# Moving and one-way character platforms

Open `kiln.toml` in matching **v25** tools. Play shows horizontal carrying, an
upward lift followed by a drop, and a jump through a shelf followed by landing and
drop-through. The upper probe also climbs a stair/slope, the orange rider enters
a checkpoint removed while inside, and a limited motorized slider moves. The
marker is blue inside the checkpoint and green only after all probes pass.

The yellow character is yours: arrows move, **Space** jumps and **Down** drops
through the shelf. Hold Space long enough to rise above the shelf, then land on
top. Hold Down until your feet pass below it. The solid floor remains blocking.

Author supports with existing Kinematic Physics velocity/transform controls.
Translating supports carry riders through collision checks; the
`rotating_platforms_2d` example adds bounded angular carrying on solid supports.
Rotating one-way surfaces remain excluded from angular carrying. One-way platforms here use
Layer `4`; actors use Layer `1`, Mask `6` (orange rider `14`), and `one_way_mask=4`. Floor uses Layer
`2`. This is a character-query policy; raycasts, overlaps and dynamic-body contacts
retain their usual geometry behavior.

Select a character to edit the **Platformer Controller** settings, then Apply
Controller and Save. The carrying checkbox stores `carry_platforms=1` when enabled;
the custom property `mode=3` enables player input. The settings script turns the numeric
carry property into a boolean and passes Down as `ignore_one_way`. Initial support,
jump detachment and saved support IDs are handled by the platformer helper.

F5/F9 while the marker is blue must retain one enter followed by one removal exit.
The slider's joint motor speed is `12`, with enabled limits `0..30`; setting speed
to zero prevents green proof. See [combined course](../../docs/PHYSICS_COURSE_2D.md)
for layers, authoring and checks. One-way top planes target horizontal platforms.
Crushing/damage, arbitrary spinning and full A08 hardware/course acceptance remain open.
