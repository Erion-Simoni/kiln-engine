if script_phase()=="update" {
 state_set("ticks",state_get("ticks",0)+1);
 let fire=get_action("fire");state_set("fire",fire);state_set("axis",get_input_x());
 if fire {
  state_set("fires",state_get("fires",0)+1);
  let p=get_entity_pos("hero");let x=array_get(p,0)+60.0*get_delta_time();if x>280.0 {x=280.0;}
  set_entity_pos("hero",x,100.0);
 }
 let r=1.0;let g=0.0;if state_get("fires",0)>0 {r=0.0;g=1.0;}
 set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),r),g),0.0),1.0));
}
