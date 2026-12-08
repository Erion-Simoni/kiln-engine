#!/usr/bin/env python3
"""Author angular velocity, jump off a rotor and verify actual F5/F9 support state."""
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
    output = Path(os.environ.get('KILN_ANGULAR_EVIDENCE', REPO/'target/a08-angular-editor')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for name in ('result.json', 'failure.json'):
        (output/name).unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/rotating_platforms_2d', project)
    manifest = project/'kiln.toml'; slot = project/'.kiln-save/slot_0.json'
    sources = {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')}
    editor = Editor(REPO/'target/debug', project, output/'editor', ':97')

    def saved():
        return tomllib.loads(manifest.read_text())

    def component(data, entity, kind):
        scene = data['scene'] if 'scene' in data else data['scenes']['main']
        return next(c for e in scene['entities'] if e['id'] == entity
                    for c in e['components'] if c['type'] == kind)

    def controls():
        editor.held_click(100, 254)
        editor.command('mousemove', '--window', editor.window, 1320, 500)
        editor.command('click', '--repeat', '20', '--delay', '40', '5')
        editor.command('click', '--repeat', '3', '--delay', '80', '4')

    def green():
        width, height, pixels = editor.frame(); assert (width, height) == (1440, 900)
        r, g, b = pixels[(225*width+690)*3:(225*width+690)*3+3]
        return g > 220 and r < 30 and b < 30

    def hero_y():
        width, height, pixels = editor.frame(); assert (width, height) == (1440, 900)
        rows = [y for y in range(220, 667) for x in range(435, 535)
                if pixels[(y*width+x)*3] > 200 and pixels[(y*width+x)*3+1] > 210
                and pixels[(y*width+x)*3+2] < 130]
        assert rows, 'Yellow manual capsule is missing'
        return sum(rows)/len(rows)

    def save_game():
        before = slot.stat().st_mtime_ns if slot.exists() else 0
        editor.key('F5')
        editor.wait(lambda: slot.exists() and slot.stat().st_mtime_ns > before,
                    description='Actual F5 game save')
        return json.loads(json.loads(slot.read_text())['data'])

    def support(snapshot):
        state = snapshot['attached']['rider']['memory']['values']['__kiln_platformer:rider']['Dictionary']
        assert state['support_source']['Text'] == 'rotor'
        assert state['grounded']['Boolean'] is True
        for entity in ('rider', 'jumper', 'player'):
            assert abs(component(snapshot, entity, 'Transform')['rotation']) < 0.000001
        assert component(snapshot, 'rotor', 'Transform')['rotation'] > 0.1

    try:
        editor.start(); editor.save(); original = saved()
        controls(); editor.shot('angular_velocity_control')
        editor.value(1277, 219, '0'); editor.save()
        stopped = copy.deepcopy(original)
        component(stopped, 'rotor', 'Physics')['body']['angular_velocity'] = 0.0
        assert saved() == stopped, 'Angular edit changed other authored fields'
        editor.key('ctrl+z'); editor.save(); assert saved() == original
        editor.key('ctrl+y'); editor.save(); assert saved() == stopped
        editor.held_click(100, 226); editor.held_click(677, 46)
        time.sleep(3.0)
        disabled = save_game()
        assert disabled['root']['values']['ticks']['Integer'] >= 130
        assert 'angular_carried' not in disabled['game_data']
        assert disabled['game_data']['angular_jumped']['Boolean'] is True
        assert component(disabled, 'rotor', 'Transform')['rotation'] == 0.0
        assert not green(), 'Stationary support unexpectedly passed angular proof'
        editor.shot('stationary_support_refused')
        editor.held_click(677, 46); editor.save(); assert saved() == stopped
        editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':97')
        editor.start(); editor.save(); assert saved() == stopped
        controls(); editor.value(1277, 219, '0.1'); editor.save(); assert saved() == original
        editor.held_click(100, 226); editor.held_click(677, 46)
        editor.wait(green, seconds=15, description='Actual angular carry and automatic jump/detachment proof')
        editor.shot('angular_carry_passed')
        baseline = hero_y(); editor.command('keydown', 'space')
        editor.wait(lambda: hero_y() < baseline-50, seconds=5, description='Space jumps upright off rotating support')
        editor.shot('manual_jump'); editor.command('keyup', 'space')
        first = save_game(); support(first)
        editor.key('F9'); time.sleep(0.4)
        resumed = save_game(); support(resumed)
        assert resumed['root']['frame'] > first['root']['frame']
        assert green()
        editor.shot('loaded_rotating_support')
        editor.held_click(677, 46); editor.save(); assert saved() == original
        assert all((project/path).read_bytes() == content for path, content in sources.items())
        result = dict(passed=True, actual_angular_velocity_control=True, one_edit_one_undo=True,
                      exact_redo=True, zero_rate_survives_restart=True, stationary_support_fails_proof=True,
                      rotating_support_passes_proof=True, actual_space_jump=True,
                      upright_characters=True, f5_f9_support_continuation=True,
                      authored_poses_and_sources_preserved=True, project=str(project),
                      scope='Real Editor input/runtime; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n'); print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'rotating-platforms', 'Angular control/input/save/restart', error)
        if editor.process and editor.process.poll() is None: editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
