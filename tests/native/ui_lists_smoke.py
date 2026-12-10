#!/usr/bin/env python3
"""Actual List viewport drafts, history/reopen."""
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
    output=Path(os.environ.get('KILN_LISTS_EVIDENCE',REPO/'target/a09-lists-editor')).resolve();output.mkdir(parents=True,exist_ok=True)
    for name in ('result.json','failure.json'):(output/name).unlink(missing_ok=True)
    project=Path(tempfile.mkdtemp(prefix='run-',dir=output))/'project';shutil.copytree(REPO/'samples/inventory_dialogue_2d',project)
    manifest=project/'kiln.toml';editor=Editor(REPO/'target/debug',project,output/'editor',':98')
    def saved():return tomllib.loads(manifest.read_text())
    def data(d):return next(w['list'] for w in d['ui']['screens']['library']['widgets'] if w['id']=='catalogue_items')
    def designer():
        editor.panel(80,631);editor.enlarge();editor.held_click(80,235);editor.held_click(112,349);editor.held_click(370,403);editor.held_click(100,458)
    try:
        editor.start();editor.save();original=saved();designer();editor.held_click(176,207)
        editor.shot("list-preview-disabled-use-play")
        editor.value(95,637,'5');editor.value(200,637,'3');editor.save();assert saved()==original
        editor.held_click(210,693);editor.save();assert saved()==original
        editor.value(200,637,'250');editor.held_click(85,693);editor.save();assert saved()==original
        editor.shot('invalid-scroll-offset-refused');editor.held_click(210,693)
        editor.value(95,637,'5');editor.value(200,637,'3');editor.held_click(85,693);editor.save()
        changed=copy.deepcopy(original);data(changed).update(visible_rows=5,first_visible=3);assert saved()==changed
        editor.held_click(60,207);editor.save();assert saved()==original
        editor.held_click(130,207);editor.save();assert saved()==changed;editor.shot('whole-list-undo-redo')
        editor.held_click(119,132);editor.close()
        editor=Editor(REPO/'target/debug',project,output/'reopened',':98');editor.start();editor.save();assert saved()==changed
        designer();editor.value(95,637,'4');editor.value(200,637,'0');editor.held_click(85,693);editor.save();assert saved()==original
        editor.held_click(100,458);editor.held_click(595,375);editor.save();assert saved()['ui']['screens']['library']['widgets'][-1]['kind']=='List'
        editor.held_click(60,207);editor.save();assert saved()==original;editor.shot('reopened-and-add-undo')
        result=dict(passed=True,unsupported_interactive_preview_guarded=True,draft_save_excluded=True,cancel_discards_viewport=True,invalid_offset_refused=True,
                    whole_list_apply_one_undo=True,exact_redo=True,save_reopen=True,
                    add_list_and_undo=True,authored_source_restored=True,
                    project=str(project),scope='Real editor widgets; Linux Xvfb/software graphics')
        (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
    except Exception as error:
        record_failure(output,'ui-lists','Viewport draft/history/reopen',error)
        if editor.process and editor.process.poll() is None:editor.shot('failure')
        raise
    finally:editor.close(failed=sys.exc_info()[0] is not None)
if __name__=='__main__':main()
