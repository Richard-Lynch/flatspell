// Exercise the shipped WebGL build with real keyboard events and rendered frames.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { readFile, realpath, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { extname, join, sep } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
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
  async function expect(marker, since = 0) {
    log(`Waiting for ${marker}`);
    while (Date.now() < deadline) {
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
      return await expect(marker, start);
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

  const origin = `http://127.0.0.1:${server.address().port}`;
  await page.route('**/*', route => {
    if (new URL(route.request().url()).origin === origin) return route.continue();
    return route.abort('blockedbyclient');
  });
  await page.routeWebSocket('**/*', socket => socket.close());
  await page.goto(origin, { waitUntil: 'domcontentloaded', timeout: 60_000 });
  await expect('ready');
  await expect('room=Bedroom');
  await canvas.focus();
  const bedroom = await capture('bedroom');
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
  await press('KeyJ', 'active=Iulia');
  await press('KeyE', 'upcast');
  await press('KeyP', 'paused=true');
  await capture('paused');
  await press('KeyP', 'paused=false');
  const replay = await press('F8', 'replay');
  const loungeStart = await expect('room=Lounge', replay);
  const lounge = await capture('lounge', bedroom);
  const joined = await expect('buddy=joined', loungeStart);
  const kitchenStart = await expect('room=Kitchen', joined);
  await capture('kitchen', lounge);
  await expect('won', kitchenStart);
  await capture('won');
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
  console.log('Chrome passed WebGL 2, controls and three-room replay. See logs/web-*.png');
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
