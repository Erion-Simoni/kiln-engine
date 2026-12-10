#!/usr/bin/env python3
"""Real invalid List exports fail for the intended reason before publication."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
REPO=Path(__file__).resolve().parents[2]
def main():
    output=REPO/'target/a09-lists-refusals';output.mkdir(parents=True,exist_ok=True)
    cases=[];native_only='--native-only' in sys.argv
    for name in ('rows','offset','duplicate','selection','count','budget','old-runtime'):
        if native_only and name=='old-runtime':continue
        run=Path(tempfile.mkdtemp(prefix=name+'-',dir=output));project=run/'project'
        shutil.copytree(REPO/'samples/inventory_dialogue_2d',project);manifest=project/'kiln.toml';text=manifest.read_text()
        expected={'rows':'1..12 visible rows','offset':'first visible row','duplicate':'duplicated','selection':'selected id is missing','count':'at most 256','budget':'quad budget','old-runtime':'incompatible engine build'}[name]
        if name=='rows':text=text.replace('visible_rows=4','visible_rows=13')
        if name=='offset':text=text.replace('first_visible=0','first_visible=999')
        if name=='duplicate':text=text.replace('id="relic_16"','id="relic_15"')
        if name=='selection':text=text.replace('choices={selected="potion"','choices={selected="absent"')
        if name=='count':
            marker='{id="relic_16",text="Relic 16",enabled=true},'
            text=text.replace(marker,marker+'\n'+''.join(f'{{id="extra_{i}",text="Extra",enabled=true}},\n' for i in range(237)))
        if name=='budget':
            text=text.replace('visible_rows=4','visible_rows=12')
            for i in range(17):text=text.replace(f'text="Relic {i:02}"','text="'+'x'*256+'"')
        manifest.write_text(text)
        runtime=REPO/'target/a09-lists-prior-web-runtime-v29'
        if name=='old-runtime' and not runtime.exists():
            runtime=run/'old-runtime';shutil.copytree(REPO/'target/debug/web-runtime',runtime)
            metadata=json.loads((runtime/'runtime.json').read_text());metadata['runtime']['contract']='kiln-authoring-v29'
            (runtime/'runtime.json').write_text(json.dumps(metadata))
        for platform in (('native',) if native_only else ('native','web')) if name!='old-runtime' else ('web',):
            destination=run/platform;args=[str(REPO/'target/debug/kiln-cli'),'export','--project',str(manifest),'--output',str(destination)]
            if platform=='web':args+=['--platform','web','--web-runtime',str(runtime if name=='old-runtime' else REPO/'target/debug/web-runtime')]
            result=subprocess.run(args,env={**os.environ,'PATH':''},cwd=run,capture_output=True,text=True)
            log=result.stdout+result.stderr;(run/(platform+'.log')).write_text(log)
            assert result.returncode!=0 and not destination.exists(),(name,platform,log)
            assert expected in log.lower(),(name,platform,log)
            cases.append(dict(case=name,platform=platform,refused_before_publication=True))
    (output/'result.json').write_text(json.dumps(dict(passed=True,cases=cases),indent=2)+'\n');print(json.dumps(dict(passed=True,refusals=len(cases))))
if __name__=='__main__':main()
