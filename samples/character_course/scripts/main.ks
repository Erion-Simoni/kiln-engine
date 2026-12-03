if script_phase()=="update" {
 let p=get_entity_pos("actor");let x=array_get(p,0);let y=array_get(p,1);
 if x>80.0 && x<100.0 && y>43.0 {state_set("stairs",true);}
 if x>160.0 && y>52.0 {state_set("ramp",true);}
 let m=move_character("actor",1.5,-0.25,40.0,12.0,2.0);
 if m!=false {
  state_set("grounded",array_get(m,0));state_set("right_wall",array_get(m,2));
  let end=x>245.0 && x<246.1 && y>64.0 && y<65.0;
  let passed=end && array_get(m,0) && array_get(m,2) && state_get("stairs",false) && state_get("ramp",false);
  state_set("passed",passed);
  if passed {
   set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),0.0),1.0),0.0),1.0));
  }
 }
}
