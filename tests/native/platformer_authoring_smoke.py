#!/usr/bin/env python3
"""Tune controller drafts/history, create a starter, then jump/drop and reopen."""
import copy
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import tomllib

from task9_editor_games import Editor, REPO, record_failure


def main():
    output = Path(os.environ.get('KILN_CONTROLLER_EVIDENCE', REPO/'target/a08-controller-authoring')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for name in ('result.json', 'failure.json', 'export-catalog.json'):
        (output/name).unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/platforms_2d', project)
    manifest = project/'kiln.toml'
    sources = {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')}
    editor = Editor(REPO/'target/debug', project, output/'editor', ':94')

    def saved():
        return tomllib.loads(manifest.read_text())

    def script(data):
        return next(c for e in data['scenes']['main']['entities'] if e['id'] == 'player'
                    for c in e['components'] if c['type'] == 'Script')

    def bottom():
        editor.command('mousemove', '--window', editor.window, 1320, 300)
        editor.command('click', '--repeat', '20', '--delay', '40', '5')

    def settings():
        bottom()
        editor.command('click', '--repeat', '3', '--delay', '80', '4')

    def hero_y():
        width, height, pixels = editor.frame()
        assert (width, height) == (1440, 900)
        rows = [y for y in range(170, 667) for x in range(925, 970)
                if pixels[(y*width+x)*3] > 200 and pixels[(y*width+x)*3+1] > 210
                and pixels[(y*width+x)*3+2] < 130]
        assert rows, 'Yellow controller character is missing'
        return sum(rows)/len(rows)

    def green():
        width, _, pixels = editor.frame()
        r, g, b = pixels[(225*width+690)*3:(225*width+690)*3+3]
        return g > 220 and r < 30 and b < 30

    try:
        editor.start(); editor.save(); original = saved()
        editor.held_click(100, 254); settings(); editor.shot('controller_settings')
        editor.value(1292, 217, '42'); editor.save()
        assert saved() == original, 'Save published a controller draft'
        editor.shot('pending_draft')
        editor.held_click(1300, 554); editor.save()
        assert saved() == original, 'Cancel published controller settings'
        editor.value(1292, 217, '42'); editor.value(1292, 329, '0.2')
        editor.value(1292, 497, '8'); editor.held_click(1162, 525)
        editor.held_click(1210, 554); editor.save()
        applied = copy.deepcopy(original)
        script(applied)['properties'].update(speed=42.0, coyote_time=0.2, one_way_mask=8.0, carry_platforms=0.0)
        assert saved() == applied, 'Apply changed source/path/custom properties or missed settings'
        editor.key('ctrl+z'); editor.save()
        assert saved() == original, 'Apply was not one Undo entry'
        editor.key('ctrl+y'); editor.save()
        assert saved() == applied, 'Controller Redo differs'
        editor.held_click(1210, 583); editor.held_click(1210, 554); editor.save()
        defaults = script(saved())
        assert defaults['path'] == script(original)['path']
        for name, value in dict(speed=120.0, jump_speed=220.0, gravity=700.0,
                                max_fall_speed=500.0, coyote_time=0.1,
                                one_way_mask=0.0, carry_platforms=1.0, mode=3.0).items():
            assert defaults['properties'][name] == value, f'Defaults lost {name}'
        editor.key('ctrl+z'); editor.save()
        assert saved() == applied, 'Defaults did not preserve one-command history'
        editor.value(1292, 217, '66')
        editor.held_click(100, 166); editor.held_click(100, 254)
        editor.held_click(1210, 554); editor.save()
        assert saved() == applied, 'Returning to selection retained a stale draft'
        bottom(); editor.held_click(1200, 483); editor.save()
        detached = saved()
        assert all(c['type'] != 'Script' for e in detached['scenes']['main']['entities']
                   if e['id'] == 'player' for c in e['components'])
        editor.shot('ready_to_create')
        editor.held_click(1240, 433)
        # Creation opens source. Focus Inspector before the project Save shortcut.
        editor.held_click(1180, 78); editor.save(); created = saved()
        controller = script(created)
        assert controller['path'] == 'scripts/platformer.ks'
        assert controller['properties']['__kiln_platformer'] == 1.0
        starter = (project/controller['path']).read_bytes()
        assert starter == (REPO/'kiln-editor/src/platformer_starter.ks').read_bytes()
        editor.key('ctrl+z'); editor.save()
        assert saved() == detached and (project/controller['path']).read_bytes() == starter
        editor.key('ctrl+y'); editor.save()
        assert saved() == created, 'Starter attachment Redo differs'
        settings(); editor.shot('created_controller')
        editor.value(1292, 243, '48'); editor.value(1292, 271, '300')
        editor.value(1292, 299, '600'); editor.value(1292, 523, '4')
        editor.held_click(1210, 579); editor.save()
        final = copy.deepcopy(created)
        script(final)['properties'].update(speed=48.0, jump_speed=300.0, gravity=600.0, one_way_mask=4.0)
        assert saved() == final, 'New starter settings were not applied exactly'
        editor.held_click(677, 46)
        editor.wait(green, seconds=20, description='Original automatic platform proof with new controller')
        baseline = hero_y(); shelf = baseline-63.0*2.1
        editor.command('keydown', 'Up')
        editor.wait(lambda: hero_y() < baseline-145, seconds=5, description='Starter Up passes through shelf')
        editor.shot('starter_jumps')
        editor.wait(lambda: abs(hero_y()-shelf) < 3, seconds=5, description='Starter lands with Up held')
        for _ in range(3):
            editor.command('mousemove', '--window', editor.window, 1000, 500)
            assert abs(hero_y()-shelf) < 3, 'Held Up retriggered'
        editor.command('keyup', 'Up'); editor.command('keydown', 'Down')
        editor.wait(lambda: hero_y() > shelf+30, seconds=5, description='Starter Down drops through shelf')
        editor.command('keyup', 'Down')
        editor.wait(lambda: abs(hero_y()-baseline) < 3, seconds=5, description='Starter stops on solid floor')
        editor.shot('starter_drops')
        editor.held_click(677, 46); editor.save()
        assert saved() == final, 'Stop/Save published controller poses or state'
        assert all((project/path).read_bytes() == content for path, content in sources.items())
        assert (project/controller['path']).read_bytes() == starter
        editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':94')
        editor.start(); editor.save()
        assert saved() == final, 'Controller settings changed on restart'
        editor.shot('reopened')
        case = next(c for c in json.loads((REPO/'tests/exports/scenarios.json').read_text())['cases']
                    if c['id'] == 'platforms_2d')
        case.update(id='platformer_authored', project=project.relative_to(REPO).as_posix(),
                    evidence={b: f'target/a08-controller-{b}' for b in ('native', 'browser')})
        (output/'export-catalog.json').write_text(json.dumps(dict(version=1, cases=[case]), indent=2)+'\n')
        result = dict(passed=True, pending_save_and_cancel_isolated=True, one_apply_one_undo=True,
                      exact_redo=True, defaults_preserve_custom_properties=True,
                      selection_discards_draft=True, actual_starter_creation=True,
                      attachment_undo_retains_source=True, actual_up_jump_and_held_landing=True,
                      actual_down_drop_to_solid_floor=True, original_sources_unchanged=True,
                      exact_stop_save_restart=True, project=str(project),
                      scope='Real Editor widgets and input; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n')
        print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'platformer-authoring', 'Inspector/create/input/restart', error)
        if editor.process and editor.process.poll() is None:
            editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
