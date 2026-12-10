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
const evidence = path.resolve(process.env.WEB_LISTS_EVIDENCE || path.join(repo, 'target/a09-lists-browser'));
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
    const data=s=>widget(s,'library','catalogue_items');
    const first=s=>data(s).list_first_visible;
    const choice=s=>data(s).list_selected;
    const eventCount=s=>memory(s).catalogue_events?.Integer||0;
    await start();await expect('inventory');await click(240,218);await expect('hud');
    await click(60,220);let current=await expect('library');
    assert.equal(first(current),0);assert.equal(choice(current),'potion');
    await imagePixel('potion-catalogue',286,62,[255,128,0]);
    await imagePixel('selected-row',25,55,[108,170,211]);
    await imagePixel('below-clipped-list',25,154,[56,69,89]);
    await click(100,80);current=await expect('library');assert.equal(choice(current),'potion');assert.equal(eventCount(current),0);
    await page.mouse.move(...await point(100,100));await page.mouse.wheel(0,320);
    current=await expect('library');assert.equal(first(current),8);assert.equal(choice(current),'potion');assert.equal(eventCount(current),0);
    await receipt('wheel-without-selection',current);await imagePixel('scrolled-unselected-row',25,55,[80,97,124]);
    await click(100,80);current=await expect('library');assert.equal(choice(current),'relic_06');assert.equal(first(current),8);assert.equal(eventCount(current),1);
    assert.equal(current.game_data.last_catalogue_event.Text,'relic_06');await imagePixel('selected-relic-icon',286,62,[255,255,0]);
    await page.keyboard.press('End');current=await expect('library');assert.equal(choice(current),'relic_16');assert.equal(first(current),16);
    await page.keyboard.down('ArrowUp');await page.waitForTimeout(180);current=await expect('library');assert.equal(choice(current),'relic_15');
    assert.equal(eventCount(await expect('library')),eventCount(current));await page.keyboard.up('ArrowUp');
    await page.keyboard.press('PageUp');current=await expect('library');assert.equal(choice(current),'relic_11');
    await page.keyboard.press('Home');await expect('library');await pad(13,true);await pad(13,false);
    current=await expect('library');assert.equal(choice(current),'map');assert.equal(first(current),0);
    const events=eventCount(current), client=await context.newCDPSession(page);
    const from=await point(100,135),to=await point(100,48);
    await client.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:from[0],y:from[1]}]});
    await page.waitForTimeout(80);
    await client.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:to[0],y:to[1]}]});
    await page.waitForTimeout(80);
    await client.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
    current=await expect('library');assert.equal(first(current),3);assert.equal(choice(current),'map');assert.equal(eventCount(current),events);
    await client.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:from[0],y:from[1]}]});await page.waitForTimeout(80);
    await client.send('Input.dispatchTouchEvent',{type:'touchCancel',touchPoints:[]});
    const saved=await expect('library');assert.equal(choice(saved),'map');assert.equal(first(saved),3);assert.equal(eventCount(saved),events);await receipt('saved-after-swipe',saved);
    await start();await page.keyboard.press('F9');await page.waitForTimeout(150);const loaded=await expect('library');
    assert.equal(choice(loaded),'map');assert.equal(first(loaded),3);assert.equal(eventCount(loaded),events);await receipt('loaded',loaded);
    await page.keyboard.press('End');await expect('library');await click(80,180);const inspected=await expect('library');assert.equal(inspected.game_data.inspected_item.Text,'relic_16');
    await click(240,227);const hud=await expect('hud');const before=heroX(hud);
    await page.keyboard.down('ArrowRight');await page.waitForTimeout(500);await page.keyboard.up('ArrowRight');const moved=await expect('hud');assert.ok(heroX(moved)>before+20);
    assert.deepEqual(errors,[]);
    const result={passed:true,relocated_nested_export:true,source_unavailable:true,visible_rows_clipped:true,
      disabled_row_does_not_click_through:true,wheel_does_not_select:true,typed_pointer_selection:true,
      keyboard_endpoints_and_pages:true,held_key_once:true,software_gamepad_skips_disabled:true,
      touch_swipe_does_not_select:true,touch_cancel_clears_gesture:true,actual_f5_f9:true,
      independent_scroll_and_selection_restore:true,script_start_once:true,inspection_updates_game_data:true,
      back_and_gameplay_movement:true,imagePixels,errors,runtime};
    await fs.writeFile(path.join(evidence,'result.json'),JSON.stringify(result,null,2));console.log(JSON.stringify(result));
  } catch(error) {if(page)await page.locator('#game').screenshot({path:path.join(evidence,'failure.png')}).catch(()=>{});await fs.writeFile(path.join(evidence,'failure.txt'),String(error.stack||error));throw error;}
  finally {if(browser)await browser.close();if(server)await new Promise(resolve=>server.close(resolve));}
})().catch(error=>{console.error(error);process.exitCode=1;});
