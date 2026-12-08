// Exercise inside-trigger F5/F9 continuity from a relocated browser artifact.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {chromium} = require('playwright');
const repo = path.resolve(__dirname, '../..');
const runtime = path.resolve(process.argv[2] || path.join(repo, 'target/debug/web-runtime'));
const cli = path.join(repo, 'target/debug/kiln-cli');
const evidence = path.resolve(process.env.WEB_CONTACT_EVIDENCE || path.join(repo, 'target/a08-contact-browser-live'));
const deploy = '/nested/contact-save/';
const slotKey = 'kiln:contact-save-2d:slot:0';

function counts(saved, exits) {
  assert.equal(saved.root.values.query_enters.Integer, 1);
  assert.equal(saved.root.values.query_exits?.Integer || 0, exits);
  for (const id of ['hero', 'zone']) {
    const memory = saved.attached[id].memory.values;
    assert.equal(memory.enters.Integer, 1, id);
    assert.equal(memory.exits?.Integer || 0, exits, id);
    assert.equal(memory.inside.Boolean, exits === 0, id);
    assert.equal(memory.bad_order, undefined, id);
  }
}

(async () => {
  let browser, server;
  await fs.mkdir(evidence, {recursive:true});
  await fs.rm(path.join(evidence, 'result.json'), {force:true});
  try {
    const work = await fs.mkdtemp(path.join(os.tmpdir(), 'kiln-contact-save-'));
    const project = path.join(work, 'authoring project');
    await fs.cp(path.join(repo, 'samples/contact_save_2d'), project, {recursive:true});
    const output = path.join(work, 'exported');
    const log = execFileSync(cli, ['export','--platform','web','--project',path.join(project,'kiln.toml'),
      '--web-runtime',runtime,'--output',output], {cwd:work, env:{...process.env,PATH:''}, encoding:'utf8'});
    await fs.writeFile(path.join(evidence,'export.log'), log);
    const relocated = path.join(await fs.mkdtemp(path.join(os.tmpdir(), 'kiln-contact-relocated-')), 'game folder');
    await fs.rename(output, relocated); await fs.rename(project, path.join(work,'source-unavailable'));
    server = http.createServer(async (request,response) => {
      try {
        const url = new URL(request.url,'http://localhost');
        if (!url.pathname.startsWith(deploy)) {response.writeHead(404);return response.end();}
        const file = path.resolve(relocated,decodeURIComponent(url.pathname.slice(deploy.length) || 'index.html'));
        if (!file.startsWith(relocated+path.sep)) {response.writeHead(403);return response.end();}
        response.setHeader('Content-Type',({'.html':'text/html','.js':'text/javascript','.wasm':'application/wasm','.png':'image/png'})[path.extname(file)] || 'text/plain');
        response.end(await fs.readFile(file));
      } catch {response.writeHead(404);response.end();}
    });
    await new Promise(resolve => server.listen(0,'127.0.0.1',resolve));
    browser = await chromium.launch({executablePath:process.env.CHROMIUM_PATH || undefined,headless:true,
      args:['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader','--disable-webgpu']});
    const page = await browser.newPage({viewport:{width:800,height:500}});
    const errors = []; page.on('pageerror',error => errors.push(String(error)));
    const url = `http://127.0.0.1:${server.address().port}${deploy}`;
    async function start() {
      await page.goto(url);
      await page.waitForFunction(() => ['ready','error'].includes(document.querySelector('#gate').dataset.state),null,{timeout:60000});
      assert.equal(await page.locator('#gate').getAttribute('data-state'),'ready',await page.locator('#status').textContent());
      await page.locator('#start').click();
      await page.waitForFunction(() => document.querySelector('#gate').hidden);
    }
    async function green() {
      const png = await page.locator('#game').screenshot();
      return page.evaluate(async data => {
        const image = new Image();image.src='data:image/png;base64,'+data;await image.decode();
        const canvas=document.createElement('canvas');canvas.width=image.width;canvas.height=image.height;
        const context=canvas.getContext('2d');context.drawImage(image,0,0);
        const p=context.getImageData(Math.floor(image.width/2),Math.floor(image.height/8),1,1).data;
        return p[1]>220 && p[0]<30 && p[2]<30;
      },png.toString('base64'));
    }
    async function waitGreen() {
      const until=Date.now()+15000;
      while (Date.now()<until) {if (await green()) return;await page.waitForTimeout(50);}
      throw new Error('Live contact proof did not turn green');
    }
    async function capture() {
      const old=await page.evaluate(key => localStorage.getItem(key),slotKey);
      await page.keyboard.press('F5');
      await page.waitForFunction(({key,old}) => {const value=localStorage.getItem(key);return value!==null && value!==old;},{key:slotKey,old},{timeout:10000});
      return page.evaluate(key => JSON.parse(localStorage.getItem(key)),slotKey);
    }
    await start();await waitGreen();
    const first=await capture();counts(first,0);assert.deepEqual(first.collision_pairs,[['hero','zone']]);
    await fs.writeFile(path.join(evidence,'inside.json'),JSON.stringify(first,null,2));
    await page.locator('#game').screenshot({path:path.join(evidence,'inside.png')});
    await start();await page.keyboard.press('F9');await page.waitForTimeout(350);await waitGreen();
    const loaded=await capture();counts(loaded,0);assert.deepEqual(loaded.collision_pairs,[['hero','zone']]);
    assert.ok(loaded.root.frame>first.root.frame);
    await fs.writeFile(path.join(evidence,'loaded-inside.json'),JSON.stringify(loaded,null,2));
    await page.keyboard.down('ArrowRight');
    try {await page.waitForTimeout(1200);} finally {await page.keyboard.up('ArrowRight');}
    const outside=await capture();counts(outside,1);assert.deepEqual(outside.collision_pairs,[]);await waitGreen();
    await fs.writeFile(path.join(evidence,'outside.json'),JSON.stringify(outside,null,2));
    await start();await page.keyboard.press('F9');await page.waitForTimeout(350);await waitGreen();
    const resumed=await capture();counts(resumed,1);assert.deepEqual(resumed.collision_pairs,[]);
    await fs.writeFile(path.join(evidence,'loaded-outside.json'),JSON.stringify(resumed,null,2));
    await page.locator('#game').screenshot({path:path.join(evidence,'loaded-outside.png')});
    assert.deepEqual(errors,[]);
    const result={passed:true,relocated_nested_export:true,source_unavailable:true,actual_f5_f9:true,
      inside_enter_never_repeated:true,right_input_exits_once:true,outside_reload_no_replay:true,
      actor_sensor_and_query_counts_exact:true,logical_pairs_saved:true,errors,
      scope:'Chromium/SwiftShader; logical contact continuity, no general solver snapshot claim'};
    await fs.writeFile(path.join(evidence,'result.json'),JSON.stringify(result,null,2)+'\n');console.log(JSON.stringify(result));
  } catch (error) {
    await fs.writeFile(path.join(evidence,'failure.json'),JSON.stringify({message:String(error),stack:error.stack},null,2));throw error;
  } finally {
    if (browser) await browser.close();if (server) await new Promise(resolve => server.close(resolve));
  }
})().catch(error => {console.error(error);process.exitCode=1;});
