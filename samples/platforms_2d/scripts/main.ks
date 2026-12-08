if script_phase()=="update" {
 let transport=get_entity_pos("transport");let tx=array_get(transport,0);
 if tx>130.0 {set_entity_vel("transport",-12.0,0.0);}
 if tx<50.0 {set_entity_vel("transport",12.0,0.0);}
 let lift=get_entity_pos("lift");let ly=array_get(lift,1);
 if ly>100.0 {set_entity_vel("lift",0.0,-8.0);}
 if ly<40.0 {set_entity_vel("lift",0.0,8.0);}
 let events=get_collision_events();let index=0;
 while index<array_length(events) {
  let event=array_get(events,index);
  if array_get(event,0)=="checkpoint" && array_get(event,1)=="rider" {
   if array_get(event,2) {state_set("course_enters",state_get("course_enters",0)+1);}
   else {state_set("course_exits",state_get("course_exits",0)+1);}
  }
  index=index+1;
 }
 let checkpoint=get_entity_pos("checkpoint");
 if checkpoint!=false {
  let hits=overlap_circle(80.0,94.0,12.0,8);
  if array_length(hits)==1 && array_get(hits,0)=="checkpoint" {game_set("sensor_query",true);}
  if get_frame_count()>=200 {despawn_entity("checkpoint");}
 } else {
  if array_length(overlap_circle(80.0,94.0,12.0,8))==0 {game_set("removed_query",true);}
 }
 let floor=raycast_query(20.0,50.0,0.0,-1.0,60.0,2);
 if floor!=false && array_get(floor,0)=="floor" {game_set("floor_query",true);}
 let probe=get_entity_pos("stepper");let px=array_get(probe,0);let py=array_get(probe,1);
 let dx=0.5;if px>225.0 {dx=0.0;}
 let motion=move_character("stepper",dx,-0.2,45.0,6.0,1.0);
 if motion!=false && array_get(motion,0) {
  if px>172.0 && px<180.0 && py>151.0 {game_set("stair_climbed",true);}
  if px>202.0 && px<214.0 && py>154.0 {game_set("slope_climbed",true);}
 }
 let gate=get_entity_pos("gate");let gx=array_get(gate,0);let gy=array_get(gate,1);
 if gx>44.0 && gx<50.5 && gy>169.9 && gy<170.1 {game_set("joint_moved",true);}
 let course=game_get("stair_climbed",false) && game_get("slope_climbed",false) && game_get("joint_moved",false) && game_get("sensor_query",false) && game_get("removed_query",false) && game_get("floor_query",false) && game_get("listener_counts_ok",false) && state_get("course_enters",0)==1 && state_get("course_exits",0)==1 && checkpoint==false && gx>=19.9 && gx<=50.5;
 state_set("course_passed",course);
 let passed=course && get_frame_count()>240 && game_get("horizontal_carried",false) && game_get("lift_carried",false) && game_get("lift_dropped",false) && game_get("one_way_landed",false) && game_get("shelf_dropped",false);
 state_set("passed",passed);let red=1.0;let green=0.0;let blue=0.0;
 if state_get("course_enters",0)==1 && state_get("course_exits",0)==0 {red=0.0;blue=1.0;}
 if passed {red=0.0;green=1.0;blue=0.0;}
 set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),red),green),blue),1.0));
}
