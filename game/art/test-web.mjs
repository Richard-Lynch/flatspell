// Exercise the shipped WebGL build with real keyboard events and rendered frames.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { readFile, realpath, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { extname, join, sep } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { checkFavicon } from './check-favicon.mjs';
import { chromium } from 'playwright-core';
import { PNG } from 'pngjs';

const logs = fileURLToPath(new URL('../../logs/', import.meta.url));
const site = await realpath(new URL('../../data/site/', import.meta.url));
const mime = {
  '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript',
  '.wasm': 'application/wasm', '.json': 'application/json', '.png': 'image/png',
  '.ttf': 'font/ttf', '.svg': 'image/svg+xml',
};
const server = createServer(async (req, res) => {
  try {
    const path = decodeURIComponent(new URL(req.url, 'http://127.0.0.1').pathname);
    if (path === '/favicon.ico') return res.writeHead(204).end();
    const file = await realpath(join(site, path === '/' ? 'index.html' : path));
    if (!file.startsWith(site + sep)) return res.writeHead(403).end();
    const body = await readFile(file);
    res.writeHead(200, { 'Content-Type': mime[extname(file)] ?? 'application/octet-stream' });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
});

// Sample the composited canvas. Reading WebGL's back buffer after presentation
// can return zeroes even when the player sees a fully rendered scene.
function measure(png, previous) {
  const { width, height, data } = PNG.sync.read(png);
  const colours = new Set();
  let changed = 0;
  let sampled = 0;
  for (let y = 0; y < height; y += 8) {
    for (let x = 0; x < width; x += 8) {
      const i = 4 * (x + y * width);
      const [r, g, b] = [data[i], data[i + 1], data[i + 2]];
      colours.add((r >> 4) * 256 + (g >> 4) * 16 + (b >> 4));
      if (previous && Math.abs(r - previous[i]) + Math.abs(g - previous[i + 1])
          + Math.abs(b - previous[i + 2]) > 45) changed++;
      sampled++;
    }
  }
  return { width, height, data, colours: colours.size, changed: changed / sampled };
}

async function exercise(page, log) {
  const deadline = Date.now() + 360_000;
  const markers = [];
  let error;
  function fail(reason) {
    log(reason);
    error ??= new Error(reason);
  }
  page.on('crash', () => fail('Chrome renderer crashed'));
  page.on('pageerror', reason => fail(reason.stack || reason.message));
  page.on('requestfailed', req => fail(`${req.url()} ${req.failure()?.errorText}`));
  page.on('response', res => {
    if (res.status() >= 400) fail(`HTTP ${res.status()} ${res.url()}`);
  });
  page.on('console', msg => {
    log(`[${msg.type()}] ${msg.text()}`);
    if (msg.text().includes('FLATSPELL ')) markers.push(msg.text());
  });

  // Keep markers emitted during screenshots. A key must produce a new marker
  // after keydown, even when the same action has already occurred.
  async function expect(marker, since = 0, limit = deadline) {
    log(`Waiting for ${marker}`);
    while (Date.now() < limit) {
      if (error) throw error;
      const i = markers.findIndex((line, index) =>
        index >= since && line.includes(`FLATSPELL ${marker}`));
      if (i >= 0) return i + 1;
      await delay(25);
    }
    throw new Error(`Timed out waiting for FLATSPELL ${marker}`);
  }
  async function press(key, marker) {
    const start = markers.length;
    await page.keyboard.down(key);
    try {
      return await expect(marker, start, Date.now() + 20_000);
    } finally {
      await page.keyboard.up(key);
    }
  }

  const canvas = page.locator('canvas#game');
  async function capture(name, previous) {
    const end = Math.min(deadline, Date.now() + 20_000);
    let details;
    do {
      if (error) throw error;
      const png = await canvas.screenshot({ timeout: 10_000 });
      const frame = measure(png, previous);
      details = `${frame.width}×${frame.height}, ${frame.colours} colours`;
      if (previous) details += `, ${(frame.changed * 100).toFixed(1)}% changed`;
      if (frame.colours >= 100 && (!previous || frame.changed > .1)) {
        log(`${name} rendered (${details})`);
        await writeFile(join(logs, `web-${name}.png`), png);
        return frame.data;
      }
      await delay(100);
    } while (Date.now() < end);
    throw new Error(`Missing or stale ${name} frame (${details})`);
  }

  async function click(x, y, marker) {
    const box = await canvas.boundingBox();
    const start = markers.length;
    await page.mouse.move(box.x + box.width * x / 480, box.y + box.height * (1-y/270));
    await page.mouse.down();
    try {
      await expect(marker, start, Date.now() + 20_000);
    } finally {
      await page.mouse.up();
    }
  }
  const current = () => page.evaluate(() => localStorage.getItem('flatspell.save'));
  const backup = () => page.evaluate(() => localStorage.getItem('flatspell.save.backup'));
  async function offer(buffer, expected) {
    const [chooser] = await Promise.all([
      page.waitForEvent('filechooser', {timeout: 15_000}),
      click(240, 94, 'choose=Import'),
    ]);
    const start = markers.length;
    await chooser.setFiles({name:'copy.json', mimeType:'application/json', buffer});
    await expect(`import_valid=${expected}`, start, Date.now() + 15_000);
  }
  const origin = `http://127.0.0.1:${server.address().port}`;
  await page.route('**/*', route => {
    if (new URL(route.request().url()).origin === origin) return route.continue();
    return route.abort('blockedbyclient');
  });
  await page.routeWebSocket('**/*', socket => socket.close());
  await page.goto(origin, { waitUntil: 'domcontentloaded', timeout: 60_000 });
  await expect('ready');
  await checkFavicon(page);
  await expect('room=Bedroom');
  await canvas.focus();
  const title = await capture('title');
  assert.equal(await current(), null, 'Empty title must not write to storage');
  await click(365, 141, 'menu=Controls');
  await capture('controls', title);
  await press('Escape', 'menu=Title');
  await click(365, 171, 'menu=Rooms');
  await capture('rooms', title);
  await click(383, 134, 'playing=Kitchen practice=true');
  await press('KeyP', 'paused=true');
  await click(240, 117, 'menu=Rooms');
  await click(240, 134, 'playing=Lounge practice=true');
  await press('KeyP', 'paused=true');
  await click(240, 65, 'menu=Title');
  assert.equal(await current(), null, 'Practice must not create a campaign');
  await press('Space', 'playing=Bedroom practice=false');
  const bedroom = await capture('bedroom', title);
  assert(!markers.some(m => m.includes('FLATSPELL attack')), 'Selecting Play cast a spell');
  const version = await canvas.evaluate(element => {
    const gl = element.getContext('webgl2');
    return gl && !gl.isContextLost() && gl.getParameter(gl.VERSION);
  });
  assert.match(version || '', /^WebGL 2/, 'Expected a live WebGL 2 context on #game');
  log(version);
  await press('KeyD', 'move');
  await press('KeyW', 'jump');
  await press('KeyS', 'crouch');
  await press('Space', 'attack');
  const swap = markers.length;
  await page.keyboard.down('KeyQ');
  try {
    await expect('active=Iulia', swap, Date.now() + 20_000);
    await capture('swap');
    const changes = markers.slice(swap).filter(m => m.includes('FLATSPELL active='));
    assert.equal(changes.length, 1, 'A held Q should only switch once');
  } finally {
    await page.keyboard.up('KeyQ');
  }
  await press('KeyE', 'upcast');
  await press('KeyP', 'paused=true');
  await capture('paused');
  const saved = await current();
  assert.equal(JSON.parse(saved).state.active, 1);
  await click(240, 65, 'menu=Title');
  const previous = markers.length;
  await page.reload({waitUntil:'domcontentloaded'});
  await expect('ready', previous, Date.now() + 30_000);
  await canvas.focus();
  await press('Enter', 'playing=Bedroom practice=false active=Iulia');
  await press('KeyP', 'paused=true');
  await click(240, 65, 'menu=Title');
  const before = await current();
  assert(JSON.parse(before).state.tick >= JSON.parse(saved).state.tick);
  await click(365, 186, 'menu=Confirm(Start)');
  await capture('confirm', title);
  await press('Escape', 'menu=Title');
  assert.equal(await current(), before);
  await click(365, 96, 'menu=Files');
  const [download] = await Promise.all([
    page.waitForEvent('download', {timeout: 15_000}),
    click(240, 166, 'choose=Export'),
  ]);
  assert.equal(download.suggestedFilename(), 'flatspell-save.json');
  const bytes = await readFile(await download.path());
  assert.equal(bytes.toString(), before);
  await writeFile(join(logs, 'from-browser.json'), bytes);
  await click(240, 142, 'choose=BackUp');
  assert.equal(await backup(), before);
  await capture('files', title);
  for (const bad of [Buffer.from('{}'), Buffer.alloc(65537), Buffer.from([0xff])]) {
    await offer(bad, false);
    assert.equal(await current(), before);
  }
  await offer(bytes, true);
  await press('Escape', 'menu=Files');
  assert.equal(await current(), before, 'Import must wait for confirmation');
  const native = await readFile(join(logs, 'from-native.json'));
  await offer(native, true);
  await click(302, 98, 'playing=Lounge practice=false active=Iulia');
  assert.equal(await current(), native.toString(), 'Native to browser transfer changed the saved tick');
  assert.equal(await backup(), before);
  await press('KeyP', 'paused=true');
  await click(240, 65, 'menu=Title');
  await click(365, 96, 'menu=Files');
  const restored = await current();
  assert.notEqual(restored, before);
  for (const key of ['flatspell.save', 'flatspell.save.backup']) {
    await page.evaluate(blocked => {
      const original = Storage.prototype.setItem;
      Storage.prototype.setItem = function (name, value) {
        if (name === blocked) throw new DOMException('Blocked test write', 'QuotaExceededError');
        return original.call(this, name, value);
      };
      window.restoreWrites = () => { Storage.prototype.setItem = original; };
    }, key);
    await click(240, 118, 'menu=Confirm(Restore)');
    await click(302, 98, 'menu=Files');
    await page.evaluate(() => window.restoreWrites());
    assert.equal(await current(), restored, 'Restore lost the active run');
    assert.equal(await backup(), before, 'Restore lost the recovery slot');
  }
  await click(240, 118, 'menu=Confirm(Restore)');
  await click(302, 98, 'playing=Bedroom practice=false active=Iulia');
  assert.equal(await backup(), restored);
  await press('KeyP', 'paused=true');
  await press('KeyP', 'paused=false');
  const replay = await press('F8', 'replay');
  const checkpoint = await current();
  const loungeStart = await expect('room=Lounge', replay);
  const lounge = await capture('lounge', bedroom);
  const joined = await expect('buddy=joined', loungeStart);
  const kitchenStart = await expect('room=Kitchen', joined);
  await capture('kitchen', lounge);
  await expect('won', kitchenStart);
  await capture('won');
  assert.equal(await current(), checkpoint, 'Replay overwrote the campaign');
  if (error) throw error;
}

let browser;
let page;
const transcript = [];
const log = line => transcript.push(`${new Date().toISOString()} ${line}`);
try {
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  browser = await chromium.launch({
    ...(process.env.CHROME_BIN ? { executablePath: process.env.CHROME_BIN } : { channel: 'chrome' }),
    headless: true,
    args: [
      '--enable-webgl', '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader',
      '--disable-background-networking', '--no-proxy-server', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1',
    ],
  });
  page = await browser.newPage({ viewport: { width: 1200, height: 675 }, serviceWorkers: 'block' });
  await exercise(page, log);
  console.log('Chrome passed WebGL 2, menus, room switching, reload, backup, transfers, controls and three-room replay. See logs/web-*.png');
} catch (reason) {
  log(reason.stack || String(reason));
  console.error(transcript.slice(-30).join('\n'));
  if (page) {
    await page.screenshot({ path: join(logs, 'web-failure.png'), timeout: 5_000 })
      .catch(e => log(e.message));
  }
  process.exitCode = 1;
} finally {
  await browser?.close();
  server.close();
  await writeFile(join(logs, 'web-test.log'), transcript.join('\n') + '\n');
}
