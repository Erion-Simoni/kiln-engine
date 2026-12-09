// Shared remapping through actual input, persistence and independent gameplay slots.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {chromium} = require('playwright');
const repo = path.resolve(__dirname, '../..');
const runtime = path.resolve(process.argv[2] || path.join(repo, 'target/debug/web-runtime'));
const evidence = path.resolve(process.env.WEB_REMAP_EVIDENCE || path.join(repo, 'target/a09-remap-browser'));
const slotKey = 'kiln:input-remapping-2d:slot:0';
const preferencesKey = 'kiln:input-remapping-2d:preferences';
const deploy = '/nested/remapping/';
(async () => {
  let browser, server, page;
  await fs.mkdir(evidence, {recursive:true});
  await fs.rm(path.join(evidence,'result.json'), {force:true});
  try {
    const work = await fs.mkdtemp(path.join(os.tmpdir(), 'kiln-remap-'));
    const project = path.join(work,'authoring project');
    await fs.cp(path.join(repo,'samples/input_remapping_2d'),project,{recursive:true});
    const output = path.join(work,'export');
    const log = execFileSync(path.join(repo,'target/debug/kiln-cli'), ['export','--platform','web',
      '--project',path.join(project,'kiln.toml'),'--web-runtime',runtime,'--output',output],
      {cwd:work,env:{...process.env,PATH:''},encoding:'utf8'});
    await fs.writeFile(path.join(evidence,'export.log'),log);
    const relocated = path.join(await fs.mkdtemp(path.join(os.tmpdir(),'kiln-remap-relocated-')),'game folder');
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
    const context=await browser.newContext({viewport:{width:800,height:500},hasTouch:true});
    await context.addInitScript(()=>{
      window.padButtons=Array(17).fill(false);window.padConnected=true;
      const pad=Object.create(Gamepad.prototype);
      Object.defineProperties(pad,{connected:{get:()=>window.padConnected},axes:{get:()=>[0,0,0,0]},buttons:{get:()=>window.padButtons.map(pressed=>{
        const b=Object.create(GamepadButton.prototype);Object.defineProperties(b,{pressed:{value:pressed},value:{value:pressed?1:0},touched:{value:pressed}});return b;
      })}});navigator.getGamepads=()=>window.padConnected?[pad]:[];
    });
    page=await context.newPage();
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
      const saved=await page.evaluate(k=>JSON.parse(localStorage.getItem(k)),slotKey);
      await fs.writeFile(path.join(evidence,'latest-snapshot.json'),JSON.stringify(saved,null,2));return saved;
    }
    async function point(x,y) {
      const box=await page.locator('#game').boundingBox();
      return [box.x+x*box.width/320,box.y+y*box.height/240];
    }
    async function click(x,y) {await page.mouse.click(...await point(x,y));}
    async function receipt(name,s) {await fs.writeFile(path.join(evidence,name+'.json'),JSON.stringify(s,null,2));}

    const memory=s=>s.attached.ui.memory.values;
    const number=v=>v?.Float??v?.Integer??0;
    const fires=s=>number(s.root.values.fires);
    const binding=s=>s.game_data.binding.Text;
    const status=s=>s.game_data.capture_status.Text;
    async function expect(label,state) {
      const s=await capture();assert.equal(binding(s),label);if(state)assert.equal(status(s),state);
      assert.equal(memory(s).starts.Integer,1);return s;
    }
    async function pad(index,pressed) {await page.evaluate(({index,pressed})=>window.padButtons[index]=pressed,{index,pressed});await page.waitForTimeout(100);}
    await start();await expect('Space','idle');
    // Keyboard opening input is ignored until release; Escape cancels without a screen action.
    await page.keyboard.down('Enter');await page.waitForTimeout(150);await expect('Space','waiting');
    await page.keyboard.up('Enter');await page.keyboard.press('Escape');
    assert.equal((await expect('Space','cancelled')).ui.active,'settings');
    await page.touchscreen.tap(...await point(160,70));await expect('Space','waiting');await page.keyboard.down('j');await page.waitForTimeout(120);
    const held=await expect('J','saved');assert.equal(fires(held),0);assert.equal(held.root.values.fire.Boolean,false);
    await expect('J','saved');await page.keyboard.up('j');await click(160,190);
    await page.keyboard.down('j');await page.waitForTimeout(350);await page.keyboard.up('j');
    const savedJ=await expect('J');assert.equal(savedJ.ui.active,'hud');assert.ok(fires(savedJ)>0);await receipt('saved-j',savedJ);
    await page.keyboard.press('Space');assert.equal(fires(await expect('J')),fires(savedJ));
    // Write a newer preference, then load the older gameplay slot before another F5.
    await page.keyboard.press('Escape');assert.equal((await expect('J')).ui.active,'settings');await click(160,70);await expect('J','waiting');
    await page.keyboard.down('Control');await page.keyboard.down('k');await page.waitForTimeout(100);
    await page.keyboard.up('k');await page.keyboard.up('Control');
    await page.waitForFunction(k=>JSON.parse(localStorage.getItem(k)).input_bindings.fire[0].ctrl,preferencesKey);
    await page.keyboard.press('F9');await page.waitForTimeout(150);
    const loaded=await expect('Ctrl + K','idle');assert.equal(loaded.ui.active,'settings');assert.equal(fires(loaded),fires(savedJ));
    await click(160,190);
    await page.keyboard.press('k');assert.equal(fires(await expect('Ctrl + K')),fires(loaded));
    await page.keyboard.down('Control');await page.keyboard.down('k');await page.waitForTimeout(300);
    await page.keyboard.up('k');await page.keyboard.up('Control');
    const chord=await expect('Ctrl + K');assert.ok(fires(chord)>fires(loaded));await receipt('loaded-newer-chord',chord);
    await page.keyboard.press('Escape');assert.equal((await expect('Ctrl + K')).ui.active,'settings');await click(160,70);await expect('Ctrl + K','waiting');await pad(1,true);
    assert.equal((await expect('GamepadBtn(1)','saved')).ui.active,'settings');await pad(1,false);
    await click(160,70);await expect('GamepadBtn(1)','waiting');await pad(2,true);await expect('GamepadBtn(3)','saved');await pad(2,false);
    await click(160,190);const beforePad=await expect('GamepadBtn(3)');
    await pad(2,true);const activePad=await expect('GamepadBtn(3)');assert.ok(fires(activePad)>fires(beforePad));
    await page.evaluate(()=>window.padConnected=false);await page.waitForTimeout(100);
    const disconnected=await expect('GamepadBtn(3)');assert.equal(disconnected.root.values.fire.Boolean,false);
    await receipt('gamepad-disconnected',disconnected);
    await page.evaluate(()=>{window.padButtons.fill(false);window.padConnected=true;});
    await start();const fresh=await expect('GamepadBtn(3)','idle');assert.equal(fires(fresh),0);
    await receipt('fresh-preferences',fresh);
    await click(160,110);await expect('Space','saved');
    const original=await page.evaluate(k=>localStorage.getItem(k),preferencesKey);
    await page.evaluate(key=>{
      window.originalSet=Storage.prototype.setItem;
      Storage.prototype.setItem=function(k,v){if(k===key)throw new DOMException('quota','QuotaExceededError');return window.originalSet.call(this,k,v);};
    },preferencesKey);
    await click(160,70);await expect('Space','waiting');await page.keyboard.press('r');const refused=await expect('Space','error');
    assert.ok(refused.ui.widgets.settings.find(w=>w.id==='error').text.includes('Could not save preferences'));
    assert.equal(await page.evaluate(k=>localStorage.getItem(k),preferencesKey),original);
    await receipt('quota-refused',refused);
    await page.evaluate(()=>Storage.prototype.setItem=window.originalSet);
    await page.evaluate(k=>localStorage.setItem(k,'{broken'),preferencesKey);await start();
    await click(160,70);await expect('Space','waiting');await page.keyboard.press('r');await expect('Space','error');
    assert.equal(await page.evaluate(k=>localStorage.getItem(k),preferencesKey),'{broken');
    await page.locator('#game').screenshot({path:path.join(evidence,'corruption-preserved.png')});
    assert.deepEqual(errors,[]);
    const result={passed:true,relocated_nested_export:true,source_unavailable:true,
      keyboard_touch_capture:true,opening_held_key_ignored:true,escape_cancels:true,
      typed_modifier_chord:true,gamepad_api_capture:true,gamepad_cancel_token_consumed:true,
      software_disconnect_releases_action:true,actual_f5_f9:true,newer_preferences_survive_old_save:true,
      fresh_preferences:true,reset_defaults:true,quota_preserves_bindings_and_bytes:true,
      corrupt_preferences_preserved:true,errors,runtime,scope:'Chromium/SwiftShader, software Gamepad API; no physical hardware certification'};
    await fs.writeFile(path.join(evidence,'result.json'),JSON.stringify(result,null,2));console.log(JSON.stringify(result));
  } catch(error) {if(page)await page.locator('#game').screenshot({path:path.join(evidence,'failure.png')}).catch(()=>{});await fs.writeFile(path.join(evidence,'failure.txt'),String(error.stack||error));throw error;}
  finally {if(browser)await browser.close();if(server)await new Promise(resolve=>server.close(resolve));}
})().catch(error=>{console.error(error);process.exitCode=1;});
