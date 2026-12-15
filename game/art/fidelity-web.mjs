// Run from game/art via Make. Both builds use the same browser and input path.
// Only fulfil known files from the specified static build. No server is started.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import { chromium } from 'playwright-core';
import { PNG } from 'pngjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const site = process.env.FIDELITY_SITE || join(root, 'data/site');
const label = process.env.FIDELITY_LABEL || 'after';
assert.match(label, /^[a-zA-Z0-9][a-zA-Z0-9_-]*$/);
const out = join(root, 'logs/fidelity', label, 'web');
await mkdir(out, { recursive: true });
const origin = 'http://127.0.0.1:8040';
const files = new Map();
const quality = label === 'lite' ? 'lite' : 'auto';
const report = {
  label, quality, files: {}, runs: [], issues: [],
  scope: 'Headless Chrome with SwiftShader. Local uncompressed Playwright fulfilment. Gzip is an estimate.',
  timing: 'Milliseconds from navigation to first default framebuffer submission and first verified colourful screenshot (including readback). Gameplay intervals are animation frames with WebGL draws, excluding screenshots.',
  memory: 'Estimated live WebGL allocation bytes, including mip levels and multisampling. Excludes default framebuffer, buffers, browser and driver overhead.',
};
for (const [name, contentType] of Object.entries({
  'index.html': 'text/html', 'flatspell.js': 'text/javascript',
  'flatspell_bg.wasm': 'application/wasm', 'OFL.txt': 'text/plain',
})) {
  const body = await readFile(join(site, name));
  files.set('/' + (name === 'index.html' ? '' : name), { name, body, contentType });
  report.files[name] = { bytes: body.length, gzipBytes: gzipSync(body).length,
    sha256: createHash('sha256').update(body).digest('hex') };
}

