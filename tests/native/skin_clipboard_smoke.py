#!/usr/bin/env python3
"""Copy a soft rig through editor widgets; verify identities, history and reopen."""
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import tomllib

from task9_editor_games import Editor, REPO, record_failure


def main():
    output = Path(os.environ.get('KILN_SKIN_CLIPBOARD_EVIDENCE', REPO/'target/a07-skin-clipboard')).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for stale in (output/'result.json', output/'failure.json'):
        stale.unlink(missing_ok=True)
    project = Path(tempfile.mkdtemp(prefix='run-', dir=output))/'project'
    shutil.copytree(REPO/'samples/advanced_animation', project)
    manifest = project/'kiln.toml'
    # Put the skin under the rig root without changing its world bind pose.
    source = manifest.read_text()
    old = 'components=[{type="Transform",x=160.0,y=120.0'
    assert source.count(old) == 1
    manifest.write_text(source.replace(old, 'components=[{type="Parent",parent="upper"},{type="Transform",x=80.0,y=0.0'))
    editor = Editor(REPO/'target/debug', project, output/'editor', ':89')

    def saved():
        return tomllib.loads(manifest.read_text())

    def mesh(entity):
        return next(c['mesh'] for c in entity['components'] if c['type'] == 'SkinnedMesh')

    def assert_rig(entities, original_mesh):
        assert len(entities) == 3
        ids = {e['id'] for e in entities}
        copied = mesh(next(e for e in entities if any(c['type'] == 'SkinnedMesh' for c in e['components'])))
        assert all(b['entity'] in ids for b in copied['bones']), 'Pasted skin still follows original bones'
        assert copied['bind'] == original_mesh['bind']
        assert copied['vertices'] == original_mesh['vertices']
        assert copied['triangles'] == original_mesh['triangles']
        assert [b['pose'] for b in copied['bones']] == [b['pose'] for b in original_mesh['bones']]
        return ids

    try:
        editor.start(); editor.save()
        original = saved()
        entities = original['scenes']['main']['entities']
        count = len(entities)
        original_mesh = mesh(next(e for e in entities if e['id'] == 'skin'))
        editor.held_click(100, 166)
        editor.key('ctrl+c'); editor.key('ctrl+v'); editor.save()
        editor.wait(lambda: len(saved()['scenes']['main']['entities']) == count+3,
                    description='Paste and save a complete soft rig')
        pasted = saved()
        first_ids = assert_rig(pasted['scenes']['main']['entities'][count:], original_mesh)
        assert pasted['scenes']['main']['entities'][:count] == entities
        editor.shot('rig_pasted_with_new_bones')
        editor.key('ctrl+z'); editor.save()
        editor.wait(lambda: saved() == original, description='Undo entire soft rig paste')
        editor.key('ctrl+y'); editor.save()
        editor.wait(lambda: saved() == pasted, description='Redo exact soft rig identities')
        editor.held_click(261, 145); editor.key('ctrl+v'); editor.save()
        editor.wait(lambda: len(saved()['scenes']) == 2 and any(
            len(s['entities']) == 3 for key, s in saved()['scenes'].items() if key != 'main'),
            description='Paste soft rig without original bones in the destination scene')
        final = saved()
        other = next(s for key, s in final['scenes'].items() if key != 'main')
        assert not first_ids & assert_rig(other['entities'], original_mesh)
        editor.shot('rig_pasted_into_empty_scene'); editor.close()
        editor = Editor(REPO/'target/debug', project, output/'reopened', ':89')
        editor.start(); editor.save()
        assert saved() == final, 'Reopen changed skin bindings or geometry'
        editor.shot('reopened_rigs')
        result = dict(passed=True, copied_bones_remapped=True, binds_and_weights_preserved=True,
                      original_entities_unchanged=True, one_step_undo_redo=True,
                      cross_scene_independent_rig=True, save_restart_equal=True,
                      scope='Real editor widgets; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result, indent=2)+'\n')
        print(json.dumps(result))
    except Exception as error:
        record_failure(output, 'skin-clipboard', 'widgets/save/reopen', error)
        if editor.process and editor.process.poll() is None:
            editor.shot('failure')
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)


if __name__ == '__main__':
    main()
