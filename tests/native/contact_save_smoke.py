#!/usr/bin/env python3
"""Author a trigger mask, then use actual F5/F9 inside and outside the overlap."""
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
    output = Path(os.environ.get('KILN_CONTACT_EVIDENCE', REPO/'target/a08-contact-editor')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for name in ('result.json', 'failure.json'):
        (output/name).unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/contact_save_2d', project)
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
        editor.held_click(100, 196)
        editor.command('mousemove', '--window', editor.window, 1320, 500)
        editor.command('click', '--repeat', '20', '--delay', '40', '5')
        editor.command('click', '--repeat', '2', '--delay', '80', '4')

    def green():
        width, height, pixels = editor.frame(); assert (width, height) == (1440, 900)
        r, g, b = pixels[(225*width+690)*3:(225*width+690)*3+3]
        return g > 220 and r < 30 and b < 30

    def save_game():
        before = slot.stat().st_mtime_ns if slot.exists() else 0
        editor.key('F5')
        editor.wait(lambda: slot.exists() and slot.stat().st_mtime_ns > before,
                    description='Actual F5 game save')
        return json.loads(json.loads(slot.read_text())['data'])

    def counts(snapshot, exits):
        values = snapshot['root']['values']
        assert values['query_enters']['Integer'] == 1
        assert values.get('query_exits', {'Integer': 0})['Integer'] == exits
        for entity in ('hero', 'zone'):
            memory = snapshot['attached'][entity]['memory']['values']
            assert memory['enters']['Integer'] == 1, entity
            assert memory.get('exits', {'Integer': 0})['Integer'] == exits, entity
            assert memory['inside']['Boolean'] == (exits == 0), entity
            assert 'bad_order' not in memory, entity

    try:
        editor.start(); editor.save(); original = saved()
        (output/'authored-original.json').write_text(json.dumps(original, indent=2)+'\n')
        controls(); editor.shot('sensor_mask_control')
        editor.value(1390, 258, '0'); editor.save()
        excluded = copy.deepcopy(original)
        component(excluded, 'zone', 'Physics')['collider']['mask'] = 0
        assert saved() == excluded, 'Mask edit changed other authored fields'
        editor.key('ctrl+z'); editor.save(); assert saved() == original
        editor.key('ctrl+y'); editor.save(); assert saved() == excluded
        editor.held_click(100, 168); editor.held_click(677, 46)
        time.sleep(3.4)
        disabled = save_game()
        assert component(disabled, 'hero', 'Transform')['x'] > 205
        assert disabled['collision_pairs'] == []
        assert 'query_enters' not in disabled['root']['values']
        assert not green(), 'Excluded overlap unexpectedly passed live proof'
        editor.shot('excluded_overlap_refused')
        editor.held_click(677, 46); editor.save(); assert saved() == excluded
        editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':98')
        editor.start(); editor.save(); assert saved() == excluded
        controls(); editor.value(1390, 258, '1'); editor.save()
        editor.wait(lambda: saved() == original, description='Restored mask saved without other authored edits')
        editor.held_click(100, 168); editor.held_click(677, 46)
        editor.wait(green, seconds=15, description='First overlap enters exactly once')
        first = save_game(); counts(first, 0)
        assert first['collision_pairs'] == [['hero', 'zone']]
        editor.shot('saved_inside')
        editor.key('F9'); time.sleep(.4)
        loaded = save_game(); counts(loaded, 0)
        assert loaded['collision_pairs'] == [['hero', 'zone']]
        assert loaded['root']['frame'] > first['root']['frame']
        assert green(); editor.shot('loaded_inside')
        editor.command('keydown', 'Right')
        try:
            time.sleep(1.2)
        finally:
            editor.command('keyup', 'Right')
        outside = save_game(); counts(outside, 1)
        assert outside['collision_pairs'] == []
        assert green(); editor.shot('left_zone_once')
        editor.key('F9'); time.sleep(.4)
        resumed = save_game(); counts(resumed, 1)
        assert resumed['collision_pairs'] == []
        assert green(); editor.shot('loaded_outside')
        for name, snapshot in (('inside', first), ('loaded-inside', loaded),
                               ('outside', outside), ('loaded-outside', resumed)):
            (output/(name+'.json')).write_text(json.dumps(snapshot, indent=2)+'\n')
        editor.held_click(677, 46); editor.save(); assert saved() == original
        assert all((project/path).read_bytes() == content for path, content in sources.items())
        result = dict(passed=True, actual_mask_control=True, one_edit_one_undo=True,
                      exact_redo=True, exclusion_survives_restart=True, excluded_overlap_fails_proof=True,
                      actual_f5_f9=True, inside_enter_never_repeated=True, right_input_exits_once=True,
                      outside_reload_no_replay=True, actor_sensor_and_query_counts_exact=True,
                      authored_poses_and_sources_preserved=True, project=str(project),
                      scope='Real Editor input/runtime; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n'); print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'contact-save', 'Mask history, restart and inside/outside F5/F9', error)
        if editor.process and editor.process.poll() is None: editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
