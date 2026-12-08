# Combined 2D physics course

Open [`samples/platforms_2d/kiln.toml`](../samples/platforms_2d/README.md) with
matching **v25** tools and physics-enabled browser SDK. This extends the existing
platform example; its input, controller settings and original probes remain.

The yellow character uses arrows, **Space** to jump and **Down** to drop through
the shelf. Automatic actors demonstrate horizontal carrying, a one-way lift,
upward passage, landing and dropping to the floor. The upper red capsule climbs
a four-unit stair and a walkable slope using the same collision queries.

The orange rider enters a cyan checkpoint. The marker turns blue during overlap.
At fixed tick 200, the script removes that sensor while the rider is inside.
The rider callback and root query must receive exactly one enter and one exit.
Circle queries find the sensor before removal and nothing afterward; the floor
ray must hit real geometry.

The purple slider has a Prismatic joint: motor speed **12**, maximum force
**10000**, axis angle **0**, enabled limits **0..30**. Its anchor is `(20,170)`;
the gate must move and stay within its constrained world range. Select
**Motorized limited slider** in the Hierarchy to edit its joint in the Inspector.
Zero motor speed prevents the live proof from passing. Edit the draft, then
**Apply Joint** to commit its fields together; **Cancel Joint Edit** discards it.
Project Save leaves a pending draft unpublished. Applied edits support one Undo,
exact Redo and project Save/reopen.

The marker turns green after tick 240 only when every old and new probe passes.
The joint and upper probe use separate collision layers. The orange rider uses
Mask **14** (solid 2, one-way 4, trigger 8); the other actors retain Mask **6**.

Press **F5** while the marker is blue, then **F9**. The course should continue
through one removal exit without repeating enter. Save/load after green retains
completed counts and removal. Stop/Play starts a fresh course. Script changes can
invalidate saved source signatures; use slots made with matching sources.

```sh
cargo test --locked -p kiln-runtime --features physics --test combined_course
python3 tests/native/physics_course_smoke.py
node tests/web/physics_course.cjs target/debug/web-runtime
python3 tests/exports/run_scenarios.py --backend native --case platforms_2d
python3 tests/exports/run_scenarios.py --backend browser --case platforms_2d
```

See [checkpoint evidence](evidence/A08_COMBINED_COURSE.md). Save-continuation
checks use a **0.005-unit** bound for this course's kinematic actors and isolated
contactless slider. They do not establish exact general dynamic continuation,
serialize solver caches, or close physical-device/performance acceptance. Full
A08 acceptance remains open.
