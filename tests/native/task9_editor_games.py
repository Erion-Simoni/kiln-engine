#!/usr/bin/env python3
"""Reproduce Task 9 game authoring using real editor widgets and normal clipboard.

Creates game manifests only through Save As and editor authoring controls. Source
text and ordinary artwork come from the checked-in games. No engine test hooks.
Requires Linux/Xvfb/xdotool/ImageMagick and built editor tools. Outputs stay outside Git.
"""
import argparse
import difflib
import hashlib
import itertools
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time
import tomllib

from ui_smoke import REPO, TOOLS, executable
from export_notices import verify_export_notices

GAMES = ('emberwatch', 'switchyard', 'skybridge')


def stop_process(process, timeout=10):
    """Bound cleanup even when an editor refuses termination during a modal."""
    if process is None or process.poll() is not None:
        return
    process.terminate()
    try:
        process.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait(timeout=timeout)


def record_failure(output, game, phase, error):
    """Retain a specific failure and expose it in hosted run annotations."""
    message = f"{game} {phase}: {type(error).__name__}: {error}"
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    (output/'failure.json').write_text(json.dumps({
        'game': game, 'phase': phase, 'error_type': type(error).__name__,
        'message': str(error),
    }, indent=2)+'\n')
    if os.environ.get('GITHUB_ACTIONS') == 'true':
        escaped = message.replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print('::error title=Reference-game replay::'+escaped, flush=True)
    else:
        print(message, file=sys.stderr, flush=True)


def color_matches(actual, expected, tolerance=2):
    """Allow egui's documented per-pixel dithering on sRGB framebuffers."""
    return len(actual)==len(expected) and all(abs(a-b)<=tolerance for a,b in zip(actual,expected))


def floating_title_bar(width, height, pixels):
    """Find one complete dock header, excluding exposed headers behind it."""
    if (width, height) != (1440, 900) or len(pixels) != width*height*3:
        return None
    row = pixels[102*width*3:103*width*3]
    matches = [color_matches(row[x:x+3], (35, 38, 44)) for x in range(0, len(row), 3)]

    def bright_columns(y, left, right):
        return [x for x in range(left, right) if
                min(pixels[(y*width+x)*3:(y*width+x)*3+3]) > 100 and
                max(pixels[(y*width+x)*3:(y*width+x)*3+3]) -
                min(pixels[(y*width+x)*3:(y*width+x)*3+3]) < 10]

    candidates, start = [], 0
    for match, group in itertools.groupby(matches):
        length = len(list(group)); end = start+length
        if match and length > 200 and start >= 8 and end+10 < width:
            # Downward disclosure triangle: wide at the top, narrow below.
            top = bright_columns(99, start-8, start+3)
            middle = bright_columns(102, start-8, start+3)
            bottom = bright_columns(105, start-8, start+3)
            arrow = len(top) >= 4 and 0 < len(middle) < len(top) and not bottom
            # Close X: matching spread at top/bottom and a narrow center.
            top = bright_columns(99, end-4, end+10)
            middle = bright_columns(102, end-4, end+10)
            bottom = bright_columns(105, end-4, end+10)
            close = len(top) == 2 and top == bottom and top[-1]-top[0] >= 4 and len(middle) == 1
            if arrow and close: candidates.append((start, end))
        start = end
    # Disjoint complete headers do not identify which panel was requested.
    return candidates[0] if len(candidates) == 1 else None


def menu_frame_ready(width, height, pixels):
    """Observe the painted menu, excluding an allocated but unpainted X11 window."""
    if (width, height) != (1440, 900) or len(pixels) != width*height*3:
        return False
    background = glyphs = 0
    for y in range(26):
        for x in range(200):
            pixel = pixels[(y*width+x)*3:(y*width+x)*3+3]
            background += color_matches(pixel, (35, 38, 44))
            glyphs += min(pixel) > 100
    return background > 2000 and glyphs > 20


def project_error_visible(width, height, pixels):
    """Observe error-colored text where the centered project error is rendered."""
    if (width, height) != (1440, 900) or len(pixels) != width*height*3:
        return False
    red = 0
    for y in range(300, 600):
        for x in range(400, 1040):
            r, g, b = pixels[(y*width+x)*3:(y*width+x)*3+3]
            red += r > 180 and r > g*1.4 and r > b*1.3
    return red > 120


