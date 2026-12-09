#!/usr/bin/env python3
"""Real control drafts/history/restart and settings gameplay input in the editor."""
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
    output = Path(os.environ.get('KILN_CONTROLS_EVIDENCE', REPO/'target/a09-controls-editor')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for name in ('result.json', 'failure.json'):
        (output/name).unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/settings_controls_2d', project)
    manifest = project/'kiln.toml'; slot = project/'.kiln-save/slot_0.json'
    sources = {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')}
    editor = Editor(REPO/'target/debug', project, output/'editor', ':98')

    def saved():
        return tomllib.loads(manifest.read_text())

    def widget(data, name):
        return next(w for w in data['ui']['screens']['settings']['widgets'] if w['id'] == name)

    def inspector():
        editor.panel(80, 631); editor.enlarge()
        editor.held_click(80, 235); editor.held_click(99, 294)
        editor.held_click(306, 403); editor.held_click(100, 458)

    def save_game():
        before = slot.stat().st_mtime_ns if slot.exists() else 0
        editor.key('F5')
        editor.wait(lambda: slot.exists() and slot.stat().st_mtime_ns > before,
                    description='Actual F5 settings save')
        return json.loads(json.loads(slot.read_text())['data'])

    def values(s, speed, tint):
        assert s['game_data']['speed']['Float'] == speed
        assert s['game_data']['tint']['Boolean'] == tint
        fields = {w['id']: w for w in s['ui']['widgets']['settings']}
        assert fields['speed']['slider_value'] == speed
        assert fields['tint']['checked'] == tint
        assert s['attached']['ui']['memory']['values']['starts']['Integer'] == 1

    def hero_x(s):
        return next(c['x'] for e in s['scene']['entities'] if e['id'] == 'hero'
                    for c in e['components'] if c['type'] == 'Transform')

    def green():
        _, _, pixels = editor.frame()
        return sum(pixels[i] < 30 and pixels[i+1] > 220 and pixels[i+2] < 30
                   for i in range(0, len(pixels), 3)) >= 1024

    try:
        editor.start(); editor.save(); original = saved()
        inspector(); editor.save()
        assert saved() == original, 'Opening properties changed authored data/colors'
        editor.value(300, 779, '60'); editor.save()
        assert saved() == original, 'Draft leaked into Save before Apply'
        editor.held_click(192, 807); editor.save(); assert saved() == original
        editor.value(70, 779, '130'); editor.held_click(85, 807); editor.save()
        assert saved() == original, 'Invalid range published'
        editor.shot('invalid_range_refused'); editor.held_click(190, 807)
        editor.value(138, 779, '150'); editor.value(300, 779, '60')
        editor.held_click(85, 807); editor.save()
        changed = copy.deepcopy(original)
        widget(changed, 'speed')['slider'].update(maximum=150.0, value=60.0)
        assert saved() == changed, 'Apply did not publish exact slider-only change'
        editor.held_click(60, 207); editor.save(); assert saved() == original
        editor.held_click(130, 207); editor.save(); assert saved() == changed
        editor.shot('applied_one_undo_exact_redo')
        editor.held_click(1085, 102); editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':98')
        editor.start(); editor.save(); assert saved() == changed
        inspector(); editor.value(138, 779, '120'); editor.value(300, 779, '40')
        editor.held_click(85, 807); editor.save(); assert saved() == original
        # Both Add buttons use normal authoring/history, without leaving demo debris.
        for x, kind in ((263, 'Slider'), (323, 'Toggle')):
            editor.held_click(x, 375); editor.save()
            added = saved()['ui']['screens']['settings']['widgets']
            assert len(added) == len(original['ui']['screens']['settings']['widgets'])+1
            assert added[-1]['kind'] == kind
            editor.held_click(60, 207); editor.save(); assert saved() == original
        editor.held_click(1085, 102); editor.held_click(280, 78)
        editor.held_click(677, 46)
        initial = save_game(); values(initial, 40.0, False)
        editor.key('End')
        for _ in range(3): editor.press('Left', .05)
        editor.key('Down'); editor.command('keydown', 'space')
        time.sleep(.2)
        first = save_game(); values(first, 90.0, True)
        repeated = save_game(); values(repeated, 90.0, True)
        assert repeated['attached']['ui']['memory']['values']['tint_events']['Integer'] == 1
        assert first['root']['values']['fire']['Boolean'] is False
        assert first['root']['values']['axis']['Float'] == 0.0
        assert hero_x(first) == 40.0
        editor.command('keyup', 'space'); editor.shot('saved_settings')
        editor.key('F9'); time.sleep(.25)
        loaded = save_game(); values(loaded, 90.0, True)
        assert loaded['attached']['ui']['memory']['values']['speed_events'] == first['attached']['ui']['memory']['values']['speed_events']
        editor.key('Down'); editor.key('Return')
        editor.wait(green, description='Speed 90 and blue toggle affect live gameplay')
        hud = save_game(); assert hud['ui']['active'] == 'hud'
        editor.press('Right', .5)
        moved = save_game(); assert hero_x(moved) > hero_x(hud)+20
        editor.shot('settings_drive_gameplay')
        editor.key('Escape'); values(save_game(), 90.0, True)
        for name, snapshot in (('selected', first), ('loaded', loaded), ('gameplay', moved)):
            (output/(name+'.json')).write_text(json.dumps(snapshot, indent=2)+'\n')
        editor.held_click(677, 46); editor.save(); assert saved() == original
        assert all((project/path).read_bytes() == content for path, content in sources.items())
        log = (editor.output/'editor.log').read_text()
        assert not any(e in log for e in ('panicked', 'Validation Error', 'scene script failed')), log[-4000:]
        result = dict(passed=True, actual_slider_toggle_add=True, inspecting_preserves_exact_colors=True,
                      drafts_do_not_publish=True, invalid_apply_atomic=True, cancel=True,
                      one_apply_one_undo=True, exact_redo=True, reopen=True, actual_f5_f9=True,
                      held_space_once=True, modal_gameplay_capture=True, speed_drives_movement=True,
                      authored_document_and_sources_preserved=True, project=str(project),
                      scope='Linux Xvfb/software graphics; actual editor widgets and input')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n'); print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'ui-controls', 'Draft/history/restart and settings gameplay', error)
        if editor.process and editor.process.poll() is None: editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
