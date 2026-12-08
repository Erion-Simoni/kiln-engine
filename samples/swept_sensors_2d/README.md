# Fast sensor crossings

Open `kiln.toml` in matching **v24** tools and Play. Three probes cross the thin
blue sensor at 6000 units/second, travelling 100 units per fixed tick. Each gets
one `collision_enter` followed by one `collision_exit`, even though it never
overlaps the sensor at a tick boundary. The sensor receives both callbacks too.

The yellow probe is excluded by its collision mask. The red probe is stopped by
a solid shield before reaching the sensor. Neither should trigger it. The marker
turns green only when the root query and all callback ordering/count probes pass.

Select the sensor to change its existing Sensor and Layer/Mask controls; use
Stop/Play to rerun. Swept reports follow dynamic-body CCD rules. Teleports and the
separate kinematic character mover do not infer a sensor crossing path.
