// 6000 units/second = 100 units per fixed tick. Wall thickness is only 2.
if script_phase()=="update" {
 let events=get_collision_events();let index=0;
 while index<array_length(events) {
  let event=array_get(events,index);let a=array_get(event,0);let b=array_get(event,1);
  if array_get(event,2) {
   if (a=="circle" && b=="wall") || (b=="circle" && a=="wall") {state_set("contact_circle",true);}
   if (a=="capsule" && b=="wall") || (b=="capsule" && a=="wall") {state_set("contact_capsule",true);}
   if (a=="polygon" && b=="wall") || (b=="polygon" && a=="wall") {state_set("contact_polygon",true);}
   if (a=="ordinary" && b=="wall") || (b=="ordinary" && a=="wall") {state_set("contact_ordinary",true);}
  }
  index=index+1;
 }
 let frame=state_get("ticks",0)+1;state_set("ticks",frame);
 let ordinary=get_entity_pos("ordinary");
 if array_get(ordinary,0)>220.0 {
  state_set("ordinary_crossed",true);
  set_entity_vel("ordinary",0.0,0.0);
 }
 if frame>=12 {
  let circle=get_entity_pos("circle");let capsule=get_entity_pos("capsule");let polygon=get_entity_pos("polygon");
  let stopped=array_get(circle,0)>190.0 && array_get(circle,0)<196.0 && array_get(capsule,0)>190.0 && array_get(capsule,0)<196.0 && array_get(polygon,0)>190.0 && array_get(polygon,0)<196.0;
  let contacts=state_get("contact_circle",false) && state_get("contact_capsule",false) && state_get("contact_polygon",false);
  let passed=stopped && contacts && state_get("ordinary_crossed",false) && !state_get("contact_ordinary",false);
  state_set("passed",passed);
  if passed {set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),0.0),1.0),0.0),1.0));}
 }
}
