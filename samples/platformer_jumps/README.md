# Platformer jump assistance

Open `kiln.toml` in current matching **v22** tools. Play runs four automatic demonstrations:
blue jumps after leaving a ledge (coyote time), purple buffers a released tap before
landing, and orange/pink compare held and released jump height. The proof marker
turns green only after those checks, including one jump per held input.

The yellow character is yours: **Left/Right arrows** move; **Space** jumps. Hold
Space for a higher jump, release early for a shorter one. A late ledge press and
a press just before landing have configurable grace windows. Holding Space after
landing cannot start another jump; release and press again.

Select a character and edit **Platformer Controller** in the Inspector, then Apply
Controller and Save. The saved properties `speed`,
`jump_speed`, `gravity`, `max_fall_speed`, `coyote_time`, `jump_buffer`, `jump_cut`,
`slope_degrees`, `step_height` and `snap_distance` feed the reusable controller.
`mode=4` enables player input; other modes drive the automatic proof cases.

Use `scripts/settings.ks` and a simple Update call to `platformer_move` in your
own project. Keep the body solid/Kinematic with one movement owner. Controller
timers, vertical speed and input edge persist through normal game saves; call
`platformer_reset` after an explicit teleport/ownership change.

See `samples/platforms_2d` for translating supports and one-way collision. The
controller starter action can attach manual input to your own solid Kinematic body.
Full A08 course/save-load/hardware acceptance remains open.
