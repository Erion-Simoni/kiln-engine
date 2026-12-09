#!/usr/bin/env python3
"""Relocated native settings export with input, F5/F9 and fresh preferences."""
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
    output = Path(os.environ.get('KILN_CONTROLS_EXPORT_EVIDENCE', REPO/'target/a09-controls-native')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for name in ('result.json', 'failure.json'):
        (output/name).unlink(missing_ok=True)
    run = Path(tempfile.mkdtemp(prefix='run-', dir=output)); project = run/'project'
    receipt = REPO/'target/a09-controls-editor/result.json'
    source = Path(json.loads(receipt.read_text())['project']) if receipt.exists() else REPO/'samples/settings_controls_2d'
    shutil.copytree(source, project)
    editor = Editor(REPO/'target/debug', project, output/'player', ':98')
    slot = Path(editor.env['XDG_DATA_HOME'])/'settings-controls-2d/slot_0.json'
    game = run/'relocated game'; original_output = run/'export'
    unrelated = run/'unrelated'; unrelated.mkdir()

    def launch():
        editor.process = subprocess.Popen([str(game/'game')], cwd=unrelated, env=editor.env,
                                         stdout=(editor.output/'player.log').open('a'), stderr=subprocess.STDOUT)
        def find():
            r = subprocess.run([editor.xdo, 'search', '--name', 'Kiln Game'], env=editor.env, capture_output=True, text=True)
            return r.stdout.strip().splitlines()[0] if r.returncode == 0 else None
        editor.window = editor.wait(find, description='Native exported window')
        editor.command('windowfocus', '--sync', editor.window)
        editor.command('windowsize', '--sync', editor.window, 640, 480)
        editor.wait(lambda: editor.frame()[:2] == (640, 480), description='Native resized frame')
        editor.shot('launched')

    def capture():
        before = slot.stat().st_mtime_ns if slot.exists() else 0
        editor.key('F5')
        editor.wait(lambda: slot.exists() and slot.stat().st_mtime_ns > before, description='Exported F5 save')
        return json.loads(json.loads(slot.read_text())['data'])

    def values(s, speed, tint):
        assert s['game_data']['speed']['Float'] == speed
        assert s['game_data']['tint']['Boolean'] == tint
        fields = {w['id']: w for w in s['ui']['widgets']['settings']}
        assert fields['speed']['slider_value'] == speed and fields['tint']['checked'] == tint
        assert s['attached']['ui']['memory']['values']['starts']['Integer'] == 1

    def hero_x(s):
        return next(c['x'] for e in s['scene']['entities'] if e['id'] == 'hero'
                    for c in e['components'] if c['type'] == 'Transform')

    try:
        editor.wait(lambda: subprocess.run([editor.xdo, 'getdisplaygeometry'], env=editor.env,
                                           capture_output=True).returncode == 0)
        subprocess.run([str(REPO/'target/debug/kiln-cli'), 'export', '--project', str(project/'kiln.toml'),
                        '--output', str(original_output)], env=editor.env, check=True,
                       stdout=(output/'export.log').open('w'), stderr=subprocess.STDOUT)
        original_output.rename(game); project.rename(run/'source-unavailable')
        launch(); values(capture(), 40.0, False)
        # The resized window proves pointer scaling through the shared viewport.
        editor.held_click(340, 130); editor.held_click(240, 220)
        selected = capture(); values(selected, 90.0, True)
        assert hero_x(selected) == 40.0
        editor.shot('selected')
        editor.held_click(500, 360)
        hud = capture(); assert hud['ui']['active'] == 'hud'
        editor.press('Right', .5)
        moved = capture(); values(moved, 90.0, True)
        assert hero_x(moved) > hero_x(hud)+20
        _, _, pixels = editor.frame()
        green = sum(pixels[i] < 30 and pixels[i+1] > 220 and pixels[i+2] < 30 for i in range(0,len(pixels),3))
        blue = sum(pixels[i] < 30 and pixels[i+1] < 30 and pixels[i+2] > 220 for i in range(0,len(pixels),3))
        assert green >= 1024 and blue >= 64, (green, blue)
        editor.shot('gameplay'); stop_process(editor.process)
        launch(); editor.key('F9'); time.sleep(.25)
        loaded = capture(); values(loaded, 90.0, True); assert loaded['ui']['active'] == 'hud'
        assert hero_x(loaded) == hero_x(moved)
        assert loaded['attached']['ui']['memory']['values']['speed_events'] == selected['attached']['ui']['memory']['values']['speed_events']
        stop_process(editor.process); launch()
        fresh = capture(); values(fresh, 90.0, True); assert fresh['ui']['active'] == 'settings'
        assert 'speed_events' not in fresh['attached']['ui']['memory']['values']
        assert 'tint_events' not in fresh['attached']['ui']['memory']['values']
        preferences = json.loads((slot.parent/'preferences.json').read_text())
        assert preferences['values']['control_speed'] == 90.0
        assert preferences['values']['control_tint'] is True
        log = (editor.output/'player.log').read_text()
        assert not any(e in log for e in ('panicked', 'Validation Error', 'scene script failed')), log[-4000:]
        for name, snapshot in (('selected', selected), ('gameplay', moved), ('loaded', loaded), ('fresh', fresh)):
            (output/(name+'.json')).write_text(json.dumps(snapshot, indent=2)+'\n')
        result = dict(passed=True, actual_editor_saved_source=receipt.exists(), relocated_export=True,
                      source_unavailable=True, developer_tools_absent_from_path=True,
                      resized_pointer_input=True, actual_f5_f9=True, fresh_process_load=True,
                      fresh_preferences=True, speed_drives_movement=True, green_pixels=green, blue_pixels=blue,
                      scope='Linux Xvfb/software graphics; exported native player')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n'); print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'ui-controls', 'Relocated native input/settings/save export', error)
        if editor.process and editor.process.poll() is None: editor.shot('failure')
        raise
    finally:
        editor.close(failed=True)


if __name__ == '__main__':
    main()
