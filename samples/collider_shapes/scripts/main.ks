if script_phase()=="update" {
 let capsule=raycast_query(40.0,120.0,1.0,0.0,100.0,1);
 let polygon=raycast_query(240.0,180.0,0.0,-1.0,100.0,2);
 let capsule_corner=overlap_circle(87.5,139.5,0.25,1);
 let polygon_corner=overlap_circle(257.0,140.0,0.25,2);
 let capsule_inside=overlap_circle(80.0,120.0,0.25,1);
 let polygon_inside=overlap_circle(240.0,120.0,0.25,2);
 let capsule_ok=false;let polygon_ok=false;
 if capsule!=false {
  capsule_ok=array_get(capsule,0)=="capsule" && array_get(capsule,1)>31.9 && array_get(capsule,1)<32.1;
 }
 if polygon!=false {
  polygon_ok=array_get(polygon,0)=="polygon" && array_get(polygon,1)>35.9 && array_get(polygon,1)<36.1;
 }
 state_set("capsule_ok",capsule_ok);state_set("polygon_ok",polygon_ok);
 let corners_ok=array_length(capsule_corner)==0 && array_length(polygon_corner)==0;
 let interiors_ok=array_length(capsule_inside)==1 && array_length(polygon_inside)==1;
 state_set("corners_ok",corners_ok);state_set("interiors_ok",interiors_ok);
 let pos=get_entity_pos("falling");let y=array_get(pos,1);
 let settled=y>41.0 && y<43.0;
 state_set("settled",settled);
 let passed=get_frame_count()>180 && capsule_ok && polygon_ok && corners_ok && interiors_ok && settled;
 state_set("passed",passed);
 if passed {
  set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),0.0),1.0),0.0),1.0));
 }else{
  set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),1.0),0.0),0.0),1.0));
 }
}
