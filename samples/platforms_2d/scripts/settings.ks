fn platform_settings(drop) {
 let c=dict_new();
 c=dict_set(c,"speed",get_property("speed"));
 c=dict_set(c,"jump_speed",get_property("jump_speed"));
 c=dict_set(c,"gravity",get_property("gravity"));
 c=dict_set(c,"max_fall_speed",get_property("max_fall_speed"));
 c=dict_set(c,"coyote_time",get_property("coyote_time"));
 c=dict_set(c,"jump_buffer",get_property("jump_buffer"));
 c=dict_set(c,"jump_cut",get_property("jump_cut"));
 c=dict_set(c,"slope_degrees",get_property("slope_degrees"));
 c=dict_set(c,"step_height",get_property("step_height"));
 c=dict_set(c,"snap_distance",get_property("snap_distance"));
 c=dict_set(c,"one_way_mask",get_property("one_way_mask"));
 c=dict_set(c,"carry_platforms",get_property("carry_platforms")>0.5);
 c=dict_set(c,"ignore_one_way",drop);
 return c;
}
