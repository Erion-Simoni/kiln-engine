if script_phase()=="start" {state_set("starts",state_get("starts",0)+1);}
if script_phase()=="ui_event" {
 if ui_event_name()=="rebind" {input_rebind("fire",0);}
 if ui_event_name()=="reset" {input_reset_bindings("fire");}
 if ui_event_name()=="cancel" {input_rebind_cancel();}
 if ui_event_name()=="play" {ui_show_screen("hud");}
}
if script_phase()=="update" || script_phase()=="ui_event" {
 ui_set_text("binding",input_binding("fire",0));
 ui_set_text("status",input_rebind_status());
 ui_set_text("error",input_rebind_error());
 game_set("binding",input_binding("fire",0));game_set("capture_status",input_rebind_status());
}
