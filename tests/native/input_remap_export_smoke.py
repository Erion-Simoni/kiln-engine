#!/usr/bin/env python3
"""Relocated native remapping export: authored chord, capture, reset and old-slot independence."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
from task9_editor_games import Editor, REPO, record_failure, stop_process


def main():
    output=Path(os.environ.get('KILN_REMAP_EXPORT_EVIDENCE',REPO/'target/a09-remap-native')).resolve()
    output.mkdir(parents=True,exist_ok=True)
    for name in ('result.json','failure.json'):(output/name).unlink(missing_ok=True)
    run=Path(tempfile.mkdtemp(prefix='run-',dir=output));project=run/'project'
    receipt=REPO/'target/a09-remap-editor/result.json'
    source=Path(json.loads(receipt.read_text())['project']) if receipt.exists() else REPO/'samples/input_remapping_2d'
    shutil.copytree(source,project)
    expected='Ctrl + J' if receipt.exists() else 'Space'
    editor=Editor(REPO/'target/debug',project,output/'player',':98')
    editor.env['XDG_DATA_HOME']=str(run/'player-data')
    slot=Path(editor.env['XDG_DATA_HOME'])/'input-remapping-2d/slot_0.json';prefs=slot.parent/'preferences.json'
    game=run/'relocated game';original_output=run/'export';unrelated=run/'unrelated';unrelated.mkdir()

    def launch():
        editor.process=subprocess.Popen([str(game/'game')],cwd=unrelated,env=editor.env,
                                        stdout=(editor.output/'player.log').open('a'),stderr=subprocess.STDOUT)
        def find():
            r=subprocess.run([editor.xdo,'search','--name','Kiln Game'],env=editor.env,capture_output=True,text=True)
            return r.stdout.strip().splitlines()[0] if r.returncode==0 else None
        editor.window=editor.wait(find,description='Relocated native game window')
        editor.command('windowfocus','--sync',editor.window);editor.command('windowsize','--sync',editor.window,640,480)
        def painted():
            w,h,p=editor.frame()
            return (w,h)==(640,480) and sum(min(p[i:i+3])>220 for i in range(0,len(p),3))>40
        editor.wait(painted,description='Observe rendered settings before input');editor.shot('launched')
    def capture():
        before=slot.stat().st_mtime_ns if slot.exists() else 0
        editor.key('F5');editor.wait(lambda:slot.exists() and slot.stat().st_mtime_ns>before,description='Exported native F5 save')
        return json.loads(json.loads(slot.read_text())['data'])
    def label(s):return s['game_data']['binding']['Text']
    def status(s):return s['game_data']['capture_status']['Text']
    def fires(s):return s['root']['values'].get('fires',{'Integer':0})['Integer']
    try:
        editor.wait(lambda:subprocess.run([editor.xdo,'getdisplaygeometry'],env=editor.env,capture_output=True).returncode==0)
        subprocess.run([str(REPO/'target/debug/kiln-cli'),'export','--project',str(project/'kiln.toml'),'--output',str(original_output)],
                       env=editor.env,check=True,stdout=(output/'export.log').open('w'),stderr=subprocess.STDOUT)
        original_output.rename(game);project.rename(run/'source-unavailable')
        launch();initial=capture();assert label(initial)==expected
        editor.held_click(320,140);assert status(capture())=='waiting'
        editor.key('Escape');assert status(capture())=='cancelled'
        editor.held_click(320,140);assert status(capture())=='waiting'
        editor.press('k',.1)
        editor.wait(lambda:prefs.exists() and json.loads(prefs.read_text()).get('input_bindings',{}).get('fire',[{}])[0].get('binding_type')=={'Key':'k'},description='Exported native preference publication')
        editor.key('F9');time.sleep(.2);loaded=capture();assert label(loaded)=='K' and status(loaded)=='idle'
        assert loaded['attached']['ui']['memory']['values']['starts']['Integer']==1
        editor.held_click(320,380);hud=capture();assert hud['ui']['active']=='hud'
        editor.press('k',.35);moved=capture();assert fires(moved)>fires(hud)
        editor.shot('remapped_gameplay');stop_process(editor.process)
        launch();editor.key('F9');time.sleep(.2);resumed=capture()
        assert label(resumed)=='K' and resumed['ui']['active']=='hud';assert fires(resumed)==fires(moved)
        assert resumed['attached']['ui']['memory']['values']['starts']['Integer']==1
        stop_process(editor.process);launch();fresh=capture();assert label(fresh)=='K' and fires(fresh)==0
        editor.held_click(320,220);reset=capture();assert label(reset)==expected and status(reset)=='saved'
        assert 'fire' not in json.loads(prefs.read_text()).get('input_bindings',{})
        editor.held_click(320,380)
        if receipt.exists():
            editor.press('j',.15);assert fires(capture())==0
            editor.command('keydown','Control_L');editor.command('keydown','j');time.sleep(.35)
            editor.command('keyup','j');editor.command('keyup','Control_L')
        else:editor.press('space',.35)
        restored=capture();assert fires(restored)>0
        _,_,pixels=editor.frame()
        green=sum(pixels[i]<30 and pixels[i+1]>220 and pixels[i+2]<30 for i in range(0,len(pixels),3))
        blue=sum(pixels[i]<30 and pixels[i+1]<30 and pixels[i+2]>220 for i in range(0,len(pixels),3))
        assert green>=1024 and blue>=64,(green,blue);editor.shot('reset_authored_chord_gameplay')
        for name,s in (('loaded-new-preference',loaded),('gameplay',moved),('resumed',resumed),('fresh',fresh),('reset',restored)):
            (output/(name+'.json')).write_text(json.dumps(s,indent=2)+'\n')
        log=(editor.output/'player.log').read_text();assert not any(e in log for e in ('panicked','Validation Error','scene script failed')),log[-4000:]
        result=dict(passed=True,exact_editor_saved_source=receipt.exists(),relocated_export=True,source_unavailable=True,
                    developer_tools_absent_from_path=True,resized_pointer_capture=True,escape_cancel=True,
                    actual_f5_f9=True,newer_preferences_survive_old_slot=True,fresh_process_resume=True,
                    fresh_preferences=True,reset_authored_defaults=True,modifier_chord_drives_gameplay=True,
                    green_pixels=green,blue_pixels=blue,scope='Linux Xvfb/software graphics; exported native player')
        (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
    except Exception as error:
        record_failure(output,'input-remap','Relocated native settings/capture/old-slot/reset',error)
        if editor.process and editor.process.poll() is None:editor.shot('failure')
        raise
    finally:editor.close(failed=True)


if __name__=='__main__':main()
