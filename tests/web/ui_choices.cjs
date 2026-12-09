// Dropdown/progress inventory and dialogue through actual exported input and saves.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {chromium} = require('playwright');
const repo = path.resolve(__dirname, '../..');
const runtime = path.resolve(process.argv[2] || path.join(repo, 'target/debug/web-runtime'));
const evidence = path.resolve(process.env.WEB_CHOICES_EVIDENCE || path.join(repo, 'target/a09-choices-browser'));
const slotKey = 'kiln:inventory-dialogue-2d:slot:0';
const deploy = '/nested/inventory/';
(async () => {
  let browser, server, page, imageFault;
  await fs.mkdir(evidence, {recursive:true});
  await fs.rm(path.join(evidence,'result.json'), {force:true});
  try {
    const work = await fs.mkdtemp(path.join(os.tmpdir(), 'kiln-choices-'));
    const project = path.join(work,'authoring project');
    await fs.cp(path.join(repo,'samples/inventory_dialogue_2d'),project,{recursive:true});
    const output = path.join(work,'export');
    const log = execFileSync(path.join(repo,'target/debug/kiln-cli'), ['export','--platform','web',
      '--project',path.join(project,'kiln.toml'),'--web-runtime',runtime,'--output',output],
      {cwd:work,env:{...process.env,PATH:''},encoding:'utf8'});
    await fs.writeFile(path.join(evidence,'export.log'),log);
    const relocated = path.join(await fs.mkdtemp(path.join(os.tmpdir(),'kiln-choices-relocated-')),'game folder');
    await fs.rename(output,relocated);await fs.rename(project,path.join(work,'source-unavailable'));
    server = http.createServer(async (request,response) => {
      try {
        const url=new URL(request.url,'http://localhost');
        if (!url.pathname.startsWith(deploy)) {response.writeHead(404);return response.end();}
        const file=path.resolve(relocated,decodeURIComponent(url.pathname.slice(deploy.length)||'index.html'));
        if (!file.startsWith(relocated+path.sep)) {response.writeHead(403);return response.end();}
        if (url.pathname.endsWith('/assets/ui/items.png') && imageFault) {
          response.writeHead(imageFault==='missing'?404:200);return response.end('invalid PNG');
        }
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


    const imagePixels={};
    async function imagePixel(name,x,y,expected) {
      const png=await page.locator('#game').screenshot({path:path.join(evidence,name+'.png')});
      const actual=await page.evaluate(async ({data,x,y})=>{
        const im=new Image();im.src='data:image/png;base64,'+data;await im.decode();
        const c=document.createElement('canvas');c.width=im.width;c.height=im.height;
        const ctx=c.getContext('2d');ctx.drawImage(im,0,0);
        return Array.from(ctx.getImageData(Math.floor(x*im.width/320),Math.floor(y*im.height/240),1,1).data).slice(0,3);
      },{data:png.toString('base64'),x,y});
      assert.ok(actual.every((v,i)=>Math.abs(v-expected[i])<=3),`${name}: ${actual} expected ${expected}`);
      imagePixels[name]=actual;
    }
    const memory=s=>s.attached.ui.memory.values;
    const number=v=>v?.Float??v?.Integer??0;
    const widget=(s,screen,id)=>s.ui.widgets[screen].find(w=>w.id===id);
    const health=s=>widget(s,'inventory','health').progress_value;
    const selected=s=>widget(s,'inventory','item').dropdown_selected;
    const heroX=s=>s.scene.entities.find(e=>e.id==='hero').components.find(c=>c.type==='Transform').x;
    async function pad(index,pressed) {await page.evaluate(({index,pressed})=>window.padButtons[index]=pressed,{index,pressed});await page.waitForTimeout(100);}
    async function expect(screen,value) {
      const s=await capture();assert.equal(s.ui.active,screen);if(value!==undefined)assert.equal(selected(s),value);
      assert.equal(memory(s).starts.Integer,1);return s;
    }
    await start();const initial=await expect('inventory','potion');assert.equal(health(initial),40);
    assert.equal(widget(initial,'inventory','item_icon').image,'potion');await imagePixel('potion-icon',280,25,[255,128,0]);
    await click(160,65);await expect('inventory','potion');
    // The disabled key row covers Dialogue. It must neither select nor click through.
    await click(240,125);const disabled=await expect('inventory','potion');assert.equal(number(memory(disabled).item_events),0);
    await page.keyboard.press('Escape');await expect('inventory','potion');
    await click(160,65);await expect('inventory','potion');await click(240,218);
    await expect('inventory','potion'); // Outside press closes, consuming the underlying Play.
    await click(80,125);const consumed=await expect('inventory','');assert.equal(health(consumed),60);
    assert.equal(widget(consumed,'inventory','item').dropdown_options.length,2);
    await click(160,65);await expect('inventory','');await page.touchscreen.tap(...await point(240,125));
    const mapped=await expect('inventory','map');assert.equal(memory(mapped).item_events.Integer,1);
    assert.equal(mapped.game_data.last_item_event.Text,'map');
    assert.equal(widget(mapped,'inventory','item_icon').image,'map');await imagePixel('map-icon',280,25,[255,255,0]);
    await click(160,65);const savedOpen=await expect('inventory','map');
    assert.equal(heroX(savedOpen),40);assert.equal(number(savedOpen.root.values.axis),0);
    await receipt('consumed-open-popup',savedOpen);
    // Fresh runtime loads the dynamic options, progress and Start-once state, not a popup.
    await start();await page.keyboard.press('F9');await page.waitForTimeout(150);
    const loaded=await expect('inventory','map');assert.equal(health(loaded),60);
    assert.equal(widget(loaded,'inventory','item').dropdown_options.length,2);assert.equal(memory(loaded).item_events.Integer,1);
    assert.equal(widget(loaded,'inventory','item_icon').image,'map');await imagePixel('restored-map',280,25,[255,255,0]);
    await click(240,125);await expect('dialogue','map');await imagePixel('keeper-portrait',282,211,[160,64,224]);
    await page.keyboard.down('ArrowRight');await page.waitForTimeout(150);
    const reply=await expect('dialogue');assert.equal(widget(reply,'dialogue','reply').dropdown_selected,'leave');assert.equal(memory(reply).reply_events.Integer,1);
    const held=await expect('dialogue');assert.equal(memory(held).reply_events.Integer,1);await page.keyboard.up('ArrowRight');
    await page.keyboard.press('Home');await expect('dialogue');
    await page.keyboard.press('Enter');await expect('dialogue');await pad(13,true);await pad(13,false);await pad(0,true);await pad(0,false);
    const padChoice=await expect('dialogue');assert.equal(widget(padChoice,'dialogue','reply').dropdown_selected,'leave');
    await page.keyboard.press('Enter');await expect('dialogue');await pad(1,true);await pad(1,false);
    await expect('dialogue'); // Cancel closes the popup rather than returning to inventory.
    await page.keyboard.press('Home');await click(80,165);const confirmed=await expect('dialogue');
    assert.equal(widget(confirmed,'dialogue','portrait').image,'keeper_happy');await imagePixel('happy-portrait',282,211,[240,96,160]);
    await click(240,165);const earned=await expect('inventory','map');assert.equal(health(earned),100);
    assert.equal(widget(earned,'inventory','quest').progress_value,1);
    assert.equal(widget(earned,'inventory','item').dropdown_options.find(o=>o.id==='key').enabled,true);
    await click(160,65);await expect('inventory','map');await page.keyboard.press('Home');await expect('inventory','map');await page.keyboard.press('Enter');
    await expect('inventory','key');await imagePixel('earned-key-icon',280,25,[0,255,255]);await click(80,125);const equipped=await expect('inventory','key');assert.equal(equipped.game_data.equipped.Boolean,true);
    await page.locator('#game').screenshot({path:path.join(evidence,'completed-inventory.png')});
    await click(240,218);const hud=await expect('hud','key');await imagePixel('hud-badge',292,22,[0,255,255]);const before=heroX(hud);
    await page.keyboard.down('ArrowRight');await page.waitForTimeout(500);await page.keyboard.up('ArrowRight');
    const moved=await expect('hud','key');assert.ok(heroX(moved)>before+20);
    const png=await page.locator('#game').screenshot({path:path.join(evidence,'gameplay.png')});
    const pixels=await page.evaluate(async data=>{
      const im=new Image();im.src='data:image/png;base64,'+data;await im.decode();const c=document.createElement('canvas');c.width=im.width;c.height=im.height;
      const ctx=c.getContext('2d');ctx.drawImage(im,0,0);const a=ctx.getImageData(0,0,c.width,c.height).data;
      let green=0,blue=0;for(let i=0;i<a.length;i+=4){if(a[i]<30&&a[i+1]>220&&a[i+2]<30)green++;if(a[i]<30&&a[i+1]<30&&a[i+2]>220)blue++;}return {green,blue};
    },png.toString('base64'));
    assert.ok(pixels.green>=1024,pixels.green);assert.ok(pixels.blue>=64,pixels.blue);await receipt('gameplay',moved);
    await start();await page.keyboard.press('F9');await page.waitForTimeout(150);
    const resumed=await expect('hud','key');assert.equal(heroX(resumed),heroX(moved));assert.equal(health(resumed),100);
    assert.equal(resumed.game_data.consumed.Boolean,true);assert.equal(resumed.game_data.equipped.Boolean,true);
    assert.equal(memory(resumed).item_events.Integer,memory(moved).item_events.Integer);await receipt('resumed',resumed);
    assert.equal(widget(resumed,'dialogue','portrait').image,'keeper_happy');await imagePixel('restored-hud-badge',292,22,[0,255,255]);
    assert.deepEqual(errors,[]);
    const startupRefusals=[];
    const beforeFailureSlot=await page.evaluate(k=>localStorage.getItem(k),slotKey);
    for (imageFault of ['missing','corrupt']) {
      await page.goto(`http://127.0.0.1:${server.address().port}${deploy}`);
      await page.waitForFunction(()=>['ready','error'].includes(document.querySelector('#gate').dataset.state),null,{timeout:60000});
      assert.equal(await page.locator('#gate').getAttribute('data-state'),'error');
      const message=await page.locator('#status').textContent();assert.match(message,/image|items\.png/i);
      assert.equal(await page.locator('#start').textContent(),'Reload game');
      assert.equal(await page.locator('#game').getAttribute('aria-hidden'),'true');
      assert.equal(await page.evaluate(k=>localStorage.getItem(k),slotKey),beforeFailureSlot);
      startupRefusals.push({fault:imageFault,message});await page.screenshot({path:path.join(evidence,'refused-'+imageFault+'.png')});
    }

    assert.deepEqual(errors,[]);
    imageFault=undefined;await page.locator('#start').click();
    await page.waitForFunction(()=>document.querySelector('#gate').dataset.state==='ready');
    assert.equal(await page.evaluate(k=>localStorage.getItem(k),slotKey),beforeFailureSlot);
    await page.locator('#start').click();await page.waitForFunction(()=>document.querySelector('#gate').hidden);
    await expect('inventory','potion');await imagePixel('recovered-potion',280,25,[255,128,0]);
    assert.deepEqual(errors,[]);
    const result={passed:true,startup_recovery:true,relocated_nested_export:true,source_unavailable:true,
      keyboard_gamepad_and_touch:true,disabled_rows_never_click_through:true,outside_click_consumed:true,
      typed_choice_events:true,held_keys_once:true,popup_cancel_keeps_screen:true,
      consume_updates_dynamic_inventory:true,dialogue_unlocks_item:true,progress_values_drive_proof:true,
      named_atlas_images_and_saved_swaps:true,imagePixels,startupRefusals,actual_f5_f9:true,options_selection_and_progress_restored:true,transient_popup_not_restored:true,
      script_start_once:true,gameplay_movement:true,pixels,errors,runtime};
    await fs.writeFile(path.join(evidence,'result.json'),JSON.stringify(result,null,2));console.log(JSON.stringify(result));
  } catch(error) {if(page)await page.locator('#game').screenshot({path:path.join(evidence,'failure.png')}).catch(()=>{});await fs.writeFile(path.join(evidence,'failure.txt'),String(error.stack||error));throw error;}
  finally {if(browser)await browser.close();if(server)await new Promise(resolve=>server.close(resolve));}
})().catch(error=>{console.error(error);process.exitCode=1;});
