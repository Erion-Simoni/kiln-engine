if script_phase()=="collision_enter" {
 if state_get("inside",false) {state_set("bad_order",true);}
 state_set("inside",true);state_set("enters",state_get("enters",0)+1);
 if get_property("mover")>0.5 {set_entity_vel(self_entity(),0.0,0.0);}
}
if script_phase()=="collision_exit" {
 if !state_get("inside",false) {state_set("bad_order",true);}
 state_set("inside",false);state_set("exits",state_get("exits",0)+1);
}
if script_phase()=="update" {
 if get_property("mover")>0.5 {
  if get_input_x()>0.5 {state_set("leaving",true);}
  if state_get("leaving",false) {
   let p=get_entity_pos(self_entity());
   if array_get(p,0)<260.0 {set_entity_vel(self_entity(),get_property("departure_speed"),0.0);}
   else {set_entity_vel(self_entity(),0.0,0.0);}
  }
 }
 let enters=state_get("enters",0);let exits=state_get("exits",0);
 let ok=enters==1 && exits<=1 && !state_get("bad_order",false) && state_get("inside",false)==(exits==0);
 game_set(self_entity(),ok);
}
