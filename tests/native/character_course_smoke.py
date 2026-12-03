#!/usr/bin/env python3
"""Run the saved kinematic course in actual Editor Play and preserve authored poses."""
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import tomllib

from task9_editor_games import Editor, REPO, record_failure


def main():
    output = Path(os.environ.get('KILN_CHARACTER_COURSE_EVIDENCE', REPO/'target/a08-character-editor')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for stale in (output/'result.json', output/'failure.json'):
        stale.unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/character_course', project)
    manifest = project/'kiln.toml'
    sources = {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')}
    editor = Editor(REPO/'target/debug', project, output/'editor', ':91')

    def saved():
        return tomllib.loads(manifest.read_text())

    def marker_is_green():
        width, height, pixels = editor.frame()
        assert (width, height) == (1440, 900)
        r, g, b = pixels[(225*width+690)*3:(225*width+690)*3+3]
        return g > 220 and r < 30 and b < 30

    try:
        editor.start(); editor.save()
        original = saved()
        editor.held_click(100, 166)
        editor.shot('authored_course')
        assert not marker_is_green(), 'Course marker passed before Play'
        editor.held_click(677, 46)
        editor.wait(marker_is_green, seconds=20, description='Actual Editor Play completes stairs/ramp/sensor/mask/wall checks')
        editor.shot('course_passed_in_play')
        assert saved() == original, 'Play published simulated character poses to the manifest'
        editor.held_click(677, 46); editor.save()
        assert saved() == original, 'Stopping Play changed authored geometry or properties'
        assert not marker_is_green(), 'Stopping Play retained the simulated marker'
        editor.shot('authored_pose_restored')
        assert {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')} == sources
        editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':91')
        editor.start(); editor.save()
        assert saved() == original, 'Restart changed the authored course'
        editor.shot('reopened')
        result = dict(passed=True, real_editor_play_completes_course=True,
                      stop_restores_authored_geometry=True, play_does_not_publish_poses=True,
                      exact_save_restart=True, scripts_unchanged=True, project=str(project),
                      scope='Real Editor Play; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n')
        print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'character-course', 'Editor Play/save/restart', error)
        if editor.process and editor.process.poll() is None:
            editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
