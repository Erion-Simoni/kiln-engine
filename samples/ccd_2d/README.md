# Continuous collision detection

Open `kiln.toml` in matching **v23** tools and Play. Green, blue and purple
projectiles use full CCD and stop at the thin moving barrier. The orange comparison
has full CCD off and crosses the barrier before stopping. The marker turns green only after all three
solid contacts and the ordinary crossing are observed.

The speed is 6000 world units/second: 100 units per fixed 1/60-second tick, versus
a two-unit barrier. Select a projectile, find **Physics → Full CCD (moving bodies)**,
change the checkbox and Save. Stop/Play restarts the course. Disabling full CCD
for one of the first three projectiles deliberately keeps the proof marker red.

Existing manifests with no `ccd_enabled` field retain CCD enabled. Use CCD for
fast dynamic solid bodies against moving targets. Fixed geometry is swept even
when the flag is false. Two full-CCD dynamic bodies do not sweep each other; use
false for ordinary dynamic targets. The v23 sensor bridge also reports fast trigger crossings. Teleports do not
infer that path; the character controller retains its separate collision-cast policy.
