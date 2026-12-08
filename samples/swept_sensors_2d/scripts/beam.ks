if script_phase()=="collision_enter" {
 let id=event_entity();
 if id=="circle" || id=="capsule" || id=="polygon" {
  if state_get(id,false) {state_set("bad_order",true);}
  state_set(id,true);state_set("enters",state_get("enters",0)+1);
 } else {state_set("unexpected",true);}
}
if script_phase()=="collision_exit" {
 let id=event_entity();
 if id=="circle" || id=="capsule" || id=="polygon" {
  if !state_get(id,false) {state_set("bad_order",true);}
  state_set(id,false);state_set("exits",state_get("exits",0)+1);
 } else {state_set("unexpected",true);}
}
if script_phase()=="update" {
 game_set("beam_passed",state_get("enters",0)==3 && state_get("exits",0)==3 && !state_get("bad_order",false) && !state_get("unexpected",false));
}
