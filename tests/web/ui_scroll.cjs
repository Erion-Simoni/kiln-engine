// Saved scrolling catalogue through actual exported input, pixels and persistence.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {chromium} = require('playwright');
const repo = path.resolve(__dirname, '../..');
const runtime = path.resolve(process.argv[2] || path.join(repo, 'target/debug/web-runtime'));
const evidence = path.resolve(process.env.WEB_SCROLL_EVIDENCE || path.join(repo, 'target/a09-scroll-browser'));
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
    await context.addInitScript(()=>{
      window.slotWrites=0;const set=Storage.prototype.setItem;
      Storage.prototype.setItem=function(key,value){const result=set.call(this,key,value);if(key==='kiln:inventory-dialogue-2d:slot:0')window.slotWrites++;return result;};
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
      const old=await page.evaluate(()=>window.slotWrites);
      await page.keyboard.press('F5');
      await page.waitForFunction(old=>window.slotWrites>old,old);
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
    const scroll=s=>widget(s,'satchel','cards_scroll').scroll_offset;
    const pixels=s=>scroll(s)*344;
    const clicks=s=>memory(s).card_clicks?.Integer||0;
    const near=(actual,expected)=>assert.ok(Math.abs(actual-expected)<.02,`${actual} != ${expected}`);
    await start();await expect('inventory');await click(240,218);await expect('hud');await click(250,220);
    const initial=await expect('satchel');near(pixels(initial),0);assert.equal(initial.ui.focus,'take_0');
    await imagePixel('first-card',44,64,[255,128,0]);await imagePixel('clipped-above',44,36,[56,69,89]);await imagePixel('clipped-below',44,179,[56,69,89]);
    await page.mouse.move(...await point(180,100));await page.mouse.wheel(0,120);
    const browsed=await expect('satchel');near(pixels(browsed),120);assert.equal(browsed.ui.focus,'take_0');assert.equal(clicks(browsed),0);
    await imagePixel('scrolled-map-card',44,104,[255,255,0]);await receipt('browsed-without-focus-jump',browsed);
    await click(180,100);let current=await expect('satchel');assert.equal(current.game_data.inspected_card.Text,'card_2');assert.equal(clicks(current),1);
    await page.keyboard.press('Tab');current=await expect('satchel');assert.equal(current.ui.focus,'take_3');near(pixels(current),136);assert.equal(clicks(current),1);
    await click(297,174);near(pixels(await expect('satchel')),344);
    await page.keyboard.press('Home');near(pixels(await expect('satchel')),0);
    await page.keyboard.press('PageDown');near(pixels(await expect('satchel')),122.4);
    await page.keyboard.down('ArrowDown');await page.waitForTimeout(180);current=await expect('satchel');near(pixels(current),162.4);
    near(pixels(await expect('satchel')),162.4);await page.keyboard.up('ArrowDown');
    await page.keyboard.press('End');near(pixels(await expect('satchel')),344);await page.keyboard.press('Home');near(pixels(await expect('satchel')),0);
    const client=await context.newCDPSession(page),from=await point(180,140),to=await point(180,60);
    await client.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:from[0],y:from[1]}]});await page.waitForTimeout(80);
    await client.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:to[0],y:to[1]}]});await page.waitForTimeout(80);
    await client.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});current=await expect('satchel');near(pixels(current),80);assert.equal(clicks(current),1);
    await client.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:to[0],y:to[1]}]});await page.waitForTimeout(80);
    await client.send('Input.dispatchTouchEvent',{type:'touchCancel',touchPoints:[]});current=await expect('satchel');assert.equal(clicks(current),1);
    await page.mouse.move(...await point(180,100));await page.mouse.wheel(0,200);const saved=await expect('satchel');near(pixels(saved),280);assert.equal(saved.ui.focus,'take_1');await receipt('saved-with-offscreen-focus',saved);
    await start();await page.keyboard.press('F9');await page.waitForTimeout(150);const loaded=await expect('satchel');near(pixels(loaded),280);assert.equal(loaded.ui.focus,'take_1');assert.equal(clicks(loaded),1);await receipt('loaded',loaded);
    await page.keyboard.press('Tab');current=await expect('satchel');assert.equal(current.ui.focus,'take_2');near(pixels(current),168);
    await click(297,174);near(pixels(await expect('satchel')),344);await click(180,116);current=await expect('satchel');assert.equal(current.game_data.inspected_card.Text,'card_5');assert.equal(clicks(current),2);
    await click(80,224);current=await expect('satchel');near(pixels(current),0);assert.equal(clicks(current),2);
    await click(240,224);const hud=await expect('hud');const before=heroX(hud);
    await page.keyboard.down('ArrowRight');await page.waitForTimeout(500);await page.keyboard.up('ArrowRight');const moved=await expect('hud');assert.ok(heroX(moved)>before+20);
    assert.deepEqual(errors,[]);
    const result={passed:true,relocated_nested_export:true,source_unavailable:true,rich_child_cards:true,clipped_images_and_text:true,
      wheel_preserves_focus_without_activation:true,typed_child_events:true,keyboard_focus_reveal:true,scrollbar_endpoints_pages_and_held_once:true,
      touch_swipe_cancels_child_click:true,touch_cancel_clears_capture:true,actual_f5_f9:true,offscreen_focus_and_offset_restore_independently:true,
      script_start_once:true,script_reset_without_child_events:true,inspection_game_data:true,back_and_movement:true,imagePixels,errors,runtime};
    await fs.writeFile(path.join(evidence,'result.json'),JSON.stringify(result,null,2));console.log(JSON.stringify(result));
  } catch(error) {if(page)await page.locator('#game').screenshot({path:path.join(evidence,'failure.png')}).catch(()=>{});await fs.writeFile(path.join(evidence,'failure.txt'),String(error.stack||error));throw error;}
  finally {if(browser)await browser.close();if(server)await new Promise(resolve=>server.close(resolve));}
})().catch(error=>{console.error(error);process.exitCode=1;});
