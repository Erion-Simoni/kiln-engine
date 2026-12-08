if script_phase()=="update" {
 let events=get_collision_events();let index=0;
 while index<array_length(events) {
  let event=array_get(events,index);
  if array_get(event,2) {state_set("query_enters",state_get("query_enters",0)+1);}
  else {state_set("query_exits",state_get("query_exits",0)+1);}
  index=index+1;
 }
 let passed=game_get("hero",false) && game_get("zone",false) && state_get("query_enters",0)==1 && state_get("query_exits",0)<=1;
 state_set("passed",passed);let r=1.0;let g=0.0;if passed {r=0.0;g=1.0;}
 set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),r),g),0.0),1.0));
}