class Editor:
    def __init__(self, tools, project, output, display=':83'):
        self.tools, self.project, self.output = Path(tools).resolve(), Path(project).resolve(), Path(output).resolve()
        self.output.mkdir(parents=True, exist_ok=True)
        self.env = os.environ.copy()
        run = self.output/'profile'
        for folder in ('runtime', 'config/kiln'):
            (run/folder).mkdir(parents=True, exist_ok=True)
        (run/'runtime').chmod(0o700)
        (run/'alsa.conf').write_text('pcm.!default { type null }\n')
        (run/'config/kiln/project_hub.json').write_text(json.dumps([
            {'path': str(self.project/'kiln.toml'), 'name': 'Reference game', 'last_opened': 0}]))
        self.env.update(DISPLAY=display, PATH='', XDG_DATA_HOME=str(run/'data'),
                        XDG_CONFIG_HOME=str(run/'config'), XDG_CACHE_HOME=str(run/'cache'),
                        XDG_RUNTIME_DIR=str(run/'runtime'), LIBGL_ALWAYS_SOFTWARE='1',
                        ALSA_CONFIG_PATH=str(run/'alsa.conf'),
                        RUST_LOG='warn,kiln_editor=info,kiln_runtime::slice=info')
        if TOOLS.is_dir():
            self.env['LD_LIBRARY_PATH'] = str(TOOLS/'usr/lib/x86_64-linux-gnu')+':'+self.env.get('LD_LIBRARY_PATH', '')
        if Path('/usr/lib/chromium/vk_swiftshader_icd.json').exists():
            self.env['VK_ICD_FILENAMES'] = '/usr/lib/chromium/vk_swiftshader_icd.json'
        self.xdo = executable('xdotool')
        if Path('/tmp/.X11-unix', 'X'+display[1:]).exists():
            raise RuntimeError('Choose an unused display: '+display)
        self.server = subprocess.Popen([executable('Xvfb'), display, '-screen', '0', '1440x900x24', '-nolisten', 'tcp', '-ac', '-noreset'], env=self.env,
                                       stdout=(self.output/'xvfb.log').open('w'), stderr=subprocess.STDOUT)
        self.process = None
        self.window = None
        self.actions = []
        self.large = False

    def diagnostic(self):
        log=self.output/('player.log' if (self.output/'player.log').exists() else 'editor.log')
        return log.read_text()[-4000:] if log.exists() else 'No process log yet'

    def wait(self, predicate, seconds=15, *, description="Editor operation"):
        until = time.monotonic()+seconds
        while time.monotonic()<until:
            value = predicate()
            if value:
                return value
            if self.process and self.process.poll() is not None:
                raise RuntimeError('Editor exited: '+self.diagnostic())
            time.sleep(.1)
        raise RuntimeError(description+' timed out: '+self.diagnostic())

    def start(self):
        self.wait(lambda: subprocess.run([self.xdo, 'getdisplaygeometry'], env=self.env, capture_output=True).returncode == 0)
        self.process = subprocess.Popen([str(self.tools/'kiln-editor')], cwd=self.output, env=self.env,
                                        stdout=(self.output/'editor.log').open('w'), stderr=subprocess.STDOUT)
        def find():
            result = subprocess.run([self.xdo, 'search', '--name', 'Kiln Editor'], env=self.env, capture_output=True, text=True)
            return result.stdout.strip().splitlines()[0] if result.returncode == 0 else None
        self.window = self.wait(find)
        self.command('windowfocus', '--sync', self.window)
        self.wait(lambda: menu_frame_ready(*self.frame()),
                  description='Render editor menu before closing default tabs')
        # Close the default source/animation tabs before reopening them as
        # floating panels. Menus deliberately reuse an already-open panel.
        self.held_click(633,78); self.held_click(520,78)
        return self

    def command(self, *args):
        subprocess.run([self.xdo, *map(str, args)], env=self.env, check=True, timeout=20)
        self.actions.append([str(value) for value in args])
        time.sleep(.10)

    def click(self, x, y):
        self.command('mousemove', '--window', self.window, x, y, 'click', '1')

    def held_click(self, x, y):
        # Keep press/release visible across frames, as in export_smoke.py.
        self.command('mousemove', '--window', self.window, x, y)
        self.command('mousedown', '1')
        self.command('mouseup', '1')

    def key(self, key):
        self.command('key', '--clearmodifiers', key)

    def text(self, x, y, value):
        self.click(x, y); self.key('ctrl+a')
        self.command('type', '--clearmodifiers', '--delay', '2', str(value))

    def value(self, x, y, value):
        self.command('mousemove', '--window', self.window, x, y, 'click', '--repeat', '2', '--delay', '80', '1')
        self.key('ctrl+a'); self.command('type', '--clearmodifiers', '--', str(value)); self.key('Return')

    def press(self, key, seconds=.18):
        self.command('keydown', key); time.sleep(seconds); self.command('keyup', key)
        # Leave a visible fixed-tick release before another axis-edge press.
        time.sleep(.25)

    def shot(self, name):
        time.sleep(.2)
        subprocess.run([executable('import'), '-display', self.env['DISPLAY'], '-window', self.window, str(self.output/(name+'.png'))], env=self.env, check=True, timeout=20)

    def frame(self):
        capture = subprocess.check_output([executable('import'), '-display', self.env['DISPLAY'],
                                          '-window', self.window, '-depth', '8', 'ppm:-'],
                                         env=self.env, timeout=10)
        header, pixels = capture.split(b'\n255\n', 1)
        width, height = map(int, header.splitlines()[-1].split())
        return width, height, pixels

    def panel(self, menu, row):
        self.held_click(menu, 12); self.held_click(menu+25, row)
        if menu == 18:
            return
        # egui may stagger newly reopened floating windows. Read their visible
        # title bar and drag to a consistent origin before using widget points.
        # This is screen observation and an ordinary title-bar drag, not an
        # application state hook or an assumed hidden window position.
        previous_header, stable_frames = None, 0

        def title_bar():
            nonlocal previous_header, stable_frames
            header = floating_title_bar(*self.frame())
            stable_frames = stable_frames+1 if header == previous_header else 1
            previous_header = header
            return header if header is not None and stable_frames >= 3 else None

        # A partial background title can be longer than the actual foreground
        # header. Require both visible controls and settled position AND width.
        header = self.wait(title_bar, description=f"Settle floating panel from menu {menu}, row {row}")
        start, end = header
        self.actions.append(['observe-floating-panel', str(menu), str(row), str(start), str(end)])
        if start != 33:
            self.command('mousemove', '--window', self.window, start+30, 102)
            self.command('mousedown', '1')
            self.command('mousemove', '--window', self.window, 63, 102)
            self.command('mouseup', '1')
            previous_header, stable_frames = None, 0
            try:
                self.wait(lambda: (observed := title_bar()) is not None and observed[0] == 33,
                          description='Verify floating panel reached widget origin')
            except RuntimeError as error:
                raise RuntimeError(f"{error}; menu={menu}, row={row}, before={header}, observed={previous_header}") from error

    def enlarge(self):
        if self.large:
            return
        width, height, pixels = self.frame()
        header = floating_title_bar(width, height, pixels)
        if header is None:
            raise RuntimeError('Cannot identify floating panel before resizing')
        # New content can widen a dock before its resize event is processed.
        # Observe its painted frame instead of clicking the old default corner.
        right = header[1]+7
        bottom, misses = None, 0
        for y in range(140, min(height-12, 870)):
            matches = sum(color_matches(pixels[(y*width+x)*3:(y*width+x)*3+3], (35,38,44))
                          for x in range(right-5, right+1))
            if matches >= 4:
                bottom, misses = y, 0
            elif bottom is not None:
                misses += 1
                if misses >= 8:
                    break
        if bottom is None:
            raise RuntimeError('Cannot identify floating panel bottom before resizing')
        self.command('mousemove', '--window', self.window, right, bottom-1, 'mousedown', '1')
        for x, y in ((500,580),(700,680),(900,770),(1100,850)):
            self.command('mousemove', '--window', self.window, x, y)
        self.command('mouseup', '1')
        self.wait(lambda: (observed := floating_title_bar(*self.frame())) is not None and observed[1] >= 1080,
                  description='Observe enlarged floating panel before widget input')
        self.large = True

    def paste(self, source):
        clip = subprocess.Popen([sys.executable, str(Path(__file__).with_name('x11_clipboard.py')), str(source)], env=self.env,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        try:
            if 'Clipboard ready' not in clip.stdout.readline():
                raise RuntimeError('Cannot set editor clipboard: '+clip.stderr.read())
            self.click(200, 260); self.key('ctrl+a'); self.key('ctrl+v'); time.sleep(.3)
            self.actions.append(['clipboard-paste', str(source), hashlib.sha256(Path(source).read_bytes()).hexdigest()])
        finally:
            clip.terminate(); clip.wait(timeout=5)

    def source(self, relative, source):
        self.held_click(225,166); self.key('ctrl+a')
        self.command('type', '--clearmodifiers', '--delay', '2', relative)
        self.held_click(392,166); self.paste(source)
        self.held_click(65,194); self.held_click(208,194)
        self.wait(lambda: (self.project/relative).exists() and (self.project/relative).read_bytes()==Path(source).read_bytes(),
                  description=f"Save exact source buffer {relative}")

    def save(self):
        self.click(500,78); self.key('ctrl+s'); time.sleep(.2)

    def close(self, *, failed=False):
        try:
            if not failed and self.process and self.process.poll() is None and self.window is not None:
                self.panel(18,262)
                try:
                    self.process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    self.shot('normal-close-timeout')
                    raise
                if self.process.returncode != 0:
                    raise RuntimeError('Editor normal close failed')
        finally:
            stop_process(self.process)
            stop_process(self.server)
            (self.output/'interactions.json').write_text(json.dumps(self.actions,indent=2)+'\n')


def author(tools, name, destination, evidence):
    base = REPO/('samples/physics2d_editor' if name=='skybridge' else 'samples/ui2d_editor')
    original = (base/'kiln.toml').read_bytes()
    canonical = REPO/'games'/name
    expected = tomllib.loads((canonical/'kiln.toml').read_text())
    editor = Editor(tools, base, evidence)
    try:
        editor.start()
        editor.panel(18,130)
        editor.text(160,158,str(destination/'kiln.toml')); editor.click(106,184)
        editor.wait(lambda:(destination/'kiln.toml').exists())
        editor.project = destination
        editor.panel(118,42)
        editor.text(191,221,expected['name']); editor.text(177,249,expected['id']); editor.held_click(101,132); editor.save()
        editor.panel(118,68); editor.enlarge()
        for path in ('scripts/main.ks', 'scripts/hero.ks' if name=='skybridge' else 'scripts/ui.ks'):
            editor.source(path,canonical/path)
        editor.shot('source_saved'); editor.held_click(125,132)
        if name=='skybridge':
            (destination/'art').mkdir(exist_ok=True)
            shutil.copyfile(canonical/'art/hero.png',destination/'art/hero.png')
            editor.panel(80,214); editor.click(173,216)
            editor.text(180,244,'run'); editor.text(225,272,'art/hero.png'); editor.click(59,300)
            time.sleep(.4)  # Wait for the New Clip form to collapse before targeting frame controls.
            for attempt in range(3):
                editor.click(72,317); editor.save()
                count=len(tomllib.loads((destination/'kiln.toml').read_text())['animation_clips']['run']['frames'])
                if count==2:break
                if count!=1:raise RuntimeError('Unexpected animation frame count: '+str(count))
                time.sleep(.4)
            if count!=2:raise RuntimeError('Add Frame never produced the second saved frame')
            editor.value(52,373,16)
            editor.shot('animation_authored'); editor.held_click(154,132)
            editor.panel(80,690)
            editor.text(240,224,'Lower Gantry'); editor.text(240,252,'scripts/main.ks'); editor.held_click(125,132)
            editor.click(100,196); editor.click(1200,528)
            editor.text(1280,487,'art/hero.png'); editor.text(1280,627,'run')
            editor.command('mousemove','--window',editor.window,1320,610,'click','--repeat','2','--delay','70','5')
            editor.click(1180,521)
            editor.save(); editor.click(395,146)
            editor.panel(80,690); editor.text(240,224,'Upper Gantry'); editor.held_click(125,132)
            editor.click(100,196)
            editor.command('mousemove','--window',editor.window,1320,610,'click','--repeat','9','--delay','70','5')
            editor.text(1270,426,'stage'); editor.click(1199,455); editor.value(1230,426,2)
            editor.click(100,284)
            editor.command('mousemove','--window',editor.window,1320,400,'click','--repeat','12','--delay','50','4')
            editor.value(1269,202,1100); editor.save()
            editor.panel(80,550)
            # Let the moved floating panel settle and retain its visible layout
            # before targeting Add Action; immediate clicks raced software rendering.
            editor.shot('input_before_bindings')
            # Input Rebinding sorts actions by stable ID.
            for index, (row, key) in enumerate(((214, 's'), (308, 'l'), (402, 'r'))):
                action_id = f'action_{index}'
                editor.click(80, row)
                editor.save()
                def actions():
                    return tomllib.loads((destination/'kiln.toml').read_text())['action_map']['actions']
                editor.wait(lambda: action_id in actions(), description=f"Create input {action_id}")
                editor.held_click(160, row+19)
                editor.shot('binding_'+action_id+'_waiting')
                editor.press(key)
                editor.save()
                editor.wait(lambda: actions()[action_id]['bindings'] ==
                            expected['action_map']['actions'][action_id]['bindings'],
                            description=f"Bind input {action_id} to {key}")
            editor.held_click(149,132); editor.click(480,146)
        editor.save()
        actual=tomllib.loads((destination/'kiln.toml').read_text())
        if actual!=expected:
            (evidence/'actual-project.json').write_text(json.dumps(actual,indent=2))
            (evidence/'expected-project.json').write_text(json.dumps(expected,indent=2))
            difference = '\n'.join(difflib.unified_diff(
                json.dumps(expected, indent=2, sort_keys=True).splitlines(),
                json.dumps(actual, indent=2, sort_keys=True).splitlines(),
                fromfile='expected', tofile='actual', n=2))
            raise RuntimeError(name+' UI authoring did not reproduce the checked-in project\n'+difference[:2000])
        assert (base/'kiln.toml').read_bytes()==original, 'Source template changed'
        editor.shot('saved_project')
    except Exception:
        editor.shot("failure")
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)
    return {'game':name,'project':str(destination),'manifest_created_by':'native editor Save As and real authoring widgets','source_pasted_and_byte_verified':True,'project_matches_checked_in_game':True,'template_unchanged':True}


