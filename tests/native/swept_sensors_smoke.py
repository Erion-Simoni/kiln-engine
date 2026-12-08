#!/usr/bin/env python3
"""Author a trigger mask, verify same-tick callbacks and actual F5/F9 continuation."""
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
    output = Path(os.environ.get('KILN_SENSORS_EVIDENCE', REPO/'target/a08-sensors-editor')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for name in ('result.json', 'failure.json'):
        (output/name).unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/swept_sensors_2d', project)
    manifest = project/'kiln.toml'
    sources = {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')}
    slot = project/'.kiln-save/slot_0.json'
    editor = Editor(REPO/'target/debug', project, output/'editor', ':96')

    def saved():
        return tomllib.loads(manifest.read_text())

    def collider(data):
        return next(c['collider'] for e in data['scenes']['main']['entities'] if e['id'] == 'beam'
                    for c in e['components'] if c['type'] == 'Physics')

    def sensor_controls():
        editor.held_click(100, 312)
        editor.command('mousemove', '--window', editor.window, 1320, 500)
        editor.command('click', '--repeat', '20', '--delay', '40', '5')

    def pixel(x, y):
        width, height, pixels = editor.frame()
        assert (width, height) == (1440, 900)
        return pixels[(y*width+x)*3:(y*width+x)*3+3]

    def green():
        # Avoid the selected beam's collider outline at x=690.
        r, g, b = pixel(680, 225)
        return g > 220 and r < 30 and b < 30

    def circle_crossed():
        r, g, b = pixel(858, 288)
        return r > 240 and 130 < g < 230 and b < 150

    def game():
        return json.loads(json.loads(slot.read_text())['data'])

    def counts(snapshot):
        values = snapshot['root']['values']
        assert values['query_enters']['Integer'] == 3
        assert values['query_exits']['Integer'] == 3
        for entity in ('circle', 'capsule', 'polygon', 'beam'):
            memory = snapshot['attached'][entity]['memory']['values']
            expected = 3 if entity == 'beam' else 1
            assert memory['enters']['Integer'] == expected, entity
            assert memory['exits']['Integer'] == expected, entity
            assert 'bad_order' not in memory, entity
        for entity in ('masked', 'blocked'):
            memory = snapshot['attached'][entity]['memory']['values']
            assert 'enters' not in memory and 'exits' not in memory, entity

    try:
        editor.start(); editor.save(); original = saved()
        sensor_controls(); editor.shot('sensor_controls')
        editor.value(1389, 154, '4'); editor.save()
        excluded = copy.deepcopy(original); collider(excluded)['mask'] = 4
        assert saved() == excluded, 'Mask edit changed other authored properties'
        editor.key('ctrl+z'); editor.save()
        assert saved() == original, 'Mask edit was not one Undo'
        editor.key('ctrl+y'); editor.save()
        assert saved() == excluded
        editor.held_click(100, 166); editor.held_click(677, 46)
        editor.wait(circle_crossed, seconds=10, description='Probe crosses masked sensor')
        time.sleep(0.6)
        r, g, b = pixel(680, 225)
        assert r > 220 and g < 30 and b < 30, 'Masked sensor unexpectedly passed callback proof'
        editor.shot('excluded_trigger')
        editor.held_click(677, 46); editor.save()
        assert saved() == excluded, 'Stop/Save changed authored poses'
        editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':96')
        editor.start(); editor.save()
        assert saved() == excluded, 'Mask was lost on restart'
        sensor_controls(); editor.value(1389, 154, '1'); editor.save()
        assert saved() == original
        editor.held_click(100, 166); editor.held_click(677, 46)
        editor.wait(green, seconds=10, description='Same-tick root query and actor/sensor callbacks')
        editor.shot('callbacks_passed')
        editor.key('F5'); editor.wait(slot.exists, description='Actual F5 game save')
        first = game(); counts(first)
        before = slot.stat().st_mtime_ns
        editor.held_click(677, 46); editor.held_click(677, 46)
        editor.key('F9'); editor.wait(green, seconds=10, description='Actual F9 completed-crossing restore')
        time.sleep(0.4)
        assert green(), 'Restored events were replayed and invalidated live proof'
        editor.key('F5')
        editor.wait(lambda: slot.stat().st_mtime_ns > before, description='Save resumed counters')
        resumed = game(); counts(resumed)
        assert resumed['root']['frame'] > first['root']['frame'], 'Loaded game did not continue'
        editor.shot('loaded_without_replay')
        editor.held_click(677, 46); editor.save()
        assert saved() == original
        assert all((project/path).read_bytes() == content for path, content in sources.items())
        result = dict(passed=True, actual_mask_widgets=True, one_edit_one_undo=True,
                      exact_redo=True, mask_survives_restart=True, masked_trigger_refused=True,
                      actual_same_tick_query_and_callbacks=True, f5_f9_continuation=True,
                      saved_counts_exact=True, no_completed_crossing_replay=True,
                      authored_poses_and_sources_preserved=True, project=str(project),
                      scope='Real Editor input/runtime; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n')
        print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'swept-sensors', 'Mask/callback/save/restart', error)
        if editor.process and editor.process.poll() is None:
            editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