// Installed before Wasm. Count storage at allocation and release, not each upload.
// Track texture units through WebGL's actual binding at the time of allocation.
function observeGL() {
  const gl = WebGL2RenderingContext;
  const stats = { draws: 0, textures: 0, renderbuffers: 0, peakTextureBytes: 0,
    peakCombinedBytes: 0, largestSide: 0, storageCalls: 0, unknownFormats: [] };
  const sizes = new Map();
  function group(bytes, names) {
    for (const name of names.split(' ')) sizes.set(gl[name], bytes);
  }
  group(1, 'R8 R8UI R8I R8_SNORM STENCIL_INDEX8 RED ALPHA LUMINANCE');
  group(2, 'RG8 RG8I RG8UI RG8_SNORM R16F R16UI R16I RGB565 RGBA4 RGB5_A1 DEPTH_COMPONENT16');
  group(3, 'RGB8 SRGB8 RGB8I RGB8UI RGB8_SNORM RGB');
  group(4, 'RGBA RGBA8 SRGB8_ALPHA8 RGBA8UI RGBA8I RGBA8_SNORM RGB10_A2 RGB10_A2UI R32F R32UI R32I RG16F RG16UI RG16I R11F_G11F_B10F RGB9_E5 DEPTH_COMPONENT24 DEPTH_COMPONENT32F DEPTH24_STENCIL8');
  group(6, 'RGB16F RGB16I RGB16UI');
  group(8, 'RGBA16F RGBA16UI RGBA16I RG32F RG32UI RG32I DEPTH32F_STENCIL8');
  group(12, 'RGB32F RGB32I RGB32UI');
  group(16, 'RGBA32F RGBA32UI RGBA32I');
  const live = new WeakMap();
  function release(object) {
    const entry = live.get(object);
    if (!entry) return;
    stats[entry.type] -= entry.bytes;
    live.delete(object);
  }
  function allocate(ctx, target, format, width, height, depth = 1, levels = 1, samples = 1) {
    const render = target === gl.RENDERBUFFER;
    const cube = target === gl.TEXTURE_CUBE_MAP;
    const binding = render ? gl.RENDERBUFFER_BINDING : cube ? gl.TEXTURE_BINDING_CUBE_MAP :
      target === gl.TEXTURE_3D ? gl.TEXTURE_BINDING_3D :
      target === gl.TEXTURE_2D_ARRAY ? gl.TEXTURE_BINDING_2D_ARRAY : gl.TEXTURE_BINDING_2D;
    const object = ctx.getParameter(binding);
    if (!object) return;
    release(object);
    stats.storageCalls++;
    stats.largestSide = Math.max(stats.largestSide, width, height);
    if (!sizes.has(format) && !stats.unknownFormats.includes(format)) stats.unknownFormats.push(format);
    let bytes = 0;
    for (let i = 0; i < levels; i++) {
      bytes += width * height * depth * (cube ? 6 : 1) * Math.max(samples, 1) * (sizes.get(format) ?? 4);
      width = Math.max(1, width >> 1);
      height = Math.max(1, height >> 1);
      if (target === gl.TEXTURE_3D) depth = Math.max(1, depth >> 1);
    }
    const type = render ? 'renderbuffers' : 'textures';
    live.set(object, { type, bytes });
    stats[type] += bytes;
    stats.peakTextureBytes = Math.max(stats.peakTextureBytes, stats.textures);
    stats.peakCombinedBytes = Math.max(stats.peakCombinedBytes, stats.textures + stats.renderbuffers);
  }
  function watch(name, after) {
    const original = gl.prototype[name];
    gl.prototype[name] = function (...args) {
      const result = original.apply(this, args);
      if (this.canvas.id === 'game') after(this, ...args);
      return result;
    };
  }
  for (const suffix of ['2D', '3D']) {
    watch('texStorage' + suffix, (ctx, t, levels, f, w, h, d) => allocate(ctx, t, f, w, h, d, levels));
    watch('texImage' + suffix, (ctx, t, level, f, w, h, d) => {
      if (level !== 0) return;
      if (suffix === '2D' && typeof d === 'object') allocate(ctx, t, f, d.width, d.height);
      else allocate(ctx, t, f, w, h, suffix === '3D' ? d : 1);
    });
  }
  watch('renderbufferStorage', (ctx, ...args) => allocate(ctx, ...args));
  watch('renderbufferStorageMultisample', (ctx, t, n, f, w, h) => allocate(ctx, t, f, w, h, 1, 1, n));
  for (const name of ['deleteTexture', 'deleteRenderbuffer']) watch(name, (_, object) => release(object));
  function draw(ctx) {
    stats.draws++;
    if (!stats.firstSubmitMs && !ctx.getParameter(gl.DRAW_FRAMEBUFFER_BINDING)) {
      stats.firstSubmitMs = performance.now();
    }
  }
  for (const name of ['drawArrays', 'drawElements', 'drawArraysInstanced', 'drawElementsInstanced',
    'drawRangeElements', 'blitFramebuffer']) watch(name, draw);
  window.fidelity = stats;
}

async function frameTimes(page) {
  const samples = await page.evaluate(async () => {
    const times = [];
    let previous = window.fidelity.draws;
    const start = performance.now();
    while (times.length < 41 && performance.now() - start < 8000) {
      const time = await new Promise(resolve => requestAnimationFrame(resolve));
      if (window.fidelity.draws !== previous) times.push(time);
      previous = window.fidelity.draws;
    }
    return times.slice(1).map((t, i) => t - times[i]);
  });
  return intervals(samples);
}

function intervals(samples) {
  assert(samples.length >= 5, 'No sustained WebGL rendering');
  const sorted = [...samples].sort((a, b) => a - b);
  const at = q => sorted[Math.ceil(q * sorted.length) - 1];
  return { count: samples.length, medianMs: at(.5), p95Ms: at(.95), maxMs: at(1),
    meanMs: samples.reduce((a, b) => a + b) / samples.length, samples };
}

function colours(image) {
  const values = new Set();
  for (let y = 0; y < image.height; y += 13) {
    for (let x = 0; x < image.width; x += 13) {
      const p = (y * image.width + x) * 4;
      values.add(image.data.readUInt32BE(p) & 0xf0f0f000);
    }
  }
  return values.size;
}

