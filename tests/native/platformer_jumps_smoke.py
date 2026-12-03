#!/usr/bin/env python3
"""Exercise real platformer jump input and restore authored poses after Editor Play."""
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import tomllib
from task9_editor_games import Editor, REPO, record_failure


def main():
    output = Path(os.environ.get('KILN_PLATFORMER_JUMPS_EVIDENCE', REPO/'target/a08-platformer-editor')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for stale in (output/'result.json', output/'failure.json'):
        stale.unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/platformer_jumps', project)
    manifest = project/'kiln.toml'
    sources = {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')}
    editor = Editor(REPO/'target/debug', project, output/'editor', ':92')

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
            for x in range(960, 1020):
                r, g, b = pixels[(y*width+x)*3:(y*width+x)*3+3]
                if r > 200 and g > 160 and b < 130:
                    rows.append(y)
        if not rows:
            raise AssertionError('Manual yellow character is missing from the viewport')
        return sum(rows)/len(rows)

    try:
        editor.start(); editor.save()
        original = saved()
        editor.shot('authored_jump_course')
        assert not green(), 'Proof marker passed before Play'
        editor.held_click(677, 46)
        editor.wait(green, seconds=20, description='Real coyote/buffer/cut/held-edge scene proof')
        baseline = hero_y()
        editor.command('keydown', 'space')
        editor.wait(lambda: hero_y() < baseline-20, description='Actual Space press launches the manual character')
        editor.shot('space_held_jump')
        editor.wait(lambda: hero_y() > baseline-3, seconds=5, description='Held-input jump lands normally')
        for _ in range(4):
            editor.command('mousemove', '--window', editor.window, 980, 500)
            assert hero_y() > baseline-3, 'Holding Space automatically jumped again after landing'
        editor.command('keyup', 'space'); editor.command('keydown', 'space')
        editor.wait(lambda: hero_y() < baseline-20, description='Release and repress rearms the jump edge')
        editor.command('keyup', 'space')
        editor.wait(lambda: hero_y() > baseline-3, seconds=5, description='Released short jump returns to ground')
        editor.shot('course_and_manual_input_passed')
        assert saved() == original, 'Play published simulated poses/controller state to the project'
        editor.held_click(677, 46); editor.save()
        assert saved() == original, 'Stop/Save changed authored geometry or Script properties'
        assert {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')} == sources
        editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':92')
        editor.start(); editor.save()
        assert saved() == original, 'Reopen changed the authored platformer project'
        editor.shot('reopened')
        result = dict(passed=True, coyote_buffer_cut_and_held_proof=True,
                      actual_space_input_jumps=True, held_input_never_bunny_hops=True,
                      release_repress_rearms=True, stop_save_restart_preserve_authored_data=True,
                      scripts_unchanged=True, project=str(project),
                      scope='Real Editor Play/input; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n')
        print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'platformer-jumps', 'Editor input/save/restart', error)
        if editor.process and editor.process.poll() is None:
            editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
