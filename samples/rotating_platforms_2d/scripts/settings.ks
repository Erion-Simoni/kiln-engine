fn platformer_settings() {
 let cfg=dict_new();
 cfg=dict_set(cfg,"speed",get_property("speed"));
 cfg=dict_set(cfg,"jump_speed",get_property("jump_speed"));
 cfg=dict_set(cfg,"gravity",get_property("gravity"));
 cfg=dict_set(cfg,"max_fall_speed",get_property("max_fall_speed"));
 cfg=dict_set(cfg,"coyote_time",get_property("coyote_time"));
 cfg=dict_set(cfg,"jump_buffer",get_property("jump_buffer"));
 cfg=dict_set(cfg,"jump_cut",get_property("jump_cut"));
 cfg=dict_set(cfg,"slope_degrees",get_property("slope_degrees"));
 cfg=dict_set(cfg,"step_height",get_property("step_height"));
 cfg=dict_set(cfg,"snap_distance",get_property("snap_distance"));
 cfg=dict_set(cfg,"one_way_mask",get_property("one_way_mask"));
 cfg=dict_set(cfg,"carry_platforms",get_property("carry_platforms")>0.5);
 return cfg;
}
