#!/usr/bin/env python3
"""Real Dropdown/Progress drafts, history/reopen and inventory/dialogue gameplay."""
import copy
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import tomllib
from task9_editor_games import Editor, REPO, record_failure


def main():
    output=Path(os.environ.get('KILN_CHOICES_EVIDENCE',REPO/'target/a09-choices-editor')).resolve()
    output.mkdir(parents=True,exist_ok=True)
    for name in ('result.json','failure.json'):(output/name).unlink(missing_ok=True)
    project=Path(tempfile.mkdtemp(prefix='run-',dir=output))/'project'
    shutil.copytree(REPO/'samples/inventory_dialogue_2d',project)
    manifest=project/'kiln.toml';slot=project/'.kiln-save/slot_0.json'
    sources={p.relative_to(project):p.read_bytes() for p in project.rglob('*.ks')}
    editor=Editor(REPO/'target/debug',project,output/'editor',':98');opened=set()
    def saved():return tomllib.loads(manifest.read_text())
    def authored(d,id):return next(w for w in d['ui']['screens']['inventory']['widgets'] if w['id']==id)
    def widget(s,screen,id):return next(w for w in s['ui']['widgets'][screen] if w['id']==id)
    def capture():
        before=slot.stat().st_mtime_ns if slot.exists() else 0
        editor.key('F5');editor.wait(lambda:slot.exists() and slot.stat().st_mtime_ns>before,description='Actual F5 UI/gameplay save')
        return json.loads(json.loads(slot.read_text())['data'])
    def designer():
        editor.panel(80,631);editor.enlarge();editor.held_click(80,235);editor.held_click(112,321)
    def select(id,x):
        editor.held_click(x,403)
        if id not in opened:editor.held_click(100,458);opened.add(id)
    def green():
        _,_,p=editor.frame();return sum(p[i]<30 and p[i+1]>220 and p[i+2]<30 for i in range(0,len(p),3))>=1024
    def hero_x(s):return next(c['x'] for e in s['scene']['entities'] if e['id']=='hero' for c in e['components'] if c['type']=='Transform')
    try:
        editor.start();editor.save();original=saved();designer();select('health',650)
        editor.value(215,637,'55');editor.save();assert saved()==original
        editor.held_click(220,665);editor.save();assert saved()==original
        editor.value(70,637,'200');editor.held_click(95,665);editor.save();assert saved()==original
        editor.shot('invalid_progress_refused');editor.held_click(220,665)
        editor.value(138,637,'150');editor.value(215,637,'75.125');editor.held_click(95,665);editor.save()
        progress=copy.deepcopy(original);authored(progress,'health')['progress'].update(maximum=150.0,value=75.125)
        assert saved()==progress
        editor.held_click(60,207);editor.save();assert saved()==original
        editor.held_click(130,207);editor.save();assert saved()==progress
        select('item',340);editor.text(110,665,'key');editor.save();assert saved()==progress
        editor.held_click(105,777);editor.save();assert saved()==progress
        editor.shot('duplicate_option_refused');editor.held_click(245,777)
        editor.text(290,665,'Large potion');editor.save();assert saved()==progress
        editor.held_click(245,777);editor.save();assert saved()==progress
        editor.text(290,665,'Large potion');editor.held_click(105,777);editor.save()
        changed=copy.deepcopy(progress);authored(changed,'item')['dropdown']['options'][0]['text']='Large potion'
        assert saved()==changed
        editor.held_click(60,207);editor.save();assert saved()==progress
        editor.held_click(130,207);editor.save();assert saved()==changed
        editor.shot('dropdown_one_undo_exact_redo');editor.held_click(1085,102);editor.close()
        editor=Editor(REPO/'target/debug',project,output/'reopened',':98');opened.clear()
        editor.start();editor.save();assert saved()==changed
        designer();select('health',650);editor.value(138,637,'100');editor.value(215,637,'40');editor.held_click(95,665);editor.save()
        choice_only=copy.deepcopy(original);authored(choice_only,'item')['dropdown']['options'][0]['text']='Large potion';assert saved()==choice_only
        select('item',340);editor.text(290,665,'Health potion');editor.held_click(105,777);editor.save();assert saved()==original
        for x,kind in ((395,'Dropdown'),(478,'Progress')):
            editor.held_click(x,375);editor.save();assert saved()['ui']['screens']['inventory']['widgets'][-1]['kind']==kind
            editor.held_click(60,207);editor.save();assert saved()==original
        editor.held_click(1085,102);editor.held_click(677,46)
        initial=capture();assert widget(initial,'inventory','health')['progress_value']==40
        editor.key('Down');editor.key('Return');consumed=capture()
        assert widget(consumed,'inventory','health')['progress_value']==60
        assert len(widget(consumed,'inventory','item')['dropdown_options'])==2
        editor.key('Up');editor.key('Return');editor.key('End');editor.key('Return')
        mapped=capture();assert widget(mapped,'inventory','item')['dropdown_selected']=='map'
        editor.key('Return');saved_open=capture();editor.key('F9');loaded=capture()
        assert widget(loaded,'inventory','item')['dropdown_selected']=='map'
        assert widget(loaded,'inventory','health')['progress_value']==60
        assert loaded['attached']['ui']['memory']['values']['starts']['Integer']==1
        # If the popup resumed, this sequence cannot reach Dialogue.
        editor.key('Down');editor.key('Right');editor.key('Return');assert capture()['ui']['active']=='dialogue'
        editor.key('Right');reply=capture();assert widget(reply,'dialogue','reply')['dropdown_selected']=='leave'
        editor.key('Home');editor.key('Return');editor.key('End');editor.key('Escape')
        cancelled=capture();assert cancelled['ui']['active']=='dialogue';assert widget(cancelled,'dialogue','reply')['dropdown_selected']=='help'
        editor.key('Down');editor.key('Return');editor.key('Right');editor.key('Return')
        earned=capture();assert earned['ui']['active']=='inventory';assert widget(earned,'inventory','health')['progress_value']==100
        assert widget(earned,'inventory','quest')['progress_value']==1
        editor.key('Up');editor.key('Home');editor.key('Down');editor.key('Return')
        equipped=capture();assert equipped['game_data']['equipped']['Boolean'] is True
        editor.key('Right');editor.key('Down');editor.key('Return')
        editor.wait(green,description='Inventory and dialogue proof turns green');hud=capture();assert hud['ui']['active']=='hud'
        editor.press('Right',.5);moved=capture();assert hero_x(moved)>hero_x(hud)+20
        editor.shot('completed_gameplay')
        for name,s in (('saved-open',saved_open),('loaded',loaded),('earned',earned),('gameplay',moved)):(output/(name+'.json')).write_text(json.dumps(s,indent=2)+'\n')
        editor.held_click(677,46);editor.save();assert saved()==original
        assert all((project/path).read_bytes()==content for path,content in sources.items())
        result=dict(passed=True,actual_add_controls=True,progress_draft_cancel_apply=True,dropdown_draft_cancel_apply=True,
                    invalid_drafts_preserve_document=True,one_apply_one_undo=True,exact_redo=True,reopen=True,
                    actual_f5_f9=True,dynamic_items_and_progress_restore=True,popup_not_restored=True,
                    typed_keyboard_selection=True,popup_cancel_keeps_screen=True,inventory_dialogue_equipment=True,
                    script_start_once=True,gameplay_movement=True,authored_document_and_sources_preserved=True,
                    project=str(project),scope='Real editor widgets/input; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
    except Exception as error:
        record_failure(output,'ui-choices','Draft/history/restart and inventory/dialogue workflow',error)
        if editor.process and editor.process.poll() is None:editor.shot('failure')
        raise
    finally:editor.close(failed=sys.exc_info()[0] is not None)


if __name__=='__main__':main()
