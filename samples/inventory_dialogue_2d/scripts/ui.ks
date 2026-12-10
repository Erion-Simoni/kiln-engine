if script_phase()=="start" {
 state_set("starts",state_get("starts",0)+1);
 game_set("health",40.0);game_set("consumed",false);game_set("has_key",false);game_set("equipped",false);game_set("revision",0);
}
if script_phase()=="ui_event" {
 if ui_event_widget()=="item" {state_set("item_events",state_get("item_events",0)+1);game_set("last_item_event",ui_event_value());}
 if ui_event_widget()=="reply" {state_set("reply_events",state_get("reply_events",0)+1);game_set("last_reply_event",ui_event_value());}
 if ui_event_name()=="use" {
  let item=ui_get_value("item");
  if item=="potion" && !game_get("consumed",false) {
   game_set("health",60.0);game_set("consumed",true);game_set("revision",game_get("revision",0)+1);
  }
  if item=="key" && game_get("has_key",false) {game_set("equipped",true);}
 }
 if ui_event_name()=="talk" {ui_show_screen("dialogue");}
 if ui_event_name()=="confirm" && ui_get_value("reply")=="help" {
  game_set("has_key",true);game_set("health",100.0);game_set("revision",game_get("revision",0)+1);
  ui_set_text("message","Key earned. Equip it in inventory.");
  ui_set_value("portrait","keeper_happy");
 }
 if ui_event_widget()=="catalogue_items" {state_set("catalogue_events",state_get("catalogue_events",0)+1);game_set("last_catalogue_event",ui_event_value());}
 if ui_event_name()=="inspect" {
  game_set("inspected_item",ui_get_value("catalogue_items"));
  ui_set_text("inspection","Inspection saved.");
 }
 if ui_event_name()=="play" {ui_show_screen("hud");}
}
if script_phase()=="update" || script_phase()=="ui_event" {
 if ui_screen()=="inventory" {
  if state_get("shown_revision",-1)!=game_get("revision",0) || state_get("last_screen","")!="inventory" {
   let options=array_new();
   if !game_get("consumed",false) {options=array_push(options,array_push(array_push(array_push(array_new(),"potion"),"Health potion"),true));}
   options=array_push(options,array_push(array_push(array_push(array_new(),"key"),"Brass key"),game_get("has_key",false)));
   options=array_push(options,array_push(array_push(array_push(array_new(),"map"),"Town map"),true));
   ui_set_options("item",options);state_set("shown_revision",game_get("revision",0));
  }
  ui_set_value("health",game_get("health",40.0));
  let complete=0.0;if game_get("has_key",false) {complete=1.0;}ui_set_value("quest",complete);
  game_set("selected",ui_get_value("item"));
  ui_set_value("item_icon",ui_get_value("item"));
 }
 state_set("last_screen",ui_screen());
}

if script_phase()=="update" || script_phase()=="ui_event" {
 if ui_screen()=="library" {
  let selected=ui_get_value("catalogue_items");
  game_set("catalogue_selected",selected);
  let icon="map";if selected=="potion" {icon="potion";}if selected=="key" {icon="key";}
  ui_set_value("catalogue_icon",icon);
 }
}

if script_phase()=="ui_event" && ui_screen()=="satchel" {
 if ui_event_name()=="cards_top" {ui_set_value("cards_scroll",0.0);}
 if ui_event_name()=="card_0" {
  state_set("card_clicks",state_get("card_clicks",0)+1);game_set("inspected_card","card_0");
  ui_set_text("receipt","Inspected: Health potion");
 }
 if ui_event_name()=="card_1" {
  state_set("card_clicks",state_get("card_clicks",0)+1);game_set("inspected_card","card_1");
  ui_set_text("receipt","Inspected: Brass key");
 }
 if ui_event_name()=="card_2" {
  state_set("card_clicks",state_get("card_clicks",0)+1);game_set("inspected_card","card_2");
  ui_set_text("receipt","Inspected: Town map");
 }
 if ui_event_name()=="card_3" {
  state_set("card_clicks",state_get("card_clicks",0)+1);game_set("inspected_card","card_3");
  ui_set_text("receipt","Inspected: Ruby relic");
 }
 if ui_event_name()=="card_4" {
  state_set("card_clicks",state_get("card_clicks",0)+1);game_set("inspected_card","card_4");
  ui_set_text("receipt","Inspected: Ancient key");
 }
 if ui_event_name()=="card_5" {
  state_set("card_clicks",state_get("card_clicks",0)+1);game_set("inspected_card","card_5");
  ui_set_text("receipt","Inspected: Final chart");
 }
}
if (script_phase()=="update" || script_phase()=="ui_event") && ui_screen()=="satchel" {
 game_set("cards_position",ui_get_value("cards_scroll"));
}
