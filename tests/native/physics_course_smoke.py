#!/usr/bin/env python3
"""Author joint drafts/history, then save through combined-course trigger removal."""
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
    output = Path(os.environ.get('KILN_COURSE_EVIDENCE', REPO/'target/a08-course-editor')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for name in ('result.json', 'failure.json', 'export-catalog.json'):
        (output/name).unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/platforms_2d', project)
    manifest = project/'kiln.toml'; slot = project/'.kiln-save/slot_0.json'
    sources = {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')}
    editor = Editor(REPO/'target/debug', project, output/'editor', ':98')

    def saved():
        return tomllib.loads(manifest.read_text())

    def component(data, entity, kind):
        scene = data['scene'] if 'scene' in data else data['scenes']['main']
        return next(c for e in scene['entities'] if e['id'] == entity
                    for c in e['components'] if c['type'] == kind)

    def controls():
        editor.text(100,110,'Motorized')
        editor.held_click(100,168)
        editor.command('mousemove','--window',editor.window,1320,500)
        editor.command('click','--repeat','20','--delay','40','5')

    def marker(channel):
        width,height,pixels = editor.frame(); assert (width,height)==(1440,900)
        pixel=pixels[(225*width+690)*3:(225*width+690)*3+3]
        return pixel[channel]>220 and pixel[(channel+1)%3]<30 and pixel[(channel+2)%3]<30

    def save_game():
        before = slot.stat().st_mtime_ns if slot.exists() else 0
        editor.key('F5')
        editor.wait(lambda: slot.exists() and slot.stat().st_mtime_ns > before,
                    description='Actual F5 game save')
        return json.loads(json.loads(slot.read_text())['data'])

    def counts(snapshot,exits):
        for values in (snapshot['root']['values'],snapshot['attached']['rider']['memory']['values']):
            assert values['course_enters']['Integer']==1
            assert values.get('course_exits',{'Integer':0})['Integer']==exits

    def passed(snapshot):
        counts(snapshot,1)
        assert snapshot['root']['values']['passed']['Boolean'] is True
        assert snapshot['root']['values']['course_passed']['Boolean'] is True
        for key in ('horizontal_carried','lift_carried','lift_dropped','one_way_landed','shelf_dropped',
                    'stair_climbed','slope_climbed','joint_moved','sensor_query','removed_query','floor_query','listener_counts_ok'):
            assert snapshot['game_data'][key]['Boolean'] is True,key
        assert not any(e['id']=='checkpoint' for e in snapshot['scene']['entities'])
        assert not any('checkpoint' in pair for pair in snapshot['collision_pairs'])
        pose=component(snapshot,'gate','Transform')
        assert 49.9<=pose['x']<=50.5 and abs(pose['y']-170)<0.001

    try:
        editor.start();editor.save();original=saved()
        controls();editor.shot('joint_controls')
        editor.value(1210,212,'0');editor.value(1220,156,'20');editor.save()
        assert saved()==original,'Project Save published a pending joint draft'
        editor.held_click(1300,298);editor.save();assert saved()==original
        editor.value(1210,212,'0');editor.value(1220,156,'20')
        editor.held_click(1195,298);editor.save()
        disabled=copy.deepcopy(original)
        component(disabled,'gate','Joint')['joint'].update(motor_speed=0.0,upper_translation=20.0)
        editor.wait(lambda:saved()==disabled,description='Applied joint fields saved together')
        editor.key('ctrl+z');editor.save();assert saved()==original,'Joint Apply was not one Undo'
        editor.key('ctrl+y');editor.save();assert saved()==disabled
        editor.text(100,110,'');editor.held_click(100,168);editor.held_click(677,46)
        time.sleep(4.5)
        stopped=save_game();counts(stopped,1)
        assert stopped['root']['values']['passed']['Boolean'] is False
        assert 'joint_moved' not in stopped['game_data']
        assert component(stopped,'gate','Transform')['x']==20.0
        assert not marker(1);editor.shot('disabled_motor_refuses_proof')
        editor.held_click(677,46);editor.save();assert saved()==disabled
        editor.close();editor=Editor(REPO/'target/debug',project,output/'reopened',':98')
        editor.start();editor.save();assert saved()==disabled
        controls();editor.value(1210,212,'12');editor.value(1220,156,'30')
        editor.held_click(1195,298);editor.save()
        editor.wait(lambda:saved()==original,description='Original motor and limit persisted')
        editor.text(100,110,'');editor.held_click(100,168);editor.held_click(677,46)
        editor.wait(lambda:marker(2),description='Actual checkpoint overlap before removal')
        first=save_game();counts(first,0)
        assert ['checkpoint','rider'] in first['collision_pairs']
        editor.shot('inside_checkpoint')
        editor.key('F9');time.sleep(.3)
        loaded=save_game();counts(loaded,0)
        assert loaded['root']['frame']>first['root']['frame']
        editor.wait(lambda:marker(1),description='Complete stair/slope/platform/removal/joint proof')
        complete=save_game();passed(complete);editor.shot('combined_course_passed')
        editor.key('F9');time.sleep(.3)
        resumed=save_game();passed(resumed)
        assert resumed['root']['frame']>complete['root']['frame']
        assert marker(1);editor.shot('loaded_completed_course')
        for name,snapshot in (('inside',first),('loaded-inside',loaded),('complete',complete),('loaded-complete',resumed)):
            (output/(name+'.json')).write_text(json.dumps(snapshot,indent=2)+'\n')
        editor.held_click(677,46);editor.save();assert saved()==original
        assert all((project/path).read_bytes()==content for path,content in sources.items())
        catalog=json.loads((REPO/'tests/exports/scenarios.json').read_text())
        case=copy.deepcopy(next(c for c in catalog['cases'] if c['id']=='platforms_2d'))
        case.update(id='combined_authored',project=project.relative_to(REPO).as_posix(),
                    evidence={b:f'target/a08-course-authored-{b}' for b in ('native','browser')})
        (output/'export-catalog.json').write_text(json.dumps(dict(version=1,cases=[case]),indent=2)+'\n')
        result=dict(passed=True,joint_draft_save_isolated=True,cancel_isolated=True,one_apply_one_undo=True,
                    exact_redo=True,joint_settings_survive_restart=True,disabled_motor_refuses_proof=True,
                    actual_f5_f9=True,inside_checkpoint_load=True,one_removal_exit=True,
                    completed_load_no_replay=True,combined_proof=True,authored_poses_and_sources_preserved=True,
                    project=str(project),scope='Actual Editor controls; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
    except Exception as error:
        record_failure(output,'physics-course','Joint draft/history/restart and checkpoint-removal saves',error)
        if editor.process and editor.process.poll() is None: editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
