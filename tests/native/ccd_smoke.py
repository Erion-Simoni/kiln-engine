#!/usr/bin/env python3
"""Toggle actual Full CCD controls, prove runtime impact behavior and reopen."""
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
    output = Path(os.environ.get('KILN_CCD_EVIDENCE', REPO/'target/a08-ccd-editor')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for name in ('result.json', 'failure.json'):
        (output/name).unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/ccd_2d', project)
    manifest = project/'kiln.toml'
    source = (project/'scripts/main.ks').read_bytes()
    editor = Editor(REPO/'target/debug', project, output/'editor', ':95')

    def saved():
        return tomllib.loads(manifest.read_text())

    def body(data):
        return next(c['body'] for e in data['scenes']['main']['entities'] if e['id'] == 'circle'
                    for c in e['components'] if c['type'] == 'Physics')

    def select():
        editor.held_click(100, 166)
        editor.command('mousemove', '--window', editor.window, 1320, 500)
        editor.command('click', '--repeat', '20', '--delay', '40', '5')

    def pixel(x, y):
        width, height, pixels = editor.frame()
        assert (width, height) == (1440, 900)
        return pixels[(y*width+x)*3:(y*width+x)*3+3]

    def green():
        r, g, b = pixel(690, 225)
        return g > 220 and r < 30 and b < 30

    def ordinary_crossed():
        r, g, b = pixel(858, 540)
        return r > 240 and 130 < g < 230 and b < 150

    try:
        editor.start(); editor.save(); original = saved()
        assert body(original)['ccd_enabled'] is True
        select(); editor.shot('full_ccd_control')
        editor.held_click(1162, 270); editor.save()
        disabled = copy.deepcopy(original); body(disabled)['ccd_enabled'] = False
        assert saved() == disabled, 'Checkbox changed more than the CCD flag'
        editor.key('ctrl+z'); editor.save()
        assert saved() == original, 'CCD toggle was not one Undo'
        editor.key('ctrl+y'); editor.save()
        assert saved() == disabled, 'CCD Redo differs'
        editor.held_click(677, 46)
        editor.wait(ordinary_crossed, seconds=10, description='Ordinary body crosses moving barrier')
        time.sleep(0.6)
        r, g, b = pixel(690, 225)
        assert r > 220 and g < 30 and b < 30, 'Disabled circle unexpectedly passed CCD proof'
        editor.shot('disabled_circle_crosses')
        editor.held_click(1162, 270)
        assert saved() == disabled, 'Play edited authored settings'
        editor.held_click(677, 46); editor.save()
        assert saved() == disabled, 'Stop/Save published dynamic poses'
        editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':95')
        editor.start(); editor.save()
        assert saved() == disabled, 'Explicit false was lost on restart'
        select(); editor.shot('reopened_disabled')
        editor.held_click(1162, 270); editor.save()
        assert saved() == original, 'Re-enabling CCD changed other authored fields'
        editor.held_click(677, 46)
        editor.wait(green, seconds=10, description='Full CCD circle/capsule/polygon impacts and contacts')
        assert ordinary_crossed(), 'Comparison no longer crosses the moving barrier'
        editor.shot('full_ccd_impacts')
        editor.held_click(677, 46); editor.save()
        assert saved() == original
        assert (project/'scripts/main.ks').read_bytes() == source
        result = dict(passed=True, actual_checkbox=True, one_toggle_one_undo=True,
                      exact_redo=True, explicit_false_survives_restart=True,
                      disabled_projectile_fails_course=True, reenabled_course_passes=True,
                      ordinary_comparison_crosses=True, play_stop_save_isolated=True,
                      source_unchanged=True, project=str(project),
                      scope='Real Editor widgets/runtime; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n')
        print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'ccd', 'Inspector/runtime/restart', error)
        if editor.process and editor.process.poll() is None:
            editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
