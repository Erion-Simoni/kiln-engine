# Moving and one-way character platforms

Use matching **v25** editor, player, CLI and physics-enabled browser SDK. Open
[the saved example](../samples/platforms_2d/README.md) or portable editor example
`examples/platforms_2d/kiln.toml`. It demonstrates horizontal carrying, an upward
lift, jumping through a shelf, landing and dropping back to the solid floor.
The yellow character uses arrows, Space and Down; automatic actors drive the
proof marker. These features extend [Platformer Jumps](PLATFORMER_JUMPS_2D.md).

The example also includes a stair/slope probe, trigger removal with listener/query
counts and a limited motorized slider. See the [combined course](PHYSICS_COURSE_2D.md).
Its orange rider adds trigger bit 8 to the ordinary Mask 6, producing Mask 14.

## Authoring supports and layers

Give a support a solid Physics collider and **Kinematic** body. Use existing
Inspector velocity controls for translation, or script its fixed-tick motion.
Keep the rider solid/Kinematic and give it one movement owner. The helper measures
actual translation around each physics step, rather than assuming the requested
velocity was achieved. It reacquires initial support and retains stable support
IDs through game saves. A jump receives the current tick's support translation,
then detaches for later ticks. Explicit drop-through detaches immediately.

One-way behavior is a character-query policy selected by membership bits:

| Object | Collider Layer | Collider Mask | Controller setting |
| --- | --- | --- | --- |
| Character | 1 | 6 | `one_way_mask=4` |
| Ordinary solid floor/support | 2 | 1 | Ordinary geometry |
| One-way shelf/lift | 4 | 1 | Character treats its upper plane as one-way |

Layer/Mask controls are existing saved Physics fields. `one_way_mask` does not
override either collision mask: both ordinary group tests must still permit the
pair. Matching surfaces permit upward passage and block descent when the rider's
feet start above the upper world bound. Use horizontal platforms for this policy;
the shape cast still uses real collider geometry. Rotated/irregular one-way
surfaces are outside this checkpoint's intended authoring contract.

The default all-bits Layer also matches the bitset. Assign ordinary solids an
explicit non-one-way Layer when enabling this policy in an existing scene.

Raycasts, overlap queries, collision events and dynamic-body contacts retain their
ordinary geometric behavior. One-way passability applies to the platformer helper
and Rust character queries configured with the same options. The existing six-
argument `move_character` script API keeps ordinary solid behavior by default.

## Controller configuration and results

The existing `platformer_move` config accepts three additional settings:

| Setting | Default | Meaning |
| --- | --- | --- |
| `one_way_mask` | 0 | Integer membership bitset in 0..65535; zero treats everything as ordinary geometry |
| `ignore_one_way` | false | Boolean: ignore matching surfaces while dropping through |
| `carry_platforms` | true | Boolean: follow translating Kinematic supports |

```text
let dropping=get_action("drop");
let config=dict_new();
config=dict_set(config,"one_way_mask",4);
config=dict_set(config,"ignore_one_way",dropping);
let motion=platformer_move(self_entity(),get_input_x(),
 get_action("jump") && !dropping,config);
```

Bind `drop` to ArrowDown in the action map. Hold it until the feet pass below the
platform; releasing while already below cannot snap the character back onto it.
Ordinary solid floors stay blocking. The sample reads mask/carry settings from
saved numeric Script properties and converts the carry switch to boolean.

Results retain all jump/movement fields and add `support_entity` (current
translating Kinematic support, or empty), `carry_dx` and `carry_dy` (actual
collision-constrained carry). A support may be stationary or carrying may be
disabled while its ID is still reported. Static ground produces an empty support
ID. Jumping/losing support clears the attachment.

## Obstruction, timing and saving

Carry is swept against the environment before input movement. A horizontal wall
clips the rider while usable platform ground remains. Vertical compression
detaches the rider and ignores that support until separation, preventing it from
teleporting the character through a ceiling. The support continues its authored
motion; this policy does not stop platforms or implement crushing/damage.
v24 adds [bounded angular carrying on solid supports](ROTATING_PLATFORMS_2D.md).
Rotating one-way surfaces remain excluded from angular carrying.

Queries use the completed fixed 1/60 physics snapshot. Transform/tween targets
enter physics on the next fixed tick under the existing ownership contract.
Support removal, masks, sensors and duplicate IDs are revalidated. No solver
handle is serialized. Pose and controller state still commit together only after
successful callbacks and unchanged starting poses.

Controller dictionaries now use private state version 2 for support/ignored-support
IDs. Version 1 remains accepted: the helper retains jump velocity/timers/edges and
reacquires support on its next Update. The existing game-save format is unchanged.
The tested translating-support profile resumes with exactly matching future
positions after normal JSON save/restart and version-1 migration. General dynamic
physics determinism and older deferred save issues remain separate acceptance work.

```sh
cargo test -p kiln-runtime --features physics --test moving_platforms --locked
python3 tests/native/platforms_2d_smoke.py
python3 tests/exports/run_scenarios.py --backend native --case platforms_2d
python3 tests/exports/run_scenarios.py --backend browser --case platforms_2d
```

See [executed evidence](evidence/A08_MOVING_PLATFORMS.md) and
[controller Inspector/starter authoring](PLATFORMER_AUTHORING_2D.md). A08 remains
PARTIAL: complete obstacle-course/general dynamic save-load/hardware acceptance,
arbitrary spinning motion and crushing/damage behavior remain open.
