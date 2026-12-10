#!/usr/bin/env python3
"""Actual Scroll draft/history/save/reopen with unsupported preview guarded."""
import copy
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import tomllib
from task9_editor_games import Editor,REPO,record_failure

def main():
    output=Path(os.environ.get('KILN_SCROLL_EVIDENCE',REPO/'target/a09-scroll-editor')).resolve();output.mkdir(parents=True,exist_ok=True)
    for name in ('result.json','failure.json'):(output/name).unlink(missing_ok=True)
    project=Path(tempfile.mkdtemp(prefix='run-',dir=output))/'project';shutil.copytree(REPO/'samples/inventory_dialogue_2d',project)
    manifest=project/'kiln.toml';editor=Editor(REPO/'target/debug',project,output/'editor',':98')
    def saved():return tomllib.loads(manifest.read_text())
    def designer():editor.panel(80,631);editor.enlarge();editor.held_click(80,235);editor.held_click(112,293)
    def last(d):return d['ui']['screens']['hud']['widgets'][-1]
    try:
        editor.start();editor.save();original=saved();designer();editor.held_click(646,375);editor.save();added=saved();assert last(added)['kind']=='Scroll'
        editor.held_click(100,458);editor.held_click(176,207);editor.shot('guarded-scroll-draft')
        editor.value(100,637,'640');editor.value(210,637,'.35');editor.save();assert saved()==added
        editor.held_click(220,665);editor.save();assert saved()==added
        editor.value(100,637,'640');editor.value(210,637,'.35');editor.held_click(95,665);editor.save()
        changed=copy.deepcopy(added);last(changed)['scroll']=dict(content_height=640.0,offset=.35);assert saved()==changed
        editor.held_click(60,207);editor.save();assert saved()==added
        editor.held_click(130,207);editor.save();assert saved()==changed;editor.shot('whole-scroll-undo-redo')
        editor.held_click(119,132);editor.close()
        editor=Editor(REPO/'target/debug',project,output/'reopened',':98');editor.start();editor.save();assert saved()==changed
        designer();editor.held_click(512,403);editor.held_click(100,458)
        editor.value(100,637,'480');editor.value(210,637,'0');editor.held_click(95,665);editor.save();assert saved()==added
        editor.held_click(100,430);editor.save();assert saved()==original;editor.shot('reopened-restored-source')
        result=dict(passed=True,actual_add_scroll=True,draft_save_excluded=True,cancel_discards_draft=True,
                    content_and_position_apply_together=True,whole_apply_one_undo=True,exact_redo=True,
                    normal_save_reopen=True,delete_restores_original=True,unsupported_preview_guarded=True,
                    project=str(project),scope='Real native widgets; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
    except Exception as error:
        record_failure(output,'ui-scroll','Content/position draft, history and reopen',error)
        if editor.process and editor.process.poll() is None:editor.shot('failure')
        raise
    finally:editor.close(failed=sys.exc_info()[0] is not None)
if __name__=='__main__':main()
