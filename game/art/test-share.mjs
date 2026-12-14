// Optional end-to-end proof against only the active temporary game hostname.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { checkFavicon } from './check-favicon.mjs';
import { chromium } from 'playwright-core';

const link = (await readFile(process.argv[2], 'utf8')).trim();
assert.match(link, /^https:\/\/[a-z0-9-]+\.trycloudflare\.com$/);
const browser = await chromium.launch({
  ...(process.env.CHROME_BIN ? { executablePath: process.env.CHROME_BIN } : { channel:'chrome' }),
  headless:true,
  args:['--enable-webgl', '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader',
    '--disable-background-networking', '--no-proxy-server'],
});
try {
  const page = await browser.newPage({ viewport:{width:1200,height:675}, serviceWorkers:'block' });
  const failures = [];
  const paths = new Set(['/', '/flatspell.js', '/flatspell_bg.wasm', '/OFL.txt']);
  await page.route('**/*', route => {
    const url = new URL(route.request().url());
    if (url.origin === link && paths.has(url.pathname)) return route.continue();
    failures.push('unexpected request');
    return route.abort('blockedbyclient');
  });
  await page.routeWebSocket('**/*', socket => socket.close());
  page.on('pageerror', error => failures.push(error.name));
  const ready = page.waitForEvent('console', {predicate:msg=>msg.text().includes('FLATSPELL ready'),timeout:150_000});
  const start = performance.now();
  const response = await page.goto(link, { timeout:120_000, waitUntil:'domcontentloaded' });
  assert.equal(response.status(),200);
  const current = JSON.parse(await readFile(process.argv[3], 'utf8'));
  assert.equal(response.headers()['x-flatspell-commit'], current.commit);
  await ready;
  await checkFavicon(page);
  const canvas = page.locator('canvas#game');
  await canvas.focus();
  assert(await canvas.evaluate(c=>{const gl=c.getContext('webgl2'); return !!gl && !gl.isContextLost();}));
  console.log('WebGL 2 ready from public HTTPS in', Math.round(performance.now() - start), 'ms.');
  await page.waitForFunction(() => !document.querySelector('#notice'), null, {timeout:30000});
  async function press(key, marker) {
    const event = page.waitForEvent('console', {predicate:msg=>msg.text().includes('FLATSPELL '+marker), timeout:20_000});
    await page.keyboard.down(key);
    try { await event; } finally { await page.keyboard.up(key); }
  }
  await canvas.screenshot({path:resolve('logs/public-title.png')});
  // The installed catalogue must match the version reached through the same URL.
  const history = JSON.parse(await readFile(new URL('../releases.json',import.meta.url),'utf8'));
  async function click(x,y,marker) {
    const rect = await canvas.boundingBox();
    const event = page.waitForEvent('console', {predicate:msg=>msg.text().includes('FLATSPELL '+marker), timeout:20_000});
    await page.mouse.move(rect.x + x * rect.width/480, rect.y + (270-y) * rect.height/270);
    await page.mouse.down();
    try { await event; } finally { await page.mouse.up(); }
  }
  const latest = `release=${history.length} version=${history.at(-1).version}`;
  await click(397,13,latest);
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await canvas.screenshot({path:resolve('logs/public-notes.png')});
  await press('Escape','menu=Title');
  console.log('Shared game matched',latest);
  await click(365,201,'intro=1/');
  await press('Escape','playing=Bedroom practice=false');
  await press('KeyD','move');
  await press('KeyQ','active=Iulia');
  await press('KeyP','paused=true');
  assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('flatspell.save')).state.active),1);
  await canvas.screenshot({path:resolve('logs/public-paused.png')});
  assert.deepEqual(failures, []);
  console.log('Fresh session, start, movement, character swap, pause and browser save passed for',current.commit);
} finally {
  await browser.close();
}
