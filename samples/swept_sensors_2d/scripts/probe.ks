if script_phase()=="collision_enter" && event_entity()=="beam" {
 if state_get("inside",false) {state_set("bad_order",true);}
 state_set("inside",true);
 state_set("enters",state_get("enters",0)+1);
}
if script_phase()=="collision_exit" && event_entity()=="beam" {
 if !state_get("inside",false) {state_set("bad_order",true);}
 state_set("inside",false);
 state_set("exits",state_get("exits",0)+1);
}
if script_phase()=="update" {
 let p=get_entity_pos(self_entity());let x=array_get(p,0);
 if x>220.0 {set_entity_vel(self_entity(),0.0,0.0);}
 let enters=state_get("enters",0);let exits=state_get("exits",0);let mode=get_property("mode");
 let passed=false;
 if mode==0 {passed=x>220.0 && enters==1 && exits==1 && !state_get("inside",false) && !state_get("bad_order",false);}
 if mode==1 {passed=x>220.0 && enters==0 && exits==0;}
 if mode==2 {passed=x>110.0 && x<120.0 && enters==0 && exits==0;}
 game_set(self_entity(),passed);
}
