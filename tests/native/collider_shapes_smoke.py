#!/usr/bin/env python3
"""Author saved capsule/polygon geometry through the real Inspector and restart."""
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import tomllib
from task9_editor_games import Editor, REPO, record_failure


def main():
    output = Path(os.environ.get('KILN_COLLIDER_SHAPES_EVIDENCE', REPO/'target/a08-collider-authoring')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for stale in (output/'result.json', output/'failure.json'):
        stale.unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/collider_shapes', project)
    manifest = project/'kiln.toml'
    sources = {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')}
    editor = Editor(REPO/'target/debug', project, output/'editor', ':89')

    def saved():
        return tomllib.loads(manifest.read_text())

    def shape():
        return next(c['collider']['shape'] for e in saved()['scenes']['main']['entities']
                    if e['id'] == 'capsule' for c in e['components'] if c['type'] == 'Physics')

    try:
        editor.start(); editor.save()
        original = saved()
        editor.held_click(100, 166)
        editor.shot('original_shape_outlines')
        editor.command('mousemove', '--window', editor.window, 1320, 640,
                       'click', '--repeat', '5', '--delay', '100', '5')
        editor.value(1190, 466, '10'); editor.save()
        capsule = {'Capsule': {'half_height': 12.0, 'radius': 10.0}}
        editor.wait(lambda: shape() == capsule, description='Save an Inspector-edited capsule radius')
        editor.shot('capsule_radius_authored')
        editor.held_click(1210, 439); editor.save()
        editor.wait(lambda: 'ConvexPolygon' in shape(), description='Choose a saved convex polygon')
        triangle = shape()
        editor.key('ctrl+z'); editor.save()
        editor.wait(lambda: shape() == capsule, description='Undo polygon selection preserves capsule dimensions')
        editor.key('ctrl+y'); editor.save()
        editor.wait(lambda: shape() == triangle, description='Redo exact polygon shape')
        editor.held_click(1195, 551); editor.save()
        editor.wait(lambda: len(shape().get('ConvexPolygon', {}).get('vertices', [])) == 4,
                    description='Add a real convex vertex through Inspector widgets')
        polygon = shape()
        editor.shot('polygon_vertex_authored')
        editor.key('ctrl+z'); editor.save()
        editor.wait(lambda: shape() == triangle, description='Undo vertex edit as one component transaction')
        editor.key('ctrl+y'); editor.save()
        editor.wait(lambda: shape() == polygon, description='Redo exact polygon vertex coordinates')
        final = saved()
        before_others = [e for e in original['scenes']['main']['entities'] if e['id'] != 'capsule']
        assert [e for e in final['scenes']['main']['entities'] if e['id'] != 'capsule'] == before_others
        assert {p.relative_to(project): p.read_bytes() for p in project.rglob('*.ks')} == sources
        editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':89')
        editor.start(); editor.save()
        assert saved() == final, 'Reopening changed collider shapes or project properties'
        editor.shot('reopened')
        result = dict(passed=True, capsule_radius_authored=True, polygon_vertex_authored=True,
                      shape_and_vertex_undo_redo=True, other_entities_and_scripts_unchanged=True,
                      exact_save_restart=True, scope='Real Inspector; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n')
        print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'collider-shapes', 'Inspector/save/restart', error)
        if editor.process and editor.process.poll() is None:
            editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
