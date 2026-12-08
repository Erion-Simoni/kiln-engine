// Platformer controller: left/right or A/D move; Up/W or the jump action jumps.
// Down/S or the drop action drops through the configured one-way layers.
// Tune Platformer Controller in the Inspector. Use a solid Kinematic collider.
if script_phase() == "update" {
    let config = dict_new();
    config = dict_set(config, "speed", get_property("speed"));
    config = dict_set(config, "jump_speed", get_property("jump_speed"));
    config = dict_set(config, "gravity", get_property("gravity"));
    config = dict_set(config, "max_fall_speed", get_property("max_fall_speed"));
    config = dict_set(config, "coyote_time", get_property("coyote_time"));
    config = dict_set(config, "jump_buffer", get_property("jump_buffer"));
    config = dict_set(config, "jump_cut", get_property("jump_cut"));
    config = dict_set(config, "slope_degrees", get_property("slope_degrees"));
    config = dict_set(config, "step_height", get_property("step_height"));
    config = dict_set(config, "snap_distance", get_property("snap_distance"));
    config = dict_set(config, "one_way_mask", get_property("one_way_mask"));
    config = dict_set(config, "carry_platforms", get_property("carry_platforms") > 0.5);
    let drop = get_input_y() < -0.5 || get_action("drop");
    config = dict_set(config, "ignore_one_way", drop);
    let jump = (get_input_y() > 0.5 || get_action("jump")) && !drop;
    platformer_move(self_entity(), get_input_x(), jump, config);
}