async function inspect(browser, width, dpr) {
  const height = width * 9 / 16;
  const id = width + 'x' + height + (dpr === 2 ? '-2x' : '');
  const run = { id, requests: [], shots: [], views: [], pointer: [] };
  report.runs.push(run);
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: dpr,
    reducedMotion: 'reduce', serviceWorkers: 'block' });
  const markers = [];
  let failure;
  const problem = message => report.issues.push(id + ' ' + message);
  const check = () => { if (failure) throw failure; };
  page.on('pageerror', error => { failure ??= error; });
  page.on('crash', () => { failure = Error('Renderer crashed'); });
  page.on('console', msg => {
    if (msg.text().includes('FLATSPELL ')) markers.push(msg.text());
    if (msg.type() === 'error') console.warn(msg.text().slice(0, 300));
  });
  await page.route('**/*', route => {
    const url = new URL(route.request().url());
    if (url.origin === origin && url.pathname === '/favicon.ico') return route.fulfill({ status: 204 });
    const file = files.get(url.pathname);
    if (url.origin !== origin || !file) {
      failure = Error('Unexpected browser request: ' + url.pathname);
      return route.abort('blockedbyclient');
    }
    run.requests.push(file.name);
    return route.fulfill({ body: file.body, contentType: file.contentType });
  });
  await page.routeWebSocket('**/*', socket => socket.close());
  await page.addInitScript(observeGL);
  const canvas = page.locator('canvas#game');
  const settle = () => page.evaluate(() => new Promise(resolve =>
    requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(resolve)))));
  async function expect(marker, start, timeout = 12_000) {
    const end = Date.now() + timeout;
    while (Date.now() < end) {
      check();
      const found = markers.findIndex((line, i) => i >= start && line.includes('FLATSPELL ' + marker));
      if (found >= 0) return found + 1;
      await delay(15);
    }
    throw Error('Expected ' + marker + ' after: ' + markers.slice(-4).join(' | '));
  }
  async function key(code, marker, during) {
    const start = markers.length;
    await page.keyboard.down(code);
    try {
      await expect(marker, start);
      if (during) await during();
    } finally {
      await page.keyboard.up(code);
    }
  }
  async function click(x, y, marker) {
    const start = markers.length;
    const box = await canvas.boundingBox();
    await page.mouse.move(box.x + x * box.width / 480, box.y + (1 - y / 270) * box.height);
    await page.mouse.down();
    try {
      await expect(marker, start, 5000);
      run.pointer.push({ x, y, marker });
    } finally {
      await page.mouse.up();
    }
  }
  async function view() {
    await settle();
    const geometry = await canvas.evaluate(async c => {
      // Winit derives its physical window size from this observer. Check the
      // actual content box independently of both DPR and the drawing buffer.
      const physical = await new Promise(resolve => {
        const observer = new ResizeObserver(([entry]) => {
          observer.disconnect();
          const box = entry.devicePixelContentBoxSize?.[0];
          resolve(box && [box.inlineSize, box.blockSize]);
        });
        observer.observe(c, { box: 'device-pixel-content-box' });
      });
      const gl = c.getContext('webgl2');
      const { x, y, width, height } = c.getBoundingClientRect();
      return { viewport: [innerWidth, innerHeight], css: [x, y, width, height], physical,
        buffer: [gl.drawingBufferWidth, gl.drawingBufferHeight], dpr: devicePixelRatio };
    });
    run.views.push(geometry);
    const [w, h] = geometry.viewport;
    const scale = Math.min(w / 480, h / 270);
    const expected = [(w - 480 * scale) / 2, (h - 270 * scale) / 2, 480 * scale, 270 * scale];
    if (!geometry.physical || geometry.physical.some((v, i) => Math.abs(v - geometry.css[i+2] * dpr) > 1)) {
      problem('Inconsistent Chrome display emulation: ' + JSON.stringify(geometry));
    }
    if (geometry.css.some((v, i) => Math.abs(v - expected[i]) > 1) ||
        geometry.buffer.some((v, i) => Math.abs(v - expected[i+2] * dpr) > 1) || geometry.dpr !== dpr) {
      problem('Unexpected sizing: ' + JSON.stringify(geometry));
    }
  }
  async function shot(name, wait = true) {
    if (wait) await settle();
    const path = id + '-' + name + '.png';
    const end = Date.now() + 20_000;
    do {
      check();
      const png = await page.screenshot({ timeout: 15_000 });
      const image = PNG.sync.read(png);
      const size = page.viewportSize();
      assert.equal(image.width, size.width * dpr);
      assert.equal(image.height, size.height * dpr);
      if (colours(image) > 60) {
        if (name === 'title') run.firstColourMs = await page.evaluate(() => performance.now());
        await writeFile(join(out, path), png);
        run.shots.push(path);
        return;
      }
      await delay(80);
    } while (Date.now() < end);
    throw Error('Empty screenshot: ' + path);
  }
  const time = () => page.evaluate(() => performance.now());
  try {
    console.log('Capturing', id);
    const url = quality === 'lite' ? origin + '/?quality=lite' : origin;
    await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 120_000 });
    await expect('ready', 0, 120_000);
    await page.locator('#notice').waitFor({ state: 'detached', timeout: 30_000 });
    run.readyMs = await time();
    await shot('title', false);
    assert.equal(await page.evaluate(() => globalThis.flatspellQuality?.() ?? 'auto'), quality);
    run.profile = markers.join('\n').match(/FLATSPELL quality=\w+ max_dimension=\d+ atlas_max=\d+/)?.[0];
    if (quality === 'lite') assert.match(run.profile ?? '', /FLATSPELL quality=Lite max_dimension=\d+/);
    run.downloadBytes = run.requests.reduce((n, name) => n + report.files[name].bytes, 0);
    run.gzipBytes = run.requests.reduce((n, name) => n + report.files[name].gzipBytes, 0);
    run.gpu = await canvas.evaluate(c => {
      const gl = c.getContext('webgl2');
      if (!gl || gl.isContextLost()) throw Error('No live WebGL 2 context');
      const debug = gl.getExtension('WEBGL_debug_renderer_info');
      return { renderer: gl.getParameter(debug?.UNMASKED_RENDERER_WEBGL ?? gl.RENDERER),
        version: gl.getParameter(gl.VERSION), maxTexture: gl.getParameter(gl.MAX_TEXTURE_SIZE),
        maxRenderbuffer: gl.getParameter(gl.MAX_RENDERBUFFER_SIZE),
        maxArrayLayers: gl.getParameter(gl.MAX_ARRAY_TEXTURE_LAYERS),
        viewportLimit: [...gl.getParameter(gl.MAX_VIEWPORT_DIMS)] };
    });
    await view();
    await canvas.focus();
    if (dpr === 2) {
      await click(365, 171, 'menu=Rooms');
      await click(97, 134, 'playing=Bedroom');
      await shot('bedroom');
      run.bedroom = await frameTimes(page);
      return;
    }

    await click(397, 13, 'release=');
    // Build 20 introduced a second row, build 21 a second stage.
    // Only explicit historical sites may have a smaller campaign.
    const release = markers.join('\n').match(/FLATSPELL release=(\d+)\b/);
    assert(release, 'Missing release marker in the selected site');
    const build = Number(release[1]);
    assert(process.env.FIDELITY_SITE || build >= 21, 'Rebuild the current ten-room site');
    const cards = build < 20 ? [['Lounge',240,134],['Kitchen',383,134]]
      : [['Lounge',240,166],['Kitchen',383,166],['Bathroom',169,86],['Balcony',312,86]];
    if (build >= 21) cards.push(
      ['Clockwork',97,166],['Vinyl',240,166],['Kettle',383,166],['Lagoon',169,86],['Orbit',312,86],
    );
    await shot('notes');
    await key('Escape', 'menu=Title');
    await click(365, 141, 'menu=Controls');
    await shot('controls');
    await key('Escape', 'menu=Title');
    // A historical site can carry a different edit of the opening.
    const count = process.env.FIDELITY_SITE ? ''
      : JSON.parse(await readFile(join(root,'game/opening.json'),'utf8')).beats.length;
    await click(365, 201, 'intro=1/' + count);
    await shot('intro');
    await key('Escape', 'playing=Bedroom');
    await shot('bedroom');
    run.bedroom = await frameTimes(page);
    await key('KeyT', 'talk=Bedroom');
    await shot('talk');
    await key('Escape', 'talk=closed');
    // Use real controls, holding each pose through the composited screenshot.
    const action = (code, marker, name) => key(code, marker, async () => {
      await delay(140);
      await shot(name, false);
    });
    await action('KeyW', 'jump', 'jump');
    await key('KeyR', 'room=Bedroom');
    await action('Space', 'attack', 'die');
    await key('KeyR', 'room=Bedroom');
    await key('KeyD', 'move', async () => {
      await delay(130);
      await action('KeyS', 'crouch', 'slide');
    });
    await key('KeyR', 'room=Bedroom');
    await key('KeyQ', 'active=Iulia');
    await action('KeyE', 'upcast', 'upcast');
    await key('KeyR', 'room=Bedroom');
    await action('Space', 'attack', 'missile');
    await key('KeyP', 'paused=true');
    await shot('paused');
    for (const [room, x, y] of cards) {
      await click(240, 117, 'menu=Rooms');
      if (room === 'Lounge') await shot('rooms');
      if (room === 'Clockwork') {
        await click(240, 218, 'stage=2');
        await shot('rooms-dream');
      }
      await click(x, y, 'playing=' + room);
      await shot(room.toLowerCase());
      await key('KeyP', 'paused=true');
    }
    await click(240, 65, 'menu=Title');
    await click(365, 96, 'menu=Files');
    await shot('files');
    await key('Escape', 'menu=Title');
    await click(365, 186, 'menu=Confirm(Start)');
    await shot('confirm');
    await key('Escape', 'menu=Title');
    if (width === 960) {
      // Resize the existing window in both directions and click near its lower edge.
      for (const [w, h, name] of [[1200, 540, 'pillarbox'], [960, 720, 'letterbox']]) {
        await page.setViewportSize({ width: w, height: h });
        await view();
        await click(397, 13, 'release=');
        await shot(name);
        await key('Escape', 'menu=Title');
      }
      await page.setViewportSize({ width, height });
      await view();
    } else {
      // Include panel streaming and eviction. Avoid screenshots during the
      // input replay so readbacks cannot stall the sampled frames.
      const start = markers.length;
      await key('F8', 'replay');
      await page.evaluate(() => {
        let previous = window.fidelity.draws;
        const times = window.replayTimes = [];
        const sample = time => {
          if (window.fidelity.draws !== previous) times.push(time);
          previous = window.fidelity.draws;
          window.replayLoop = requestAnimationFrame(sample);
        };
        window.replayLoop = requestAnimationFrame(sample);
      });
      // Measure ordinary F8 at 1× through every doorway, including Orbit.
      let since = start;
      for (const marker of [...cards.map(([room]) => 'room=' + room), 'won']) {
        since = await expect(marker, since, 150_000);
      }
      assert(!markers.slice(start).some(m => m.includes('FLATSPELL fast_forward=')));
      run.replay = intervals(await page.evaluate(() => {
        cancelAnimationFrame(window.replayLoop);
        const times = window.replayTimes;
        return times.slice(1).map((t, i) => t - times[i]);
      }));
      await shot('won');
      console.log(cards.length + 1, 'rooms in replay', run.replay.count, 'frames, p95 ms', run.replay.p95Ms);
    }
    check();
  } catch (error) {
    problem(error.message.slice(0, 600));
    console.error(id, error.message.slice(0, 600));
  } finally {
    run.gl = await page.evaluate(() => window.fidelity).catch(() => null);
    if (!run.gl?.storageCalls || !run.gl?.firstSubmitMs) problem('Missing WebGL counters');
    console.log(id, run.shots.length, 'shots, first colour ms', run.firstColourMs,
      'texture peak bytes', run.gl?.peakTextureBytes, 'median ms', run.bedroom?.medianMs);
    await page.close();
    await writeFile(join(out, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  }
}

// Playwright's context scale alone changes devicePixelRatio and pointer
// coordinates but leaves Chromium's observed physical box at the host scale.
for (const dpr of [1, 2]) {
  const browser = await chromium.launch({
    ...(process.env.CHROME_BIN ? { executablePath: process.env.CHROME_BIN } : { channel: 'chrome' }),
    headless: true,
    args: ['--enable-webgl', '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader',
      '--disable-background-networking', '--no-proxy-server', '--host-resolver-rules=MAP * ~NOTFOUND',
      '--force-device-scale-factor=' + dpr],
  });
  try {
    report.chrome = browser.version();
    if (dpr === 1) await inspect(browser, 1920, dpr);
    await inspect(browser, 960, dpr);
  } finally {
    await browser.close();
  }
}
console.log('WebGL comparison saved to', out);
if (report.issues.length) {
  console.warn(report.issues);
  process.exitCode = 1;
}
