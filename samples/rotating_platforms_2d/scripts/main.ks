if script_phase()=="update" {
 let f=state_get("ticks",0)+1;state_set("ticks",f);
 if f>=130 && game_get("angular_carried",false) && game_get("angular_jumped",false) && game_get("angular_detached",false) {
  state_set("passed",true);
  set_entity_component("ready","sprite_color",array_push(array_push(array_push(array_push(array_new(),0.0),1.0),0.0),1.0));
 }
}
