# Platformer jump assistance

Use current matching **v25** editor, player, CLI and physics-enabled browser SDK. Open
[the saved example](../samples/platformer_jumps/README.md) or the portable editor's
`examples/platformer_jumps/kiln.toml`. Four automatic characters prove coyote time,
buffering, variable jump height and held-input behavior; the yellow character uses
Left/Right arrows and Space. The marker turns green after the actual probes pass.

## Authoring

Keep the character's Physics body **Kinematic** and its collider solid. Give each
body one movement owner, with stationary ancestors. The controller uses the
[existing character geometry](CHARACTER_MOVEMENT_2D.md), including collision masks,
slopes, stairs, snap and wall/ceiling checks. It owns position and vertical speed;
avoid competing velocity, transform or tween writers.

Call once from an Update script:

```text
if script_phase()=="update" {
 let config=dict_new();
 config=dict_set(config,"jump_buffer",0.12);
 let motion=platformer_move(self_entity(),get_input_x(),get_action("jump"),config);
 if motion!=false {
  state_set("grounded",dict_get(motion,"grounded",false));
 }
}
```

An empty dictionary uses defaults. In the sample, `scripts/settings.ks` reads saved
Script properties through the dedicated **Platformer Controller** Inspector controls.
Its demonstration `mode=4` enables manual input. Use
[Create Platformer Controller](PLATFORMER_AUTHORING_2D.md) to attach a complete
starter to your own Kinematic character, or copy the helper for custom source.
Bind the `jump` action to Space in the project's action map.

| Setting | Default | Accepted range / units |
| --- | --- | --- |
| `speed` | 120 | 0..10000 world units/second |
| `jump_speed` | 220 | 0..10000 world units/second; zero disables jumping |
| `gravity` | 700 | 0..100000 world units/second squared |
| `max_fall_speed` | 500 | 0..10000 world units/second downward |
| `coyote_time` | 0.10 | 0..1 seconds after leaving ground |
| `jump_buffer` | 0.12 | 0..1 seconds retaining an airborne press |
| `jump_cut` | 0.50 | 0..1 remaining upward-speed ratio on release |
| `slope_degrees` | 45 | 0..89 degrees from horizontal |
| `step_height` | 0 | 0..100000 world units; zero disables stairs |
| `snap_distance` | 1 | 0..100000 world units; zero disables snap |
| `one_way_mask` | 0 | Integer membership bitset in 0..65535 |
| `ignore_one_way` | false | Boolean: request drop-through of matching platforms |
| `carry_platforms` | true | Boolean: follow translating Kinematic supports |

Numeric settings must be finite; carry/drop switches must be boolean. Unknown names and invalid values abort the
callback before movement commits. Axis must be a number in -1..1 and jump input
must be boolean. Unsupported/unready/ambiguous bodies, disabled physics,
non-Update callbacks and duplicate movement requests return `false` without
advancing controller state. Scene-root Update scripts are supported too.

## Jump and result behavior

A press edge starts one jump from ground or unconsumed coyote grace. Holding input
through landing cannot jump again. A buffered edge fires on the first Update after
landing; if it was released before landing, launch uses the jump-cut ratio. Zero
grace windows retain immediate grounded presses. Setting a window to zero also
discards previously stored grace. This controller does not provide double jumps.

Releasing while ascending cuts speed once. A ceiling cancels ascent; a landing
clears downward speed. Gravity obeys the downward speed cap. Timing advances on
the shared fixed 1/60 tick, independently of render cadence and paused wall time.

The returned dictionary contains `grounded`, `wall_left`, `wall_right`, `ceiling`,
`sliding`, actual world `dx`/`dy`, `jumped`, `velocity_y`, `coyote_remaining` and
`buffer_remaining`. Use it for animation, sounds and debugging. Grounding includes
the geometry solver's small contact gap. Flags describe the current request.

After a teleport or movement-owner change, call `platformer_reset(entity)` in that
callback and resume movement on the following Update. Reset clears the caller's
controller memory, including the input edge; it is idempotent and queued. A held
button after an explicit reset is treated as fresh input when movement resumes.

## Saving and verification

Pose and controller memory publish together only after a successful callback and
an unchanged starting pose. Failed/stale callbacks cannot consume a jump or
advance its timers. Existing logical game saves retain vertical speed, ground,
held input edge and both timers. Reserved script-state keys beginning with
`__kiln_platformer:` belong to the controller. Malformed controller dictionaries
refuse save/candidate restore before live state is replaced.

The saved kinematic example has exact tested mid-jump continuation after a tagged
JSON save/restart. This does not close the older general saved-physics divergence
or complete save/load acceptance for arbitrary dynamic scenes.

```sh
cargo test -p kiln-runtime --features physics --test platformer_jumps --locked
python3 tests/native/platformer_jumps_smoke.py
python3 tests/exports/run_scenarios.py --backend native --case platformer_jumps
python3 tests/exports/run_scenarios.py --backend browser --case platformer_jumps
```

See [executed evidence](evidence/A08_PLATFORMER_JUMPS.md). A08 remains PARTIAL:
[translating supports and one-way character platforms](MOVING_PLATFORMS_2D.md) are
now available in v21, with [controller Inspector/starter tools](PLATFORMER_AUTHORING_2D.md).
Complete obstacle-course/save-load and hardware/performance acceptance remain open.
