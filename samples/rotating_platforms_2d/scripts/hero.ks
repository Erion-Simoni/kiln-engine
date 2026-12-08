import "settings.ks";
if script_phase()=="update" {
 let f=state_get("ticks",0)+1;state_set("ticks",f);
 let mode=get_property("mode");let axis=0.0;let jump=false;
 if mode==1 {jump=f>=60 && f<85;}
 if mode==2 {axis=get_input_x();jump=get_action("jump");}
 let m=platformer_move(self_entity(),axis,jump,platformer_settings());
 if m!=false {
  let p=get_entity_pos(self_entity());let y=array_get(p,1);
  if mode==0 && f>60 && y>99.0 && dict_get(m,"support_entity","")=="rotor" && dict_get(m,"carry_dy",0.0)>0.01 {game_set("angular_carried",true);}
  if mode==1 {
   if dict_get(m,"jumped",false) && dict_get(m,"carry_dy",0.0)<0.0 {game_set("angular_jumped",true);}
   if f>60 && f<85 && !dict_get(m,"grounded",false) && dict_get(m,"support_entity","")=="" && dict_get(m,"carry_dx",0.0)==0.0 && dict_get(m,"carry_dy",0.0)==0.0 {game_set("angular_detached",true);}
  }
  state_set("motion",m);
 }
}
