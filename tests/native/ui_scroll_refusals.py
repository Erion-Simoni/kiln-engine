#!/usr/bin/env python3
"""Scroll exports refuse malformed data for a specific reason before publication."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
REPO=Path(__file__).resolve().parents[2]
def main():
    output=REPO/'target/a09-scroll-refusals';output.mkdir(parents=True,exist_ok=True)
    results=[];native_only='--native-only' in sys.argv
    for name in ('height','offset','cycle','parent','budget','action','old-runtime'):
        if native_only and name=='old-runtime':continue
        run=Path(tempfile.mkdtemp(prefix=name+'-',dir=output));project=run/'project';shutil.copytree(REPO/'samples/inventory_dialogue_2d',project)
        manifest=project/'kiln.toml';text=manifest.read_text()
        expected={'height':'scroll requires','offset':'scroll requires','cycle':'cyclic/deep ui parent','parent':'parent','budget':'quad budget','action':'value controls','old-runtime':'incompatible engine build'}[name]
        if name=='height':text=text.replace('scroll={content_height=480.0,offset=0.0}','scroll={content_height=1000001.0,offset=0.0}')
        if name=='offset':text=text.replace('scroll={content_height=480.0,offset=0.0}','scroll={content_height=480.0,offset=1.1}')
        if name=='cycle':text=text.replace('id="cards_scroll"\nkind="Scroll"','id="cards_scroll"\nkind="Scroll"\nparent="card_0"')
        if name=='parent':text=text.replace('parent="cards_scroll"','parent="missing_scroll"',1)
        if name=='budget':text=text.replace('text="Card 6 of 6 - saved inspection"','text="'+'x'*4096+'"')
        if name=='action':text=text.replace('id="cards_scroll"\nkind="Scroll"','id="cards_scroll"\nkind="Scroll"\naction="Close"')
        manifest.write_text(text);runtime=REPO/'target/a09-scroll-prior-web-runtime-v30'
        if name=='old-runtime' and not runtime.exists():
            runtime=run/'old-runtime';shutil.copytree(REPO/'target/debug/web-runtime',runtime)
            metadata=json.loads((runtime/'runtime.json').read_text());metadata['runtime']['contract']='kiln-authoring-v30';(runtime/'runtime.json').write_text(json.dumps(metadata))
        for platform in (('native',) if native_only else ('native','web')) if name!='old-runtime' else ('web',):
            dest=run/platform;args=[str(REPO/'target/debug/kiln-cli'),'export','--project',str(manifest),'--output',str(dest)]
            if platform=='web':args+=['--platform','web','--web-runtime',str(runtime if name=='old-runtime' else REPO/'target/debug/web-runtime')]
            result=subprocess.run(args,cwd=run,env={**os.environ,'PATH':''},capture_output=True,text=True)
            log=result.stdout+result.stderr;(run/(platform+'.log')).write_text(log)
            assert result.returncode!=0 and not dest.exists(),(name,platform,log);assert expected in log.lower(),(name,platform,log)
            results.append(dict(case=name,platform=platform,refused_before_publication=True))
    (output/'result.json').write_text(json.dumps(dict(passed=True,cases=results),indent=2)+'\n');print(json.dumps(dict(passed=True,refusals=len(results))))
if __name__=='__main__':main()
