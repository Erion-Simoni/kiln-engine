if script_phase()=="start" {
 state_set("starts",state_get("starts",0)+1);
 if !ui_set_value("speed",setting_get("control_speed",40.0)) {ui_set_value("speed",40.0);}
 if !ui_set_value("tint",setting_get("control_tint",false)) {ui_set_value("tint",false);}
 game_set("speed",ui_get_value("speed"));game_set("tint",ui_get_value("tint"));
}
if script_phase()=="ui_event" {
 let widget=ui_event_widget();
 if widget=="speed" || widget=="tint" {
  let value=ui_event_value();
  game_set(widget,value);
  if widget=="speed" {state_set("speed_events",state_get("speed_events",0)+1);setting_set("control_speed",value);}
  else {state_set("tint_events",state_get("tint_events",0)+1);setting_set("control_tint",value);}
 }
 if ui_event_name()=="play" {ui_show_screen("hud");}
}
if script_phase()=="update" {ui_set_text("speed_value",ui_get_value("speed"));}
