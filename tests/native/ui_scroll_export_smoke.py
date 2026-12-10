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
    output=Path(os.environ.get('KILN_SCROLL_EXPORT_EVIDENCE',REPO/'target/a09-scroll-native')).resolve()
    output.mkdir(parents=True,exist_ok=True)
    for name in ('result.json','failure.json'):(output/name).unlink(missing_ok=True)
    run=Path(tempfile.mkdtemp(prefix='run-',dir=output));project=run/'project'
    receipt=Path(os.environ.get('KILN_SCROLL_EDITOR_RECEIPT',REPO/'target/a09-scroll-editor/result.json'))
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
        editor.held_click(500,440);initial=capture();assert initial['ui']['active']=='satchel'
        def data(s):return widget(s,'satchel','cards_scroll')
        def position(s):return data(s)['scroll_offset']*344
        def clicks(s):return s['attached']['ui']['memory']['values'].get('card_clicks',{}).get('Integer',0)
        def near(a,b):assert abs(a-b)<.02,(a,b)
        near(position(initial),0);image_pixel('first-card',88,128,(255,128,0));image_pixel('clipped-above',88,72,(56,69,89));image_pixel('clipped-below',88,358,(56,69,89))
        editor.command('mousemove','--window',editor.window,360,200,'click','5');browsed=capture();step=position(browsed)
        assert 0<step<=344 and browsed['ui']['focus']=='take_0' and clicks(browsed)==0
        import math
        index=math.ceil(step/80);y=40+80*index+20-step
        image_pixel('scrolled-card',88,round((y+4)*2),((255,128,0),(0,255,255),(255,255,0))[index%3])
        editor.held_click(360,round(y*2));chosen=capture();assert chosen['game_data']['inspected_card']['Text']==f'card_{index}' and clicks(chosen)==1
        editor.command('mousemove','--window',editor.window,360,round(y*2));editor.command('mousedown','1')
        editor.command('mousemove','--window',editor.window,360,round((y-60)*2));editor.command('mouseup','1')
        swiped=capture();near(position(swiped),min(step+60,344));assert clicks(swiped)==1
        editor.held_click(160,448);near(position(capture()),0)
        editor.held_click(594,82);near(position(capture()),0);editor.key('End');near(position(capture()),344)
        editor.key('Home');near(position(capture()),0);editor.key('Next');near(position(capture()),122.4)
        editor.press('Down',.3);near(position(capture()),162.4);near(position(capture()),162.4)
        editor.key('Home');near(position(capture()),0)
        for _ in range(6):editor.key('Tab');capture()
        focused=capture();assert focused['ui']['focus']=='take_5';near(position(focused),296)
        editor.command('mousemove','--window',editor.window,360,200,'click','4');saved=capture();assert saved['ui']['focus']=='take_5';near(position(saved),max(296-step,0))
        stop_process(editor.process);launch();editor.key('F9');loaded=capture();near(position(loaded),position(saved));assert loaded['ui']['focus']=='take_5' and clicks(loaded)==1
        assert loaded['attached']['ui']['memory']['values']['starts']['Integer']==1
        editor.key('Return');inspected=capture();assert inspected['game_data']['inspected_card']['Text']=='card_5' and clicks(inspected)==2;near(position(inspected),296)
        editor.held_click(160,448);near(position(capture()),0);editor.held_click(480,448);hud=capture();assert hud['ui']['active']=='hud'
        editor.press('Right',.5);moved=capture();assert hero_x(moved)>hero_x(hud)+20
        for name,s in (('browsed',browsed),('swiped',swiped),('saved',saved),('loaded',loaded),('inspected',inspected),('gameplay',moved)):(output/(name+'.json')).write_text(json.dumps(s,indent=2)+'\n')
        log=(editor.output/'player.log').read_text();assert not any(e in log for e in ('panicked','Validation Error','scene script failed')),log[-4000:]
        result=dict(passed=True,exact_editor_saved_source=receipt.exists(),relocated_export=True,source_unavailable=True,
                    developer_tools_absent_from_path=True,resized_child_pointer_and_wheel=True,clipped_child_images=True,
                    wheel_preserves_focus_without_activation=True,typed_child_events=True,swipe_cancels_child_click=True,
                    scrollbar_keyboard_pages_endpoints_and_held_once=True,keyboard_focus_reveal=True,
                    actual_f5_f9=True,fresh_process_restore=True,independent_offset_and_offscreen_focus=True,
                    script_reset_and_inspection=True,back_and_gameplay_movement=True,image_pixels=image_pixels,
                    scope='Linux Xvfb/software graphics; actual exported player')
        (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
    except Exception as error:
        record_failure(output,'ui-scroll','Relocated native child scrolling/save workflow',error)
        if editor.process and editor.process.poll() is None:editor.shot('failure')
        raise
    finally:editor.close(failed=True)


if __name__=='__main__':main()
