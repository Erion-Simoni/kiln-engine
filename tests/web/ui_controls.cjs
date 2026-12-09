// Actual input, preferences and F5/F9 in a relocated, nested settings export.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {chromium} = require('playwright');
const repo = path.resolve(__dirname, '../..');
const runtime = path.resolve(process.argv[2] || path.join(repo, 'target/debug/web-runtime'));
const evidence = path.resolve(process.env.WEB_CONTROLS_EVIDENCE || path.join(repo, 'target/a09-controls-browser'));
const slotKey = 'kiln:settings-controls-2d:slot:0';
const preferencesKey = 'kiln:settings-controls-2d:preferences';
const deploy = '/nested/settings/';
const memory = s => s.attached.ui.memory.values;
const number = v => v?.Float ?? v?.Integer ?? 0;
const heroX = s => s.scene.entities.find(e => e.id === 'hero').components.find(c => c.type === 'Transform').x;
function values(s, speed, tint) {
  assert.equal(number(s.game_data.speed), speed);
  assert.equal(s.game_data.tint.Boolean, tint);
  assert.equal(s.ui.widgets.settings.find(w=>w.id==='speed').slider_value, speed);
  assert.equal(s.ui.widgets.settings.find(w=>w.id==='tint').checked, tint);
  assert.equal(memory(s).starts.Integer, 1);
}
(async () => {
  let browser, server;
  await fs.mkdir(evidence, {recursive:true});
  await fs.rm(path.join(evidence,'result.json'), {force:true});
  try {
    const work = await fs.mkdtemp(path.join(os.tmpdir(), 'kiln-controls-'));
    const project = path.join(work,'authoring project');
    await fs.cp(path.join(repo,'samples/settings_controls_2d'),project,{recursive:true});
    const output = path.join(work,'export');
    const log = execFileSync(path.join(repo,'target/debug/kiln-cli'), ['export','--platform','web',
      '--project',path.join(project,'kiln.toml'),'--web-runtime',runtime,'--output',output],
      {cwd:work,env:{...process.env,PATH:''},encoding:'utf8'});
    await fs.writeFile(path.join(evidence,'export.log'),log);
    const relocated = path.join(await fs.mkdtemp(path.join(os.tmpdir(),'kiln-controls-relocated-')),'game folder');
    await fs.rename(output,relocated);await fs.rename(project,path.join(work,'source-unavailable'));
    server = http.createServer(async (request,response) => {
      try {
        const url=new URL(request.url,'http://localhost');
        if (!url.pathname.startsWith(deploy)) {response.writeHead(404);return response.end();}
        const file=path.resolve(relocated,decodeURIComponent(url.pathname.slice(deploy.length)||'index.html'));
        if (!file.startsWith(relocated+path.sep)) {response.writeHead(403);return response.end();}
        response.setHeader('Content-Type',({'.html':'text/html','.js':'text/javascript','.wasm':'application/wasm'})[path.extname(file)]||'text/plain');
        response.end(await fs.readFile(file));
      } catch {response.writeHead(404);response.end();}
    });
    await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
    browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,headless:true,
      args:['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader','--disable-webgpu']});
    const page=await browser.newPage({viewport:{width:800,height:500},hasTouch:true});
    const errors=[];page.on('pageerror',e=>errors.push(String(e)));
    async function start() {
      await page.goto(`http://127.0.0.1:${server.address().port}${deploy}`);
      await page.waitForFunction(()=>['ready','error'].includes(document.querySelector('#gate').dataset.state),null,{timeout:60000});
      assert.equal(await page.locator('#gate').getAttribute('data-state'),'ready',await page.locator('#status').textContent());
      await page.locator('#start').click();
      await page.waitForFunction(()=>document.querySelector('#gate').hidden);
    }
    async function capture() {
      const old=await page.evaluate(k=>localStorage.getItem(k),slotKey);
      await page.keyboard.press('F5');
      await page.waitForFunction(({k,old})=>localStorage.getItem(k)!==null&&localStorage.getItem(k)!==old,{k:slotKey,old});
      return page.evaluate(k=>JSON.parse(localStorage.getItem(k)),slotKey);
    }
    async function point(x,y) {
      const box=await page.locator('#game').boundingBox();
      return [box.x+x*box.width/320,box.y+y*box.height/240];
    }
    async function click(x,y) {await page.mouse.click(...await point(x,y));}
    async function receipt(name,s) {await fs.writeFile(path.join(evidence,name+'.json'),JSON.stringify(s,null,2));}
    await start();values(await capture(),40,false);
    await page.keyboard.down('ArrowRight');await page.waitForTimeout(180);
    const held=await capture();values(held,50,false);assert.equal(memory(held).speed_events.Integer,1);
    assert.equal(heroX(held),40);assert.equal(number(held.root.values.axis),0);
    const repeated=await capture();values(repeated,50,false);assert.equal(memory(repeated).speed_events.Integer,1);
    await page.keyboard.up('ArrowRight');
    await page.keyboard.press('Home');values(await capture(),0,false);
    await page.keyboard.press('End');values(await capture(),120,false);
    await page.keyboard.press('ArrowLeft');values(await capture(),110,false);
    await page.mouse.move(...await point(70,65));await page.mouse.down();
    await page.mouse.move(...await point(170,65),{steps:6});await page.mouse.up();
    values(await capture(),90,false);
    await page.touchscreen.tap(...await point(120,110));
    const selected=await capture();values(selected,90,true);assert.equal(memory(selected).tint_events.Integer,1);
    await receipt('selected',selected);await page.locator('#game').screenshot({path:path.join(evidence,'settings.png')});
    // Same DOM focus handlers used by browser window focus transitions cancel capture.
    await page.mouse.move(...await point(170,65));await page.mouse.down();
    await page.evaluate(()=>{window.dispatchEvent(new Event('blur'));window.dispatchEvent(new Event('focus'));});
    await page.mouse.move(...await point(220,65));await page.mouse.up();
    const focused=await capture();values(focused,90,true);
    await start();await page.keyboard.press('F9');await page.waitForTimeout(250);
    const loaded=await capture();values(loaded,90,true);
    assert.equal(memory(loaded).speed_events.Integer,memory(focused).speed_events.Integer);
    assert.equal(memory(loaded).tint_events.Integer,1);await receipt('loaded',loaded);
    await click(250,180);await page.waitForTimeout(100);
    const hud=await capture();assert.equal(hud.ui.active,'hud');values(hud,90,true);
    const before=heroX(hud);await page.keyboard.down('ArrowRight');
    await page.waitForTimeout(500);await page.keyboard.up('ArrowRight');
    const moved=await capture();assert.ok(heroX(moved)>before+20);await receipt('gameplay',moved);
    const png=await page.locator('#game').screenshot({path:path.join(evidence,'gameplay.png')});
    const pixels=await page.evaluate(async data=>{
      const im=new Image();im.src='data:image/png;base64,'+data;await im.decode();
      const c=document.createElement('canvas');c.width=im.width;c.height=im.height;
      const cx=c.getContext('2d');cx.drawImage(im,0,0);const a=cx.getImageData(0,0,c.width,c.height).data;
      let green=0,blue=0;for(let i=0;i<a.length;i+=4){if(a[i]<30&&a[i+1]>220&&a[i+2]<30)green++;if(a[i]<30&&a[i+1]<30&&a[i+2]>220)blue++;}
      return {green,blue};
    },png.toString('base64'));
    assert.ok(pixels.green>=1024,pixels.green);assert.ok(pixels.blue>=64,pixels.blue);
    await page.keyboard.press('Escape');await page.keyboard.press('Tab');
    await page.keyboard.down('Space');await page.waitForTimeout(150);
    const toggled=await capture();values(toggled,90,false);assert.equal(toggled.root.values.fire.Boolean,false);
    const heldToggle=await capture();assert.equal(memory(heldToggle).tint_events.Integer,memory(toggled).tint_events.Integer);
    await page.keyboard.up('Space');await page.keyboard.press('Space');values(await capture(),90,true);
    const preferences=await page.evaluate(k=>JSON.parse(localStorage.getItem(k)),preferencesKey);
    assert.equal(preferences.values.control_speed,90);assert.equal(preferences.values.control_tint,true);
    await start();const fresh=await capture();values(fresh,90,true);
    assert.equal(memory(fresh).speed_events,undefined);assert.equal(memory(fresh).tint_events,undefined);await receipt('fresh-preferences',fresh);
    assert.deepEqual(errors,[]);
    const result={passed:true,relocated_nested_export:true,source_unavailable:true,
      pointer_drag:true,touch_toggle:true,held_key_edges:true,home_end:true,dom_focus_cancels_drag:true,
      modal_gameplay_capture:true,actual_f5_f9:true,script_start_once:true,fresh_preferences:true,
      speed_drives_movement:true,toggle_drives_color:true,pixels,errors,runtime};
    await fs.writeFile(path.join(evidence,'result.json'),JSON.stringify(result,null,2));console.log(JSON.stringify(result));
  } catch(error) {await fs.writeFile(path.join(evidence,'failure.txt'),String(error.stack||error));throw error;}
  finally {if(browser)await browser.close();if(server)await new Promise(resolve=>server.close(resolve));}
})().catch(error=>{console.error(error);process.exitCode=1;});
