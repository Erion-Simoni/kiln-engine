#!/usr/bin/env python3
"""Actual PNG import/crop/assignment drafts, history, preview and save/reopen."""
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
    output=Path(os.environ.get('KILN_IMAGES_EVIDENCE',REPO/'target/a09-images-editor')).resolve()
    output.mkdir(parents=True,exist_ok=True)
    for name in ('result.json','failure.json'):(output/name).unlink(missing_ok=True)
    project=Path(tempfile.mkdtemp(prefix='run-',dir=output))/'project'
    shutil.copytree(REPO/'samples/inventory_dialogue_2d',project)
    external=project.parent/'imported.png';shutil.copyfile(project/'assets/ui/items.png',external)
    editor=Editor(REPO/'target/debug',project,output/'editor',':98')
    def saved():return tomllib.loads((project/'kiln.toml').read_text())
    def icon(d):return next(w for w in d['ui']['screens']['inventory']['widgets'] if w['id']=='item_icon')
    def source_cover():
        editor.held_click(110,637);editor.held_click(80,695)
        editor.held_click(240,637);editor.held_click(220,695)
    def orange():
        _,_,pixels=editor.frame()
        return sum(abs(pixels[i]-255)<=3 and abs(pixels[i+1]-128)<=3 and pixels[i+2]<=3 for i in range(0,len(pixels),3))>100
    try:
        editor.start();editor.save();original=saved();editor.panel(80,631);editor.enlarge();editor.held_click(80,319)
        editor.text(160,404,'bonus');editor.text(440,404,str(external));editor.held_click(660,404);editor.save()
        imported=copy.deepcopy(original);imported['ui']['images']['bonus']=dict(path='assets/ui/imported.png',uv=[0.0,0.0,1.0,1.0])
        assert saved()==imported
        copied=project/'assets/ui/imported.png';assert copied.read_bytes()==external.read_bytes()
        editor.held_click(60,207);editor.save();assert saved()==original;assert copied.exists()
        editor.held_click(130,207);editor.save();assert saved()==imported
        editor.held_click(110,432);editor.held_click(80,462)
        editor.value(300,479,'.33333334');editor.save();assert saved()==imported
        editor.held_click(240,507);editor.save();assert saved()==imported
        editor.value(165,479,'.9');editor.value(300,479,'.3');editor.held_click(100,507);editor.save();assert saved()==imported
        editor.shot('invalid-crop-refused');editor.held_click(240,507)
        editor.value(300,479,'.33333334');editor.held_click(100,507);editor.save()
        cropped=copy.deepcopy(imported);cropped['ui']['images']['bonus']['uv'][2]=original['ui']['images']['potion']['uv'][2];assert saved()==cropped
        editor.held_click(60,207);editor.save();assert saved()==imported
        editor.held_click(130,207);editor.save();assert saved()==cropped
        editor.held_click(220,432);editor.save();assert saved()==original;assert copied.exists()
        # keeper is selected after removal and is referenced: Remove is disabled.
        editor.held_click(220,432);editor.save();assert saved()==original
        editor.held_click(60,207);editor.save();assert saved()==cropped
        editor.shot('crop-one-undo-exact-redo')
        editor.held_click(80,319);editor.held_click(80,235);editor.held_click(112,321)
        editor.held_click(1010,403);editor.held_click(100,458)
        source_cover();editor.save();assert saved()==cropped
        editor.held_click(200,665);editor.save();assert saved()==cropped
        source_cover();editor.held_click(100,665);editor.save()
        changed=copy.deepcopy(cropped);icon(changed).update(image='bonus',image_fit='Cover');assert saved()==changed
        editor.held_click(60,207);editor.save();assert saved()==cropped
        editor.held_click(130,207);editor.save();assert saved()==changed
        editor.held_click(100,458);editor.wait(orange,description='Actual atlas crop in designer preview');editor.shot('atlas-preview')
        editor.held_click(545,375);editor.save();assert saved()['ui']['screens']['inventory']['widgets'][-1]['kind']=='Image'
        editor.held_click(60,207);editor.save();assert saved()==changed
        editor.held_click(1085,102);editor.close()
        editor=Editor(REPO/'target/debug',project,output/'reopened',':98')
        editor.start();editor.save();assert saved()==changed
        editor.panel(80,631);editor.enlarge();editor.held_click(80,235);editor.held_click(112,321)
        editor.wait(orange,description='Reopened named atlas image');editor.shot('reopened-atlas-preview')
        assert copied.read_bytes()==external.read_bytes()
        result=dict(passed=True,actual_png_import=True,undo_retains_copied_file=True,invalid_crop_refused=True,
                    crop_draft_save_cancel_apply=True,assignment_fit_save_cancel_apply=True,one_apply_one_undo=True,
                    exact_redo=True,referenced_registration_removal_guard=True,unassigned_removal_keeps_file=True,
                    add_image_and_undo=True,actual_atlas_preview=True,save_reopen=True,project=str(project),
                    scope='Linux Xvfb/software graphics; actual editor widgets')
        (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
    except Exception as error:
        record_failure(output,'ui-images','PNG import/crop/fit/history/reopen',error)
        if editor.process and editor.process.poll() is None:editor.shot('failure')
        raise
    finally:editor.close(failed=sys.exc_info()[0] is not None)


if __name__=='__main__':main()
