# Platformer controller authoring

Use the current v25 editor and physics-enabled native/browser tools. The controller
settings are ordinary saved Script properties; the saved CCD setting requires the
current v25 tools/SDK. The controller authoring UI itself adds no project-format change.

## Create a controller

1. Select a root-scene entity with a Transform. Add a Physics component, choose
   **Kinematic**, choose a collider that fits the character and leave Sensor off.
2. In Character Script, click **+ Create Platformer Controller**. The action requires
   no attached Script. It creates a uniquely named `scripts/platformer.ks` asset and
   attaches it with complete default settings. Existing files are preserved.
3. Use **Platformer Controller** to tune run/jump speed, gravity and fall limit,
   coyote/buffer time, jump-release ratio, slope limit, stairs, ground snap,
   one-way layers and carrying. Hover a label for units and behavior.
4. Press **Apply Controller**, then Save. One Apply is one Undo entry. **Cancel**
   discards pending settings. **Controller Defaults** stages only controller fields;
   custom properties and source paths survive. Apply before Play or Save: pending
   drafts are not published. Selection/project changes and entering Play discard
   the draft. Undo/reload replaces a draft when its saved baseline changes.
5. Play: Left/Right or A/D moves; Up/W or the project's `jump` action jumps.
   Down/S or `drop` drops through configured one-way layers. Space works when bound
   to `jump`. Holding jump does not retrigger it on landing.

Undoing creation detaches the Script while retaining the source asset. Attach Script
can reuse it. Removing/reattaching a script does not delete its files. Existing
custom scripts are never replaced by this action.

## Existing examples and custom scripts

[Moving platforms](../samples/platforms_2d/README.md) and
[platformer jumps](../samples/platformer_jumps/README.md) opt in to the same controls.
Their demonstration `mode` remains a custom property; use `3` and `4`, respectively,
for manual input. Their existing Space bindings remain in effect.

Custom scripts keep the ordinary property editor. To opt in, provide numeric
`__kiln_platformer=1` and all twelve settings listed in
[Platformer Jumps](PLATFORMER_JUMPS_2D.md), including `one_way_mask` and numeric
`carry_platforms` (exactly 0 or 1). The script must read those properties and pass
them to `platformer_move`. The marker enables the Inspector; it does not add
behavior to arbitrary source. The generated starter shows the complete wiring.
Invalid/missing controller settings refuse an authored component edit atomically.

Set One-way layers to an integer membership bitset, such as `4`, and give ordinary
solids a different explicit Collider Layer. Zero means all surfaces remain solid.
See [moving platforms](MOVING_PLATFORMS_2D.md) for mask examples and the horizontal
one-way plane convention. Carrying applies to translating supports and
[bounded solid rotating supports](ROTATING_PLATFORMS_2D.md).

Use one movement owner per body and stationary ancestors. Play, locked entities
and nested-scene restrictions follow the existing authoring rules. Arbitrary spinning,
crushing/damage and complete A08 course/save-load/hardware acceptance remain open.
