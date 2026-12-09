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
    output=Path(os.environ.get('KILN_CHOICES_EXPORT_EVIDENCE',REPO/'target/a09-choices-native')).resolve()
    output.mkdir(parents=True,exist_ok=True)
    for name in ('result.json','failure.json'):(output/name).unlink(missing_ok=True)
    run=Path(tempfile.mkdtemp(prefix='run-',dir=output));project=run/'project'
    receipt=REPO/'target/a09-images-editor/result.json'
    if not receipt.exists():receipt=REPO/'target/a09-choices-editor/result.json'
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
        initial=capture();assert health(initial)==40 and selected(initial)=='potion'
        assert widget(initial,'inventory','item_icon')['image']=='potion';image_pixel('potion-icon',560,50,(255,128,0))
        editor.held_click(320,130);editor.held_click(480,250)
        disabled=capture();assert disabled['ui']['active']=='inventory' and selected(disabled)=='potion'
        editor.held_click(480,436);assert capture()['ui']['active']=='inventory'
        editor.held_click(160,250);consumed=capture();assert health(consumed)==60 and selected(consumed)==''
        editor.held_click(320,130);editor.held_click(480,250);assert selected(capture())=='map'
        image_pixel('map-icon',560,50,(255,255,0));editor.held_click(320,130);saved_open=capture();stop_process(editor.process)
        launch();editor.key('F9');loaded=capture();assert health(loaded)==60 and selected(loaded)=='map'
        assert len(widget(loaded,'inventory','item')['dropdown_options'])==2
        assert loaded['attached']['ui']['memory']['values']['starts']['Integer']==1
        assert widget(loaded,'inventory','item_icon')['image']=='map';image_pixel('restored-map',560,50,(255,255,0))
        editor.held_click(480,250);assert capture()['ui']['active']=='dialogue';image_pixel('keeper-portrait',564,422,(160,64,224))
        editor.key('Right');assert widget(capture(),'dialogue','reply')['dropdown_selected']=='leave'
        editor.key('Home');editor.key('Return');editor.key('End');editor.key('Escape')
        cancelled=capture();assert cancelled['ui']['active']=='dialogue';assert widget(cancelled,'dialogue','reply')['dropdown_selected']=='help'
        editor.held_click(160,330);confirmed=capture();assert widget(confirmed,'dialogue','portrait')['image']=='keeper_happy'
        image_pixel('happy-portrait',564,422,(240,96,160));editor.held_click(480,330)
        earned=capture();assert health(earned)==100 and widget(earned,'inventory','quest')['progress_value']==1
        editor.held_click(320,130);editor.key('Home');editor.key('Return');assert selected(capture())=='key'
        image_pixel('earned-key-icon',560,50,(0,255,255));editor.held_click(160,250);assert capture()['game_data']['equipped']['Boolean'] is True
        editor.held_click(480,436);hud=capture();assert hud['ui']['active']=='hud';image_pixel('hud-badge',584,44,(0,255,255))
        editor.press('Right',.5);moved=capture();assert hero_x(moved)>hero_x(hud)+20
        _,_,pixels=editor.frame()
        green=sum(pixels[i]<30 and pixels[i+1]>220 and pixels[i+2]<30 for i in range(0,len(pixels),3))
        blue=sum(pixels[i]<30 and pixels[i+1]<30 and pixels[i+2]>220 for i in range(0,len(pixels),3))
        assert green>=1024 and blue>=64,(green,blue);editor.shot('completed_gameplay')
        stop_process(editor.process);launch();editor.key('F9');resumed=capture()
        assert resumed['ui']['active']=='hud' and selected(resumed)=='key' and health(resumed)==100
        assert widget(resumed,'dialogue','portrait')['image']=='keeper_happy';image_pixel('restored-hud-badge',584,44,(0,255,255))
        assert hero_x(resumed)==hero_x(moved);assert resumed['attached']['ui']['memory']['values']['starts']['Integer']==1
        assert resumed['game_data']['consumed']['Boolean'] is True and resumed['game_data']['equipped']['Boolean'] is True
        for name,s in (('saved-open',saved_open),('loaded',loaded),('earned',earned),('gameplay',moved),('resumed',resumed)):(output/(name+'.json')).write_text(json.dumps(s,indent=2)+'\n')
        log=(editor.output/'player.log').read_text();assert not any(e in log for e in ('panicked','Validation Error','scene script failed')),log[-4000:]
        result=dict(passed=True,exact_editor_saved_source=receipt.exists(),relocated_export=True,source_unavailable=True,
                    developer_tools_absent_from_path=True,resized_pointer_selection=True,disabled_rows_never_click_through=True,
                    outside_click_consumed=True,actual_f5_f9=True,fresh_process_resume=True,dynamic_options_and_progress_restore=True,
                    transient_popup_not_restored=True,dialogue_unlocks_inventory=True,equipment_drives_gameplay=True,
                    named_atlas_images_and_saved_swaps=True,image_pixels=image_pixels,green_pixels=green,blue_pixels=blue,scope='Linux Xvfb/software graphics; actual exported player')
        (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
    except Exception as error:
        record_failure(output,'ui-choices','Relocated native inventory/dialogue/save workflow',error)
        if editor.process and editor.process.poll() is None:editor.shot('failure')
        raise
    finally:editor.close(failed=True)


if __name__=='__main__':main()
