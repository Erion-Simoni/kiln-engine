#!/usr/bin/env python3
"""Actual editor default-binding history, restart, chords and player remapping."""
import copy
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import time
import tomllib
from task9_editor_games import Editor, REPO, record_failure


def main():
    output=Path(os.environ.get('KILN_REMAP_EVIDENCE',REPO/'target/a09-remap-editor')).resolve()
    output.mkdir(parents=True,exist_ok=True)
    for name in ('result.json','failure.json'):(output/name).unlink(missing_ok=True)
    project=Path(tempfile.mkdtemp(prefix='run-',dir=output))/'project'
    shutil.copytree(REPO/'samples/input_remapping_2d',project)
    manifest=project/'kiln.toml';slot=project/'.kiln-save/slot_0.json';prefs=project/'.kiln-save/preferences.json'
    sources={p.relative_to(project):p.read_bytes() for p in project.rglob('*.ks')}
    editor=Editor(REPO/'target/debug',project,output/'editor',':98')

    def saved():return tomllib.loads(manifest.read_text())
    def capture():
        before=slot.stat().st_mtime_ns if slot.exists() else 0
        editor.key('F5');editor.wait(lambda:slot.exists() and slot.stat().st_mtime_ns>before,description='Actual editor F5 save')
        return json.loads(json.loads(slot.read_text())['data'])
    def label(s):return s['game_data']['binding']['Text']
    def status(s):return s['game_data']['capture_status']['Text']
    def fires(s):return s['root']['values'].get('fires',{'Integer':0})['Integer']
    try:
        editor.start();editor.save();original=saved()
        editor.panel(80,550)
        editor.held_click(60,273);editor.key('Escape');editor.save();assert saved()==original
        editor.held_click(60,273);editor.key('ctrl+j');editor.save()
        changed=copy.deepcopy(original)
        changed['action_map']['actions']['fire']['bindings'][0].update(binding_type={'Key':'j'},ctrl=True)
        assert saved()==changed,'Capture did not publish the exact chord-only edit'
        editor.held_click(80,207);editor.save();assert saved()==original
        editor.held_click(190,207);editor.save();assert saved()==changed
        editor.held_click(85,367);editor.save();assert len(saved()['action_map']['actions'])==2
        editor.held_click(80,207);editor.save();assert saved()==changed
        editor.shot('chord_one_undo_exact_redo');editor.held_click(357,102);editor.close()
        editor=Editor(REPO/'target/debug',project,output/'reopened',':98')
        editor.start();editor.save();assert saved()==changed
        editor.held_click(677,46)
        first=capture();assert label(first)=='Ctrl + J';assert first['ui']['active']=='settings'
        for _ in range(3):editor.press('Down',.04)
        editor.key('Return');hud=capture();assert hud['ui']['active']=='hud'
        editor.press('j',.2);assert fires(capture())==0
        editor.command('keydown','Control_L');editor.command('keydown','j');time.sleep(.35)
        editor.command('keyup','j');editor.command('keyup','Control_L')
        chord=capture();assert fires(chord)>0;editor.shot('authored_chord_drives_gameplay')
        editor.key('Escape');assert capture()['ui']['active']=='settings'
        for _ in range(3):editor.press('Up',.04)
        editor.key('Return');waiting=capture();assert status(waiting)=='waiting'
        editor.key('Escape');cancelled=capture();assert status(cancelled)=='cancelled';assert label(cancelled)=='Ctrl + J'
        editor.key('Return');assert status(capture())=='waiting'
        editor.press('k',.1)
        editor.wait(lambda:prefs.exists() and json.loads(prefs.read_text()).get('input_bindings',{}).get('fire',[{}])[0].get('binding_type')=={'Key':'k'},description='New player binding persisted')
        # F9 loads the older pending-capture slot, retaining the newer preference.
        editor.key('F9');time.sleep(.2);loaded=capture()
        assert label(loaded)=='K' and status(loaded)=='idle'
        assert loaded['attached']['ui']['memory']['values']['starts']['Integer']==1
        assert fires(loaded)==fires(chord)
        editor.shot('old_save_keeps_new_binding')
        for name,s in (('authored-chord',chord),('loaded-new-preference',loaded)):(output/(name+'.json')).write_text(json.dumps(s,indent=2)+'\n')
        editor.held_click(677,46);editor.save();assert saved()==changed
        assert all((project/path).read_bytes()==content for path,content in sources.items())
        log=(editor.output/'editor.log').read_text();assert not any(e in log for e in ('panicked','Validation Error','scene script failed')),log[-4000:]
        result=dict(passed=True,escape_cancel_no_edit=True,exact_chord_capture=True,one_edit_one_undo=True,
                    exact_redo=True,add_action_history=True,reopen=True,editor_modifiers_reach_gameplay=True,
                    runtime_capture_cancel=True,actual_f5_f9=True,newer_preference_survives_old_slot=True,
                    script_start_once=True,authored_document_and_sources_preserved=True,project=str(project),
                    scope='Linux Xvfb/software graphics; actual editor widgets/input')
        (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
    except Exception as error:
        record_failure(output,'input-remap','Editor binding defaults/history/restart and runtime input',error)
        if editor.process and editor.process.poll() is None:editor.shot('failure')
        raise
    finally:editor.close(failed=sys.exc_info()[0] is not None)


if __name__=='__main__':main()
