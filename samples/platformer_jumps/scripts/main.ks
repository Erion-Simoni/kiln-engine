if script_phase()=="update" {
 let variable=game_get("held_peak",0.0)>game_get("cut_peak",0.0)+8.0;
 let edges=game_get("held_jumps",0)==1 && game_get("cut_jumps",0)==1;
 let passed=get_frame_count()>180 && game_get("coyote_ok",false) && game_get("buffer_ok",false) && variable && edges;
 state_set("passed",passed);state_set("variable_jump_ok",variable);state_set("held_edge_ok",edges);
 let red=1.0;let green=0.0;if passed {red=0.0;green=1.0;}
 set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),red),green),0.0),1.0));
}
