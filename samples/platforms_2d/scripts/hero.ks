import "settings.ks";
if event_entity()=="checkpoint" {
 if script_phase()=="collision_enter" {state_set("course_enters",state_get("course_enters",0)+1);}
 if script_phase()=="collision_exit" {state_set("course_exits",state_get("course_exits",0)+1);}
}
if script_phase()=="update" {
 let f=state_get("ticks",0)+1;state_set("ticks",f);
 let mode=get_property("mode");let p=get_entity_pos(self_entity());let x=array_get(p,0);let y=array_get(p,1);
 if mode==0 {game_set("listener_counts_ok",state_get("course_enters",0)==1 && state_get("course_exits",0)==1);}
 let axis=0.0;let jump=false;let drop=false;
 if mode==1 {drop=f>=150 && f<175;}
 if mode==2 {jump=f>=5 && f<45;drop=f>=140 && f<165;}
 if mode==3 {axis=get_input_x();drop=get_action("drop");jump=get_action("jump") && !drop;}
 let m=platformer_move(self_entity(),axis,jump,platform_settings(drop));
 if m!=false {
  let support=dict_get(m,"support_entity","");let grounded=dict_get(m,"grounded",false);
  if mode==0 && f>90 && x>65.0 && support=="transport" && dict_get(m,"carry_dx",0.0)>0.1 {game_set("horizontal_carried",true);}
  if mode==1 {
   if f>90 && f<150 && y>62.0 && support=="lift" && dict_get(m,"carry_dy",0.0)>0.1 {game_set("lift_carried",true);}
   if f>200 && y<35.0 && grounded && support=="" {game_set("lift_dropped",true);}
  }
  if mode==2 {
   if f>50 && f<140 && y>90.0 && grounded {game_set("one_way_landed",true);}
   if f>190 && y<35.0 && grounded {game_set("shelf_dropped",true);}
  }
  state_set("motion",m);
 }
}
