#!/usr/bin/env python3
"""Exercise actual jump-through/landing/drop input and preserve authored platforms."""
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import tomllib
from task9_editor_games import Editor, REPO, record_failure


def main():
    output = Path(os.environ.get('KILN_PLATFORMS_EVIDENCE', REPO/'target/a08-platforms-editor')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for stale in (output/'result.json', output/'failure.json'):
        stale.unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/platforms_2d', project)
    manifest = project/'kiln.toml'
    sources = {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')}
    editor = Editor(REPO/'target/debug', project, output/'editor', ':93')

    def saved():
        return tomllib.loads(manifest.read_text())

    def frame():
        width, height, pixels = editor.frame()
        assert (width, height) == (1440, 900)
        return width, pixels

    def green():
        width, pixels = frame()
        r, g, b = pixels[(225*width+690)*3:(225*width+690)*3+3]
        return g > 220 and r < 30 and b < 30

    def hero_y():
        width, pixels = frame()
        rows = []
        for y in range(170, 667):
            for x in range(925, 970):
                r, g, b = pixels[(y*width+x)*3:(y*width+x)*3+3]
                if r > 200 and g > 210 and b < 130:
                    rows.append(y)
        if not rows:
            raise AssertionError('Manual yellow character is missing from the viewport')
        return sum(rows)/len(rows)

    try:
        editor.start(); editor.save(); original = saved()
        editor.shot('authored_platforms')
        assert not green(), 'Platform proof passed before Play'
        editor.held_click(677, 46)
        editor.wait(green, seconds=20, description='Actual carrying/lift/jump-through/drop scene proof')
        baseline = hero_y()
        shelf_y = baseline-63.0*2.1
        editor.command('keydown', 'space')
        editor.wait(lambda: hero_y() < baseline-145, seconds=5,
                    description='Space passes upward through the one-way shelf')
        editor.shot('jumped_above_shelf')
        editor.wait(lambda: abs(hero_y()-shelf_y) < 3, seconds=5,
                    description='Descending character lands on the one-way top')
        for _ in range(3):
            editor.command('mousemove', '--window', editor.window, 1000, 500)
            assert abs(hero_y()-shelf_y) < 3, 'Held Space retriggered on the shelf'
        editor.command('keyup', 'space'); editor.shot('landed_on_shelf')
        editor.command('keydown', 'Down')
        editor.wait(lambda: hero_y() > shelf_y+30, seconds=5,
                    description='Down drops through the one-way shelf')
        editor.command('keyup', 'Down')
        editor.wait(lambda: abs(hero_y()-baseline) < 3, seconds=5,
                    description='Drop remains below the shelf and stops on solid floor')
        editor.shot('dropped_to_solid_floor')
        assert saved() == original, 'Play published runtime poses or support state'
        editor.held_click(677, 46); editor.save()
        assert saved() == original, 'Stop/Save changed platform velocities, masks or properties'
        assert {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')} == sources
        editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':93')
        editor.start(); editor.save()
        assert saved() == original, 'Restart changed the authored platform project'
        editor.shot('reopened')
        result = dict(passed=True, automatic_carry_lift_landing_drop_proof=True,
                      actual_space_passes_upward=True, one_way_top_landing=True,
                      actual_down_drop_reaches_solid_floor=True, held_jump_never_repeats=True,
                      exact_stop_save_restart=True, scripts_unchanged=True, project=str(project),
                      scope='Real Editor Play/input; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n')
        print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'platforms-2d', 'Editor input/save/restart', error)
        if editor.process and editor.process.poll() is None:
            editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
