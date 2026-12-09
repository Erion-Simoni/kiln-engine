if script_phase()=="update" {
 state_set("ticks",state_get("ticks",0)+1);state_set("axis",get_input_x());
 let p=get_entity_pos("hero");let x=array_get(p,0)+get_input_x()*60.0*get_delta_time();if x<20.0 {x=20.0;}if x>280.0 {x=280.0;}set_entity_pos("hero",x,100.0);
 let r=1.0;let g=0.0;if game_get("health",0.0)==100.0 && game_get("has_key",false) && game_get("equipped",false) {r=0.0;g=1.0;}
 set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),r),g),0.0),1.0));
 let hr=1.0;let hg=0.5;let hb=0.1;if game_get("equipped",false) {hr=0.0;hg=0.0;hb=1.0;}
 set_entity_component("hero","sprite_color",array_push(array_push(array_push(array_push(array_new(),hr),hg),hb),1.0));
}
