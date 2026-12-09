#!/usr/bin/env python3
"""Exporter rejects invalid named UI images before publishing native/web output."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

REPO=Path(__file__).resolve().parents[2]


def main():
    evidence=REPO/'target/a09-images-refusals'
    evidence.mkdir(parents=True,exist_ok=True)
    results=[]
    native_only='--native-only' in sys.argv
    for case in ('missing','corrupt','invalid-crop','unknown-id','encoded-limit','old-runtime'):
        if native_only and case=='old-runtime':continue
        run=Path(tempfile.mkdtemp(prefix=case+'-',dir=evidence))
        project=run/'project';shutil.copytree(REPO/'samples/inventory_dialogue_2d',project)
        manifest=project/'kiln.toml';text=manifest.read_text()
        if case=='missing':(project/'assets/ui/items.png').unlink()
        if case=='corrupt':(project/'assets/ui/items.png').write_bytes(b'bad PNG')
        if case=='invalid-crop':text=text.replace('uv=[0.0,0.0,0.33333334,1.0]','uv=[0.8,0.0,0.2,1.0]')
        if case=='unknown-id':text=text.replace('image="potion"','image="absent"')
        if case=='encoded-limit':(project/'assets/ui/items.png').write_bytes(b'x'*(16*1024*1024+1))
        manifest.write_text(text)
        old_runtime=REPO/'target/a09-images-prior-web-runtime-v28'
        if case=='old-runtime' and not old_runtime.exists():
            old_runtime=run/'old-runtime';shutil.copytree(REPO/'target/debug/web-runtime',old_runtime)
            metadata=json.loads((old_runtime/'runtime.json').read_text())
            metadata['runtime']['contract']='kiln-authoring-v28'
            (old_runtime/'runtime.json').write_text(json.dumps(metadata))
        for platform in (('native',) if native_only else ('native','web')) if case!='old-runtime' else ('web',):
            output=run/platform
            args=[str(REPO/'target/debug/kiln-cli'),'export','--project',str(manifest),'--output',str(output)]
            if platform=='web':args+=['--platform','web','--web-runtime',str(old_runtime if case=='old-runtime' else REPO/'target/debug/web-runtime')]
            result=subprocess.run(args,cwd=run,env={**os.environ,'PATH':''},capture_output=True,text=True)
            message=result.stdout+result.stderr;(run/(platform+'.log')).write_text(message)
            assert result.returncode!=0 and not output.exists(),(case,platform,message)
            expected={'missing':'required resource is missing','corrupt':'require png data',
                      'invalid-crop':'uv rectangle','unknown-id':"missing ui image 'absent'",
                      'encoded-limit':'16 mib','old-runtime':'incompatible engine build'}[case]
            assert expected in message.lower(),(case,message)
            results.append(dict(case=case,platform=platform,refused_before_publication=True))
    (evidence/'result.json').write_text(json.dumps(dict(passed=True,cases=results),indent=2)+'\n')
    print(json.dumps(dict(passed=True,refusals=len(results))))


if __name__=='__main__':main()
