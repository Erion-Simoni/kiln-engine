if script_phase()=="update" {
 let transport=get_entity_pos("transport");let tx=array_get(transport,0);
 if tx>130.0 {set_entity_vel("transport",-12.0,0.0);}
 if tx<50.0 {set_entity_vel("transport",12.0,0.0);}
 let lift=get_entity_pos("lift");let ly=array_get(lift,1);
 if ly>100.0 {set_entity_vel("lift",0.0,-8.0);}
 if ly<40.0 {set_entity_vel("lift",0.0,8.0);}
 let passed=get_frame_count()>240 && game_get("horizontal_carried",false) && game_get("lift_carried",false) && game_get("lift_dropped",false) && game_get("one_way_landed",false) && game_get("shelf_dropped",false);
 state_set("passed",passed);let red=1.0;let green=0.0;if passed {red=0.0;green=1.0;}
 set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),red),green),0.0),1.0));
}
