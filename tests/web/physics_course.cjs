// Run the combined platform course and save across active checkpoint removal.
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
const evidence = path.resolve(process.env.WEB_COURSE_EVIDENCE || path.join(repo, 'target/a08-course-browser-live'));
const deploy = '/nested/physics-course/';
const slotKey = 'kiln:platforms-2d:slot:0';

function counts(saved, exits) {
  for (const values of [saved.root.values,saved.attached.rider.memory.values]) {
    assert.equal(values.course_enters.Integer,1);
    assert.equal(values.course_exits?.Integer || 0,exits);
  }
}
function passed(saved) {
  counts(saved,1);
  for (const key of ['horizontal_carried','lift_carried','lift_dropped','one_way_landed','shelf_dropped',
    'stair_climbed','slope_climbed','joint_moved','sensor_query','removed_query','floor_query','listener_counts_ok']) {
    assert.equal(saved.game_data[key].Boolean,true,key);
  }
  assert.equal(saved.root.values.passed.Boolean,true);
  assert.equal(saved.root.values.course_passed.Boolean,true);
  assert.equal(saved.scene.entities.some(entity => entity.id==='checkpoint'),false);
  assert.equal(saved.collision_pairs.some(pair => pair.includes('checkpoint')),false);
  const gate=saved.scene.entities.find(entity => entity.id==='gate');
  const pose=gate.components.find(component => component.type==='Transform');
  assert.ok(pose.x>=49.9 && pose.x<=50.5 && Math.abs(pose.y-170)<0.001,JSON.stringify(pose));
  const joint=gate.components.find(component => component.type==='Joint').joint;
  assert.equal(joint.motor_speed,12);assert.equal(joint.upper_translation,30);assert.equal(joint.enable_limit,true);
}

(async () => {
  let browser, server;
  await fs.mkdir(evidence, {recursive:true});
  for (const name of ['result.json','failure.json']) await fs.rm(path.join(evidence,name), {force:true});
  try {
    const work = await fs.mkdtemp(path.join(os.tmpdir(), 'kiln-physics-course-'));
    const project = path.join(work, 'authoring project');
    await fs.cp(path.join(repo, 'samples/platforms_2d'), project, {recursive:true});
    const output = path.join(work, 'exported');
    const log = execFileSync(cli, ['export','--platform','web','--project',path.join(project,'kiln.toml'),
      '--web-runtime',runtime,'--output',output], {cwd:work, env:{...process.env,PATH:''}, encoding:'utf8'});
    await fs.writeFile(path.join(evidence,'export.log'), log);
    const relocated = path.join(await fs.mkdtemp(path.join(os.tmpdir(), 'kiln-course-relocated-')), 'game folder');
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
    async function proof(channel) {
      const png = await page.locator('#game').screenshot();
      return page.evaluate(async ({data,channel}) => {
        const image = new Image();image.src='data:image/png;base64,'+data;await image.decode();
        const canvas=document.createElement('canvas');canvas.width=image.width;canvas.height=image.height;
        const context=canvas.getContext('2d');context.drawImage(image,0,0);
        const p=context.getImageData(Math.floor(image.width/2),Math.floor(image.height/8),1,1).data;
        return p[channel]>220 && p[(channel+1)%3]<30 && p[(channel+2)%3]<30;
      },{data:png.toString('base64'),channel});
    }
    async function waitProof(channel) {
      const until=Date.now()+15000;
      while (Date.now()<until) {if (await proof(channel)) return;await page.waitForTimeout(50);}
      throw new Error('Combined course proof did not reach the requested color');
    }
    async function capture() {
      const old=await page.evaluate(key => localStorage.getItem(key),slotKey);
      await page.keyboard.press('F5');
      await page.waitForFunction(({key,old}) => {const value=localStorage.getItem(key);return value!==null && value!==old;},{key:slotKey,old},{timeout:10000});
      return page.evaluate(key => JSON.parse(localStorage.getItem(key)),slotKey);
    }
    await start();await waitProof(2);
    const first=await capture();counts(first,0);
    assert.ok(first.collision_pairs.some(pair => pair[0]==='checkpoint' && pair[1]==='rider'));
    await fs.writeFile(path.join(evidence,'inside.json'),JSON.stringify(first,null,2));
    await page.locator('#game').screenshot({path:path.join(evidence,'inside.png')});
    await start();await page.keyboard.press('F9');await page.waitForTimeout(350);await waitProof(2);
    const loaded=await capture();counts(loaded,0);assert.ok(loaded.root.frame>first.root.frame);
    await fs.writeFile(path.join(evidence,'loaded-inside.json'),JSON.stringify(loaded,null,2));
    await waitProof(1);
    const complete=await capture();passed(complete);
    await fs.writeFile(path.join(evidence,'complete.json'),JSON.stringify(complete,null,2));
    await page.locator('#game').screenshot({path:path.join(evidence,'complete.png')});
    await start();await page.keyboard.press('F9');await page.waitForTimeout(350);await waitProof(1);
    const resumed=await capture();passed(resumed);assert.ok(resumed.root.frame>complete.root.frame);
    await fs.writeFile(path.join(evidence,'loaded-complete.json'),JSON.stringify(resumed,null,2));
    assert.deepEqual(errors,[]);
    const result={passed:true,relocated_nested_export:true,source_unavailable:true,actual_f5_f9:true,
      active_checkpoint_load:true,removal_exit_once:true,completion_load_no_replay:true,
      stairs_slope_carry_one_way_jump_drop:true,queries_and_listener_counts_exact:true,
      constrained_motorized_joint:true,errors,scope:'Chromium/SwiftShader; bounded combined-course continuation'};
    await fs.writeFile(path.join(evidence,'result.json'),JSON.stringify(result,null,2)+'\n');console.log(JSON.stringify(result));
  } catch (error) {
    await fs.writeFile(path.join(evidence,'failure.json'),JSON.stringify({message:String(error),stack:error.stack},null,2));throw error;
  } finally {
    if (browser) await browser.close();if (server) await new Promise(resolve => server.close(resolve));
  }
})().catch(error => {console.error(error);process.exitCode=1;});
