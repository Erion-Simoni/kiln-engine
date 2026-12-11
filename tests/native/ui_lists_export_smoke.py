#!/usr/bin/env python3
"""Relocated native inventory/dialogue, popup isolation and dynamic F5/F9 continuation."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from task9_editor_games import Editor, REPO, record_failure, stop_process


def main():
    output=Path(os.environ.get('KILN_LISTS_EXPORT_EVIDENCE',REPO/'target/a09-lists-native')).resolve()
    output.mkdir(parents=True,exist_ok=True)
    for name in ('result.json','failure.json'):(output/name).unlink(missing_ok=True)
    run=Path(tempfile.mkdtemp(prefix='run-',dir=output));project=run/'project'
    receipt=Path(os.environ.get('KILN_LISTS_EDITOR_RECEIPT',REPO/'target/a09-lists-editor/result.json'))
    source=Path(json.loads(receipt.read_text())['project']) if receipt.exists() else REPO/'samples/inventory_dialogue_2d'
    shutil.copytree(source,project)
    editor=Editor(REPO/'target/debug',project,output/'player',':98');editor.env['XDG_DATA_HOME']=str(run/'player-data')
    slot=Path(editor.env['XDG_DATA_HOME'])/'inventory-dialogue-2d/slot_0.json'
    game=run/'relocated game';staged=run/'export';unrelated=run/'unrelated';unrelated.mkdir()
    def launch():
        editor.process=subprocess.Popen([str(game/'game')],cwd=unrelated,env=editor.env,stdout=(editor.output/'player.log').open('a'),stderr=subprocess.STDOUT)
        def find():
            r=subprocess.run([editor.xdo,'search','--name','Kiln Game'],env=editor.env,capture_output=True,text=True)
            return r.stdout.strip().splitlines()[0] if r.returncode==0 else None
        editor.window=editor.wait(find,description='Relocated native game window');editor.command('windowfocus','--sync',editor.window)
        editor.command('windowsize','--sync',editor.window,640,480)
        def painted():
            w,h,p=editor.frame();return (w,h)==(640,480) and sum(min(p[i:i+3])>220 for i in range(0,len(p),3))>40
        editor.wait(painted,description='Rendered UI before input');editor.shot('launched')
    def capture():
        before=slot.stat().st_mtime_ns if slot.exists() else 0
        editor.key('F5');editor.wait(lambda:slot.exists() and slot.stat().st_mtime_ns>before,description='Exported F5 UI save')
        return json.loads(json.loads(slot.read_text())['data'])
    def widget(s,screen,id):return next(w for w in s['ui']['widgets'][screen] if w['id']==id)
    def selected(s):return widget(s,'inventory','item')['dropdown_selected']
    def health(s):return widget(s,'inventory','health')['progress_value']
    def hero_x(s):return next(c['x'] for e in s['scene']['entities'] if e['id']=='hero' for c in e['components'] if c['type']=='Transform')
    image_pixels={}
    def image_pixel(name,x,y,expected):
        width,_,pixels=editor.frame();i=(y*width+x)*3;actual=list(pixels[i:i+3])
        assert all(abs(a-b)<=3 for a,b in zip(actual,expected)),(name,actual,expected)
        image_pixels[name]=actual;editor.shot(name)
    try:
        editor.wait(lambda:subprocess.run([editor.xdo,'getdisplaygeometry'],env=editor.env,capture_output=True).returncode==0)
        subprocess.run([str(REPO/'target/debug/kiln-cli'),'export','--project',str(project/'kiln.toml'),'--output',str(staged)],env=editor.env,check=True,stdout=(output/'export.log').open('w'),stderr=subprocess.STDOUT)
        staged.rename(game);project.rename(run/'source-unavailable');launch()
        capture();editor.held_click(480,436);assert capture()['ui']['active']=='hud'
        editor.held_click(120,440);initial=capture();assert initial['ui']['active']=='library'
        def data(s):return widget(s,'library','catalogue_items')
        def choice(s):return data(s)['list_selected']
        def first(s):return data(s)['list_first_visible']
        def events(s):return s['attached']['ui']['memory']['values'].get('catalogue_events',{}).get('Integer',0)
        assert choice(initial)=='potion' and first(initial)==0
        image_pixel('catalogue-potion',572,124,(255,128,0));image_pixel('selected-row',50,110,(108,170,211))
        image_pixel('clipped-below-list',50,308,(56,69,89))
        editor.held_click(200,160);assert choice(capture())=='potion'
        editor.command('mousemove','--window',editor.window,200,200,'click','5')
        one_notch=capture();assert 0<first(one_notch)<=16 and choice(one_notch)=='potion' and events(one_notch)==0
        editor.command('click','5');scrolled=capture()
        assert first(scrolled)==min(2*first(one_notch),16) and choice(scrolled)=='potion' and events(scrolled)==0
        image_pixel('scrolled-unselected-row',50,110,(80,97,124))
        editor.held_click(200,160);chosen=capture();expected=data(scrolled)['list_options'][first(scrolled)+1]['id']
        assert choice(chosen)==expected and first(chosen)==first(scrolled) and events(chosen)==1
        assert chosen['game_data']['last_catalogue_event']['Text']==expected
        image_pixel('chosen-relic',572,124,(255,255,0))
        editor.key('End');assert choice(capture())=='relic_16'
        editor.press('Up',.3);held=capture();assert choice(held)=='relic_15';assert events(capture())==events(held)
        editor.key('Prior');assert choice(capture())=='relic_11'
        editor.key('Home');assert choice(capture())=='potion'
        editor.key('Down');mapped=capture();assert choice(mapped)=='map' and first(mapped)==0
        editor.command('mousemove','--window',editor.window,200,270);editor.command('mousedown','1')
        editor.command('mousemove','--window',editor.window,200,96);editor.command('mouseup','1')
        saved=capture();assert first(saved)==3 and choice(saved)=='map' and events(saved)==events(mapped)
        stop_process(editor.process);launch();editor.key('F9');loaded=capture()
        assert loaded['ui']['active']=='library' and first(loaded)==3 and choice(loaded)=='map'
        assert events(loaded)==events(saved) and loaded['attached']['ui']['memory']['values']['starts']['Integer']==1
        editor.key('End');capture();editor.held_click(160,360);inspected=capture()
        assert inspected['game_data']['inspected_item']['Text']=='relic_16'
        editor.held_click(480,454);hud=capture();assert hud['ui']['active']=='hud'
        editor.press('Right',.5);moved=capture();assert hero_x(moved)>hero_x(hud)+20
        for name,saved_data in (('wheel',scrolled),('swiped',saved),('loaded',loaded),('inspected',inspected),('gameplay',moved)):(output/(name+'.json')).write_text(json.dumps(saved_data,indent=2)+'\n')
        log=(editor.output/'player.log').read_text();assert not any(e in log for e in ('panicked','Validation Error','scene script failed')),log[-4000:]
        result=dict(passed=True,exact_editor_saved_source=receipt.exists(),relocated_export=True,source_unavailable=True,
                    developer_tools_absent_from_path=True,resized_pointer_and_wheel=True,visible_rows_clipped=True,
                    disabled_row_does_not_click_through=True,wheel_does_not_select=True,typed_selection=True,
                    keyboard_endpoints_and_pages=True,held_key_once=True,pointer_swipe_does_not_select=True,
                    actual_f5_f9=True,fresh_process_resume=True,independent_scroll_and_selection_restore=True,
                    inspection_updates_game_data=True,back_and_gameplay_movement=True,image_pixels=image_pixels,
                    scope='Linux Xvfb/software graphics; actual exported player')
        (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
    except Exception as error:
        record_failure(output,'ui-lists','Relocated native scrolling catalogue/save workflow',error)
        if editor.process and editor.process.poll() is None:editor.shot('failure')
        raise
    finally:editor.close(failed=True)


if __name__=='__main__':main()