def export(tools, name, project, evidence):
    editor=Editor(tools,project,evidence,':82')
    outputs={}
    try:
        editor.start()
        editor.panel(80,242); editor.enlarge()
        for web in (False,True):
            output=evidence/('browser game' if web else 'native game')
            if web: editor.held_click(155,206)
            successes=(evidence/'editor.log').read_text().count('Export result: Success')
            editor.held_click(250,273); editor.key('ctrl+a')
            editor.command('type','--clearmodifiers','--delay','2',str(output)); editor.key('Return')
            editor.shot('browser_configured' if web else 'native_configured')
            editor.held_click(75,346)
            editor.wait(lambda:(output/'export.json').exists(),60, description=f'{name} create {"browser" if web else "native"} export receipt')
            editor.wait(lambda:(evidence/'editor.log').read_text().count('Export result: Success')>successes,60)
            verify_export_notices(tools,output,web)
            editor.shot('browser_exported' if web else 'native_exported')
            outputs['web' if web else 'native']=str(output)
            # This attempt must fail without changing the successful artifact.
            before=(output/'export.json').read_bytes()
            old=(evidence/'editor.log').read_text().count('Export result: Failed')
            editor.held_click(75,346)
            editor.wait(lambda:(evidence/'editor.log').read_text().count('Export result: Failed')>old,
                        description=f"{name} reject overwrite of {'browser' if web else 'native'} export")
            assert (output/'export.json').read_bytes()==before
        editor.click(132,132)  # Close the Build / Export tab.
    except Exception:
        editor.shot("failure")
        raise
    finally:
        editor.close(failed=sys.exc_info()[0] is not None)
    return {'game':name,'opened_saved_project':str(project),'outputs':outputs,'native_browser_notices_verified':True,'overwrite_preserved':True,'tools_absent_from_child_path':True}


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--tools',type=Path,required=True)
    parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--author',action='store_true')
    args=parser.parse_args()
    root=args.output.resolve(); root.mkdir(parents=True,exist_ok=True)
    result={'scope':'Xvfb software GUI authoring/export; not physical devices','games':[]}
    for name in GAMES:
        destination=root/'projects'/name
        phase = 'authoring'
        try:
            if args.author:
                destination.parent.mkdir(parents=True,exist_ok=True)
                authored=author(args.tools.resolve(),name,destination,root/name/'authoring')
            else:
                shutil.copytree(REPO/'games'/name,destination)
                authored=None
            phase = 'export'
            exported=export(args.tools.resolve(),name,destination,root/name/'export')
        except Exception as error:
            record_failure(root/name/phase, name, phase, error)
            raise
        result['games'].append({'authoring':authored,'export':exported})
        (root/'result.json').write_text(json.dumps(result,indent=2)+'\n')
        print(name+' authoring/export passed',flush=True)
    print(json.dumps(result,indent=2))


if __name__=='__main__':
    main()
