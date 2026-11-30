#!/usr/bin/env python3
"""Drag real Scene View collider handles, save drafts, cancel and undo/reopen."""
import copy
import json
import math
import os
from pathlib import Path
import shutil
import sys
import tempfile
import tomllib

from task9_editor_games import Editor, REPO, record_failure


def main():
    output = Path(os.environ.get('KILN_COLLIDER_HANDLES_EVIDENCE', REPO/'target/a08-collider-handles')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for stale in (output/'result.json', output/'failure.json'):
        stale.unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/collider_shapes', project)
    manifest = project/'kiln.toml'
    sources = {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')}
    editor = Editor(REPO/'target/debug', project, output/'editor', ':90')

    def saved():
        return tomllib.loads(manifest.read_text())

    def shape(data, entity):
        return next(c['collider']['shape'] for e in data['scenes']['main']['entities']
                    if e['id'] == entity for c in e['components'] if c['type'] == 'Physics')

    def begin(start, points):
        editor.command('mousemove', '--window', editor.window, *start)
        editor.command('mousedown', '1')
        for point in points:
            editor.command('mousemove', '--window', editor.window, *point)

    def release():
        editor.command('mouseup', '1'); editor.save()

    def expect(data, description):
        editor.wait(lambda: saved() == data, description=description)

    try:
        editor.start(); editor.save()
        original = saved()
        editor.held_click(100, 166)
        editor.held_click(548, 114)  # Scene View: Edit Collider.
        editor.shot('capsule_handles')
        begin((539, 414), [(546, 414), (553, 414), (560, 414)])
        editor.key('ctrl+s')  # Keep the primary pointer held during Save.
        expect(original, 'Saving during a preview retains committed scene data')
        editor.shot('preview_saved_original')
        release()
        editor.wait(lambda: math.isclose(shape(saved(), 'capsule')['Capsule']['radius'], 18.0, abs_tol=.1),
                    description='Commit radius from the actual viewport handle')
        capsule = saved()
        expected = copy.deepcopy(original)
        shape(expected, 'capsule')['Capsule']['radius'] = shape(capsule, 'capsule')['Capsule']['radius']
        assert capsule == expected, 'Radius drag changed transforms, body properties or other entities'
        editor.key('ctrl+z'); editor.save(); expect(original, 'One Undo restores the whole radius gesture')
        editor.key('ctrl+y'); editor.save(); expect(capsule, 'Redo restores exact authored radius')

        begin((560, 414), [(571, 414), (581, 414)])
        editor.key('Escape'); release()
        expect(capsule, 'Escape discards radius preview')
        editor.key('ctrl+z'); editor.save(); expect(original, 'Cancelled preview adds no history entry')
        editor.key('ctrl+y'); editor.save(); expect(capsule, 'Original gesture remains redoable')

        editor.held_click(380, 46)  # Snap on, existing grid size 32.
        begin((560, 414), [(568, 414)]); release()
        editor.wait(lambda: shape(saved(), 'capsule')['Capsule']['radius'] == 32.0,
                    description='Viewport radius snaps in local units')
        editor.key('ctrl+z'); editor.save(); expect(capsule, 'Undo snapped shape as one gesture')
        editor.held_click(380, 46)

        begin((522, 351), [(522, 340), (522, 330)]); release()
        editor.wait(lambda: math.isclose(shape(saved(), 'capsule')['Capsule']['half_height'], 22.0, abs_tol=.1),
                    description='Capsule tip edits straight height excluding the radius')
        assert shape(saved(), 'capsule')['Capsule']['radius'] == shape(capsule, 'capsule')['Capsule']['radius']
        editor.key('ctrl+z'); editor.save(); expect(capsule, 'Undo straight height preserves capsule radius')

        editor.held_click(100, 196)
        begin((858, 364), [(858, 354), (858, 343)]); release()
        editor.wait(lambda: math.isclose(shape(saved(), 'polygon')['ConvexPolygon']['vertices'][2][1], 34.0, abs_tol=.1),
                    description='Drag one real convex polygon vertex')
        final = saved()
        expected = copy.deepcopy(capsule)
        shape(expected, 'polygon')['ConvexPolygon']['vertices'][2][1] = shape(final, 'polygon')['ConvexPolygon']['vertices'][2][1]
        assert final == expected, 'Polygon drag changed another vertex, transform or component'
        editor.shot('polygon_vertex_authored')
        editor.key('ctrl+z'); editor.save(); expect(capsule, 'Undo one vertex gesture')
        editor.key('ctrl+y'); editor.save(); expect(final, 'Redo exact vertex coordinates')
        editor.held_click(631, 114)  # Frame (F) uses the collider, not its sprite.
        editor.shot('framed_polygon')
        editor.save(); expect(final, 'Framing changes no authored scene properties')
        assert {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')} == sources
        editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':90')
        editor.start(); editor.save(); expect(final, 'Restart preserves exact authored shapes and other properties')
        editor.shot('reopened')
        result = dict(passed=True, capsule_radius_and_straight_height=True, polygon_vertex=True,
                      local_grid_snap=True, preview_save_retains_committed_data=True,
                      each_drag_one_undo=True, escape_preserves_history=True,
                      transforms_materials_masks_other_entities_scripts_preserved=True,
                      exact_save_restart=True, project=str(project),
                      scope='Real Scene View; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n')
        print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'collider-handles', 'Scene View/save/restart', error)
        if editor.process and editor.process.poll() is None:
            editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
