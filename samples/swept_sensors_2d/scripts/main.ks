if script_phase()=="update" {
 let frame=state_get("ticks",0)+1;state_set("ticks",frame);
 let events=get_collision_events();let index=0;
 while index<array_length(events) {
  let event=array_get(events,index);
  if array_get(event,0)=="beam" || array_get(event,1)=="beam" {
   if array_get(event,2) {state_set("query_enters",state_get("query_enters",0)+1);}
   else {state_set("query_exits",state_get("query_exits",0)+1);}
  }
  index=index+1;
 }
 if frame>=12 {
  let probes=game_get("circle",false) && game_get("capsule",false) && game_get("polygon",false) && game_get("masked",false) && game_get("blocked",false) && game_get("beam_passed",false);
  let passed=probes && state_get("query_enters",0)==3 && state_get("query_exits",0)==3;
  state_set("passed",passed);
  let r=1.0;let g=0.0;if passed {r=0.0;g=1.0;}
  set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),r),g),0.0),1.0));
 }
}
