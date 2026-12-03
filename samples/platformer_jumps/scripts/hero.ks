import "settings.ks";
if script_phase()=="update" {
 let f=state_get("ticks",0)+1;state_set("ticks",f);
 let mode=get_property("mode");let pos=get_entity_pos(self_entity());
 let x=array_get(pos,0);let y=array_get(pos,1);
 let axis=0.0;let held=false;
 let off=state_get("off_at",0);let press=state_get("press_at",0);
 if mode==0 {
  if x<110.0 {axis=1.0;}
  held=off>0 && f>=off+3 && f<off+17;
 }
 if mode==1 {
  if press==0 && f>2 && y<48.0 {press=f;state_set("press_at",press);}
  held=f==press;
 }
 if mode==2 {held=f>=5;}
 if mode==3 {held=f==5;}
 if mode==4 {axis=get_input_x();held=get_action("jump");}
 let m=platformer_move(self_entity(),axis,held,platformer_settings());
 if m!=false {
  let grounded=dict_get(m,"grounded",false);let jumped=dict_get(m,"jumped",false);
  let jumps=state_get("jumps",0);if jumped {jumps=jumps+1;}state_set("jumps",jumps);
  let peak=state_get("peak",y);if y>peak {peak=y;}state_set("peak",peak);
  if mode==0 {
   if off==0 && f>2 && !grounded {state_set("off_at",f);}
   if jumped && off>0 && f>=off+3 && !state_get("grounded",false) {game_set("coyote_ok",true);}
  }
  if mode==1 && jumped && press>0 && f>press && !held {game_set("buffer_ok",true);}
  if mode==2 {game_set("held_peak",peak);game_set("held_jumps",jumps);}
  if mode==3 {game_set("cut_peak",peak);game_set("cut_jumps",jumps);}
  state_set("grounded",grounded);state_set("last_result",m);
 }
}
