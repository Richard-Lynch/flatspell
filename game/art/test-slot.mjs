// This test only runs on an ephemeral copy of the SQLite database.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { chromium } from 'playwright-core';

const url = process.env.FLATSPELL_TEST_ORIGIN;
assert.match(url, /^http:\/\/127\.0\.0\.1:\d+$/);
assert.notEqual(url, 'http://127.0.0.1:8040');
const native = await readFile('logs/from-native.json','utf8');
const fresh = await readFile('logs/from-browser.json','utf8');
const browser = await chromium.launch({
  ...(process.env.CHROME_BIN ? { executablePath:process.env.CHROME_BIN } : { channel:'chrome' }),
  headless:true,
  args:['--enable-webgl','--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader',
    '--disable-background-networking','--no-proxy-server','--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1'],
});

async function exercise(first) {
  const page = await browser.newPage({viewport:{width:960,height:540}, serviceWorkers:'block'});
  await page.route('**/*', route => new URL(route.request().url()).origin === url
    ? route.continue() : route.abort('blockedbyclient'));
  await page.routeWebSocket('**/*', socket => socket.close());
  const errors = [];
  page.on('pageerror', e=>{errors.push(e.message); console.error(e.message);});
  const events = [];
  page.on('console', e=>{ if (e.text().includes('FLATSPELL')) events.push(e.text()); });
  async function perform(action, text) {
    const result = page.waitForEvent('console',{predicate:e=>e.text().includes('FLATSPELL '+text),timeout:30000});
    await action();
    await result.catch(e => {console.error('Waiting for', text, events.slice(-3)); throw e;});
  }
  const canvas = page.locator('canvas#game');
  async function click(x,y,text) {
    const box = await canvas.boundingBox();
    await page.mouse.move(box.x+x*box.width/480, box.y+(270-y)*box.height/270);
    await perform(()=>page.mouse.down(), text).finally(()=>page.mouse.up());
  }
  async function press(key,text) {
    await perform(()=>page.keyboard.down(key), text).finally(()=>page.keyboard.up(key));
  }
  const readBrowser = () => page.evaluate(()=>[
    localStorage.getItem('flatspell.save'),localStorage.getItem('flatspell.save.backup'),
  ]);
  const readServer = () => page.evaluate(async () => {
    const response = await fetch('/api/save',{headers:{'X-Flatspell-Request':'local'}});
    if (!response.ok) throw new Error('Local server unavailable');
    return response.text();
  });
  const idle = () => page.waitForFunction(()=>!flatspellSave.serverOpen());
  async function open(y) {
    await idle();
    await click(178,y,'choose=Server');
    await page.locator('#local-save').waitFor({state:'visible'});
    await page.waitForFunction(()=>!document.querySelector('#server-load').disabled);
  }
  if (first) await page.addInitScript(data=>localStorage.setItem('flatspell.save', data), native);
  const ready = page.waitForEvent('console', {predicate: e => e.text().includes('FLATSPELL ready'), timeout:120000});
  await page.goto(url, {waitUntil:'domcontentloaded'});
  await ready;
  await page.waitForFunction(()=>!document.querySelector('#notice') && flatspellSave.hasServer(), null, {timeout:120000});
  if (first) {
    await click(365,96,'menu=Files');
    await click(178,94,'choose=Server');
    await page.waitForFunction(()=>!document.querySelector('#server-store').disabled);
    assert.match(await page.locator('#server-mine').textContent(), /^Stage 1 · Room 2\s+·/);
    assert(await page.locator('#server-load').isDisabled());
    assert(await page.locator('#server-restore').isDisabled());
    assert.equal(await readServer(),'');
    await page.locator('#server-store').click();
    await page.getByText('Saved to the local server.',{exact:true}).waitFor();
    assert.equal(await readServer(),native);
    assert.deepEqual(await readBrowser(),[native,null]);
    assert(await page.locator('#server-store').isDisabled());
    assert(await page.locator('#server-restore').isDisabled());
    await page.setViewportSize({width:375,height:667});
    const overflow = await page.locator('#local-save').evaluate(el => el.scrollWidth > el.clientWidth);
    assert.equal(overflow, false);
    await page.screenshot({path:'logs/web-slot-small.png'});
    assert.deepEqual(errors, []);
    console.log('First upload passed with both client and server copies intact.');
    return;
  }
  await click(365,111,'menu=Files');
  await open(142);
  assert.deepEqual(await readBrowser(),[null,null]);
  assert(await page.locator('#server-store').isDisabled());
  await page.screenshot({path:'logs/web-local-slot.png'});
  // While a native modal owns input, the underlying game must stay in Files.
  await page.keyboard.down('F8');
  await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
  await page.keyboard.up('F8');
  assert(!events.some(e=>e.includes('FLATSPELL replay')));
  // Recover either row even when the other cannot be decoded.
  await page.locator('#server-close').click();
  await idle();
  await page.route('**/api/save', route=>route.fulfill({status:422,body:'{}'}));
  await click(178,142,'choose=Server');
  await page.getByText(/can still load its backup/).waitFor();
  assert(await page.locator('#server-load').isDisabled());
  assert(await page.locator('#server-restore').isEnabled());
  assert(await page.locator('#server-store').isDisabled());
  // Drive the dialog from a standard simulated gamepad after neutral.
  await page.evaluate(async ()=>{
    const buttons=Array.from({length:17},()=>({pressed:false,touched:false,value:0}));
    Object.defineProperty(navigator,'getGamepads',{configurable:true,
      value:()=>[{mapping:'standard',id:'Test pad',connected:true,index:0,buttons,axes:[0,0,0,0],timestamp:performance.now()}]});
    const step=()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
    await step();
    buttons[1].pressed=true;
    buttons[1].value=1;
    await step();
    delete navigator.getGamepads;
  });
  await idle();
  assert(await page.locator('#local-save').isHidden());
  await page.unroute('**/api/save');
  await page.route('**/api/save/backup', route=>route.fulfill({status:422,body:'{}'}));
  await open(142);
  assert(await page.locator('#server-restore').isDisabled());
  await page.locator('#server-close').click();
  await idle();
  await page.unroute('**/api/save/backup');
  await open(142);
  await perform(()=>page.locator('#server-load').click(),'menu=Confirm(Import)');
  assert.deepEqual(await readBrowser(),[null,null]);
  await press('Escape','menu=Files');
  assert.deepEqual(await readBrowser(),[null,null]);
  await open(142);
  await perform(()=>page.locator('#server-restore').click(),'menu=Confirm(Import)');
  await click(302,98,'playing=Lounge');
  await press('KeyP','paused=true');
  await click(240,65,'menu=Title');
  const [local, backup] = await readBrowser();
  assert.equal(JSON.parse(local).state.room,JSON.parse(native).state.room);
  assert.equal(backup,null);
  assert.equal(await readServer(),fresh);
  await click(365,96,'menu=Files');
  await open(94);
  // Two keydowns from a held Enter must not silently confirm replacement.
  await page.locator('#server-store').focus();
  await page.keyboard.down('Enter');
  await page.keyboard.down('Enter');
  await page.keyboard.up('Enter');
  assert(await page.locator('#server-confirm').isVisible());
  assert.equal(await readServer(),fresh);
  await page.locator('#server-close').click();
  await open(94);
  await page.locator('#server-store').dblclick();
  assert.equal(await readServer(),fresh);
  await page.route('**/api/save', route=>route.request().method()==='PUT'
    ? route.fulfill({status:412,body:'{}'}) : route.continue());
  await page.locator('#server-confirm').click();
  await page.getByText(/Another browser saved first/).waitFor();
  assert.deepEqual(await readBrowser(),[local,null]);
  assert.equal(await readServer(),fresh);
  await page.locator('#server-close').click();
  await page.unroute('**/api/save');
  await open(94);
  await page.locator('#server-store').click();
  await page.locator('#server-confirm').click();
  await page.getByText('Saved to the local server.',{exact:true}).waitFor();
  assert.equal(await readServer(),local);
  await page.locator('#server-close').click();
  await open(94);
  await perform(()=>page.locator('#server-restore').click(),'menu=Confirm(Import)');
  assert.deepEqual(await readBrowser(),[local,null]);
  await click(302,98,'playing=Bedroom');
  await press('KeyP','paused=true');
  const [switched,previous]=await readBrowser();
  assert.equal(JSON.parse(switched).state.room,0);
  assert.equal(previous,local);
  await click(240,65,'menu=Title');
  await click(365,96,'menu=Files');
  await page.route('**/api/save**', route=>route.abort('failed'));
  await click(178,70,'choose=Server');
  await page.getByText(/Could not check/).waitFor();
  await page.locator('#server-close').click();
  await idle();
  assert.deepEqual(await readBrowser(),[switched,previous]);
  assert.deepEqual(errors, []);
  console.log('Local slot passed in a fresh browser, including cancel, save, backup, restore and failed requests.');
}

try {
  await exercise(process.argv[2] === 'first');
} catch (error) {
  const [context] = browser.contexts();
  await context?.pages()[0]?.screenshot({path:'logs/web-slot-failure.png'}).catch(()=>{});
  throw error;
} finally {
  await browser.close();
}
