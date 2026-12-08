# Fast sensor crossings

Use matching **v25** editor/player/CLI and physics-enabled browser SDK. Open
[`samples/swept_sensors_2d`](../samples/swept_sensors_2d/README.md) and Play. Three
fast bodies pass through a thin sensor and receive ordered enter/exit callbacks;
a masked probe and a shielded probe demonstrate excluded crossings. The live
marker is green only while the query/callback counts and ordering remain correct.

## Authoring and scripts

Create a Physics body and enable **Sensor / trigger** on its collider. Set Collider
Layer/Mask so the intended actors can interact. Sensors remain nonblocking.
Use the existing [Full CCD control](CONTINUOUS_COLLISION_2D.md) for fast dynamic
projectiles against moving targets; fixed-geometry sweeps are automatic.

```text
if script_phase()=="collision_enter" {
 if event_entity()=="checkpoint" {state_set("inside_checkpoint",true);}
}
if script_phase()=="collision_exit" {
 if event_entity()=="checkpoint" {state_set("inside_checkpoint",false);}
}
```

When a dynamic body crosses a sensor entirely within one fixed 1/60-second tick,
both the actor and sensor receive enter then exit before their Update callback.
The root script's `get_collision_events()` returns the same pair of transitions
in that tick. An ordinary overlap retains its usual single enter and later exit.
If an earlier overlap is ending before a new crossing, its exit remains first.

Reports use sorted stable source IDs. Multiple collider hits for the same entity
pair are deduplicated. Different entity pairs are ordered by source ID, without
promising geometric hit-time order across different sensors. Reports are scoped
to the solver's actual swept path: masks apply and a solid obstruction prevents
events for a sensor beyond the impact.

## Saving and limits

The transient collector is cleared each physics step and consumed during ECS sync.
After a completed crossing, game saves retain user script counters/state. Loading
that save does not replay the delivered crossing. Source stops between enter and
exit resume the existing callback queue without advancing physics again.

Use F5 to save and F9 to load in Editor Play. The example's live marker and saved
query/attachment counts verify continuation. Stop/Save preserves authored data.
This is completed-crossing continuation evidence; it does not serialize Rapier's
contact/warm-start caches or close general dynamic solver save acceptance.
For a save taken while an ordinary overlap is still active, v25 also retains
[delivered contact-pair history](CONTACT_SAVE_2D.md), preventing a repeated enter.

Swept triggers follow the [CCD target tiers](CONTINUOUS_COLLISION_2D.md): dynamic
bodies against fixed sensors, plus permitted moving targets with Full CCD. Two
full-CCD dynamic bodies do not sweep one another. Teleports and the separate
kinematic character mover do not infer a sensor path. Broad course/hardware and
performance acceptance remains open.

```sh
cargo test --locked -p kiln-runtime --features physics --test swept_sensors --test swept_sensor_course
python3 tests/native/swept_sensors_smoke.py
python3 tests/exports/run_scenarios.py --backend native --case swept_sensors_2d
python3 tests/exports/run_scenarios.py --backend browser --case swept_sensors_2d
```

See [checkpoint evidence](evidence/A08_SWEPT_SENSORS.md) for executed checks.
