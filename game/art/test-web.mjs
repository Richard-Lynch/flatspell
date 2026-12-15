// Exercise the shipped WebGL build with real keyboard events and rendered frames.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { readFile, realpath, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { extname, join, sep } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { checkFavicon } from './check-favicon.mjs';
import { observeAudio } from './check-audio.mjs';
import { chromium } from 'playwright-core';
import { PNG } from 'pngjs';

const logs = fileURLToPath(new URL('../../logs/', import.meta.url));
const site = await realpath(new URL('../../data/site/', import.meta.url));
const lowerCards = [['Bathroom', 169, 86], ['Balcony', 312, 86]];
const dreamCards = [
  ['Clockwork', 97, 166], ['Vinyl', 240, 166], ['Kettle', 383, 166],
  ['Lagoon', 169, 86], ['Orbit', 312, 86],
];
const practiceCards = [...lowerCards, ...dreamCards];
const rooms = ['Bedroom', 'Lounge', 'Kitchen', ...practiceCards.map(([name]) => name)];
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
function measure(png, previous, fraction = 1) {
  const { width, height, data } = PNG.sync.read(png);
  const colours = new Set();
  let changed = 0;
  let sampled = 0;
  for (let y = 0; y < height * fraction; y += 8) {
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

// Match the game's semibold Fredoka at its raster size, then scale into
// the 480 x 270 playfield. Length caps alone miss lines full of wide glyphs.
async function checkTextWidths(page, history, dialogue, beats) {
  const font = (await readFile(new URL('../assets/Fredoka.ttf', import.meta.url))).toString('base64');
  const overflow = await page.evaluate(async ({ font, history, dialogue, beats }) => {
    const face = new FontFace('Notes', Uint8Array.from(atob(font), ch=>ch.charCodeAt(0)), { weight:'100 900' });
    document.fonts.add(await face.load());
    const context = document.createElement('canvas').getContext('2d');
    const fits = (line, size, limit) => {
      const raster = size <= 12 ? 48 : size <= 28 ? 112 : 208;
      context.font = '600 ' + raster + 'px Notes';
      return context.measureText(line).width * size/raster <= limit;
    };
    const problems = [];
    if (fits('W'.repeat(54), 10.5, 336)) throw Error('Width guard did not detect oversized text');
    for (const [index, item] of history.entries()) {
      const tag = `v${item.version}  ·  Release ${index+1}`;
      if (!fits(tag, 8.6, 112) || !fits(item.title, 15, 336)
        || item.lines.some(line => !fits(line,10.5,336))) problems.push(tag);
    }
    for (const room of ['Bedroom', 'Lounge', 'Kitchen', 'Bathroom', 'Balcony']) {
      if (!fits('2·4  ' + room, 9, 66)) problems.push('Save name ' + room);
    }
    for (const warning of ['Storage unavailable. Memory only.', 'Unreadable save. See Save files.',
      'Memory only. Export to keep it.']) {
      if (!fits(warning, 8.2, 142)) problems.push(warning);
    }
    for (const digit of '0123456789') {
      if (!fits(digit.repeat(4),9,22) || !fits(digit.repeat(7),8,36)) problems.push('Nug count ' + digit);
    }
    const rowsFit = (text, size, width) => Array.isArray(text) && text.length > 0 && text.length <= 2
      && text.every(row => row.trim() && !/[\r\n]/.test(row) && fits(row, size, width));
    for (const { id, line } of beats) {
      if (!fits(line.speaker, 14, 94) || !rowsFit(line.text, 11.8, 334)) {
        problems.push('Intro ' + id + ' ' + JSON.stringify(line));
      }
    }
    for (const scene of dialogue) {
      for (const [index, { speaker, text }] of scene.lines.entries()) {
        const label = scene.room + (scene.buddy ? ' with Buddy' : '') + ' turn ' + (index + 1);
        if (!['Richie', 'Iulia'].includes(speaker) || !fits(speaker, 12.2, 75)) {
          problems.push(label + ' speaker ' + speaker);
        }
        if (!rowsFit(text, 12.3, 283)) {
          problems.push(label + ' text ' + JSON.stringify(text));
        }
      }
    }
    document.fonts.delete(face);
    return problems;
  }, {font, history, dialogue, beats});
  assert.deepEqual(overflow, [], 'Check the title label, release notes, intro and dialogue layout');
}

// Drive the real WebGL gamepad adapter. Install the pad only in this
// Playwright tab. Each getGamepads call returns a fresh button snapshot.
async function virtualPad(page, frames) {
  await page.evaluate(() => {
    window.heldButton = -1;
    Object.defineProperty(navigator, 'getGamepads', {
      configurable: true,
      value() {
        return [{
          connected: true, index: 0, id: 'Preview pad', mapping: 'standard',
          timestamp: performance.now(), axes: [0, 0, 0, 0],
          buttons: Array.from({ length: 17 }, (_, i) => {
            const pressed = window.heldButton === i;
            return { pressed, touched: pressed, value: Number(pressed) };
          }),
        }];
      },
    });
  });
  await frames();
  async function button(index) {
    await page.evaluate(i => { window.heldButton = i; }, index);
    await frames();
  }
  return {
    async tap(index) {
      await button(index);
      await button(-1);
    },
    async remove() {
      await page.evaluate(() => {
        delete navigator.getGamepads;
        delete window.heldButton;
      });
      await frames();
    },
  };
}

async function exercise(page, log, hiDpi) {
  // Keep startup and controls separate from the F8 playback budget.
  let deadline = Date.now() + (hiDpi ? 90_000 : 360_000);
  const { sound, readMusic, readEffects } = hiDpi ? {} : await observeAudio(page, log);
  const markers = [];
  let error, replayOrder, leavingBook = false;
  function fail(reason) {
    log(reason);
    error ??= new Error(reason);
  }
  page.on('crash', () => fail('Chrome renderer crashed'));
  page.on('pageerror', reason => fail(reason.stack || reason.message));
  page.on('requestfailed', req => {
    // Returning to play can cancel a lazy thumbnail. Only excuse that
    // specific navigation, never a missing asset or game request.
    const url = new URL(req.url());
    if (leavingBook && url.origin === origin && url.pathname.startsWith('/art/') &&
        req.resourceType() === 'image' && req.failure()?.errorText === 'net::ERR_ABORTED') return;
    fail(`${req.url()} ${req.failure()?.errorText}`);
  });
  page.on('response', res => {
    if (res.status() >= 400) fail(`HTTP ${res.status()} ${res.url()}`);
  });
  page.on('console', msg => {
    log(`[${msg.type()}] ${msg.text()}`);
    if (/AudioContext.*not allowed|user gesture.*audio/i.test(msg.text())) fail(msg.text());
    if (msg.text().includes('FLATSPELL ')) markers.push(msg.text());
    // Fail on a missed room or early victory instead of waiting for a timeout.
    const event = replayOrder && msg.text().match(/FLATSPELL (room=\w+|dead|won)\b/);
    if (event) {
      const wanted = replayOrder.shift();
      if (event[1] !== wanted) fail('Expected ' + wanted + ' in replay, got ' + event[1]);
    }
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
  async function capture(name, previous, minimumChange = .1, fraction = 1) {
    const end = Math.min(deadline, Date.now() + 20_000);
    let details;
    do {
      if (error) throw error;
      const png = await canvas.screenshot({ timeout: 10_000 });
      const frame = measure(png, previous, fraction);
      if (hiDpi) assert.deepEqual([frame.width, frame.height], [1920, 1080], 'Wrong physical screenshot size');
      details = `${frame.width}×${frame.height}, ${frame.colours} colours`;
      if (previous) details += `, ${(frame.changed * 100).toFixed(1)}% changed`;
      if (frame.colours >= 100 && (!previous || frame.changed > minimumChange)) {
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
  const origin = process.env.FLATSPELL_TEST_ORIGIN || `http://127.0.0.1:${server.address().port}`;
  await page.route('**/*', route => {
    const destination = new URL(route.request().url());
    if (destination.pathname.startsWith('/api/save')) fail('Unexpected save request during ordinary play');
    if (destination.origin === origin) return route.continue();
    return route.abort('blockedbyclient');
  });
  await page.routeWebSocket('**/*', socket => socket.close());
  const url = hiDpi ? origin + '/?quality=lite' : origin;
  const loaded = await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 60_000 });
  if (process.env.FLATSPELL_TEST_ORIGIN) {
    assert.equal(new URL(page.url()).origin, origin);
    assert.match(process.env.FLATSPELL_TEST_COMMIT ?? '', /^[0-9a-f]{40}$/);
    assert.equal(await loaded.headerValue('x-flatspell-commit'),process.env.FLATSPELL_TEST_COMMIT);
    log('Confirmed game served by ' + origin + ' at ' + process.env.FLATSPELL_TEST_COMMIT);
  }
  await expect('ready');
  assert.equal(await page.evaluate(() => flatspellSave.hasServer()), !!process.env.FLATSPELL_TEST_ORIGIN);
  if (hiDpi) {
    assert(markers.some(m => /FLATSPELL quality=Lite max_dimension=\d+/.test(m)), 'Lite profile missing');
    await page.locator('#notice').waitFor({ state: 'detached', timeout: 20_000 });
    await page.waitForFunction(() => document.querySelector('#game').width === 1920,
      null, { timeout: 15_000 });
    const view = await canvas.evaluate(async c => {
      const gl = c.getContext('webgl2');
      if (!gl || gl.isContextLost()) throw Error('Missing HiDPI WebGL 2 context');
      const physical = await new Promise(resolve => {
        const observer = new ResizeObserver(([entry]) => {
          observer.disconnect();
          const box = entry.devicePixelContentBoxSize?.[0];
          resolve(box && [box.inlineSize, box.blockSize]);
        });
        observer.observe(c, { box: 'device-pixel-content-box' });
      });
      return { dpr: devicePixelRatio, css: [c.clientWidth, c.clientHeight], physical,
        surface: [c.width, c.height], buffer: [gl.drawingBufferWidth, gl.drawingBufferHeight] };
    });
    log('Lite Rooms ' + JSON.stringify(view));
    const hd = [1920, 1080];
    assert.deepEqual(view, { dpr: 2, css: [960, 540], physical: hd, surface: hd, buffer: hd });
    await click(365, 171, 'menu=Rooms');
    await capture('rooms-2x');
    if (process.env.FLATSPELL_TEST_ORIGIN) {
      await press('Escape', 'menu=Title');
      await capture('local-title');
      await page.emulateMedia({reducedMotion:'reduce'});
      await click(397, 34, 'artbook=open');
      await page.waitForURL(origin + '/art/');
      const back = page.locator('#returnToGame');
      await back.waitFor({state:'visible'});
      assert.equal(await back.evaluate(a=>a.href), origin + '/');
      assert.equal(await back.innerText(),'Play game');
      await page.locator('#pose').evaluate(img => img.decode());
      const start = markers.length;
      leavingBook = true;
      await back.click();
      await page.waitForURL(origin + '/');
      leavingBook = false;
      await expect('ready', start, Date.now()+60_000);
      await page.locator('#notice').waitFor({state:'detached', timeout:40_000});
      await page.locator('canvas#game').waitFor({state:'visible'});
      assert.equal(await current(),null);
      log('Title → art book → title on the same installed origin');
    }
    if (error) throw error;
    return;
  }
  await checkFavicon(page);
  await expect('room=Bedroom');
  await canvas.focus();
  assert.equal(await page.evaluate(() => window.flatspellArtBook(false)), !!process.env.FLATSPELL_TEST_ORIGIN);
  const title = await capture('title');
  assert.equal((await readMusic()).starts, 0, 'Music started without activation');
  assert.equal(await current(), null, 'Empty title must not write to storage');
  const history = JSON.parse(await readFile(new URL('../releases.json',import.meta.url),'utf8'));
  const dialogue = JSON.parse(await readFile(new URL('../dialogue.json', import.meta.url), 'utf8'));
  const { beats } = JSON.parse(await readFile(new URL('../opening.json', import.meta.url), 'utf8'));
  for (const kind of ['bedside', 'snooze', 'melt', 'tiny', 'duck', 'stars']) {
    assert(beats.some(b => b.shot === kind), 'Missing opening shot ' + kind);
  }
  await checkTextWidths(page, history, dialogue, beats);
  const label = n => `release=${n} version=${history[n-1].version}`;
  await click(397,13,label(history.length));
  await capture('notes',title);
  await page.keyboard.press('F8');
  for (let n=history.length-1;n>0;n--) {
    await press('Enter',label(n));
  }
  await capture('notes-first',title);
  assert(!markers.some(line=>line.includes('FLATSPELL replay')), 'F8 interrupted release notes');
  if (history.length>1) await click(130,51,label(2));
  await press('Escape','menu=Title');
  await press('Enter',label(history.length));
  await click(240,51,'menu=Title');
  assert.equal(await current(),null);
  assert.equal(await backup(),null);
  await click(365, 141, 'menu=Controls');
  await capture('controls', title);
  await click(140, 50, 'audio music=false effects=true');
  await click(340, 50, 'audio music=false effects=false');
  await capture('muted', title);
  await click(140, 50, 'audio music=true effects=false');
  assert.equal((await readMusic()).starts, 0, 'A title gesture started music');
  await press('Escape', 'menu=Title');
  await click(365, 171, 'menu=Rooms');
  const picker = await capture('rooms', title);
  await click(240, 218, 'stage=2');
  await capture('rooms-dream', picker, .025);
  await click(240, 218, 'stage=1');
  await click(383, 166, 'playing=Kitchen practice=true');
  await sound('playing');
  await press('KeyM', 'audio music=false effects=false');
  await sound('muted');
  await press('KeyW', 'jump');
  await press('Space','attack');
  await delay(400);
  assert.equal((await readEffects()).length, 0, 'Muted gameplay emitted effects');
  await press('KeyR','room=Kitchen');
  await press('KeyN', 'audio music=false effects=true');
  // Let the game consume held inputs and render the new page before inspecting it.
  const frames = () => page.evaluate(() => new Promise(resolve =>
    requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(resolve)))));
  // Start on Continue, then put the focus next to the saved room. An
  // unobstructed badge has visible text and stays put under either input.
  async function checkTitleFooter(width) {
    const hosted = !!process.env.FLATSPELL_TEST_ORIGIN;
    const box = await canvas.boundingBox();
    const point = (x,y) => page.mouse.move(box.x + box.width*x/480, box.y + box.height*(1-y/270));
    const size = width === 480 ? '-small' : width === 1920 ? '-1080p' : '';
    const tag = (hosted ? 'local' : 'standalone') + '-saved' + size;
    await point(365,216);
    await frames();
    const before = PNG.sync.read(await canvas.screenshot());
    if (width === 480) {
      await point(hosted ? 397 : 83, 34);
    } else {
      // Two up from Continue passes Release notes and selects Art book
      // (Watch intro on the static site). Do not activate either button.
      for (const key of ['KeyW', 'ArrowUp']) {
        await page.keyboard.down(key);
        await frames();
        await page.keyboard.up(key);
        await frames();
      }
    }
    await frames();
    const after = PNG.sync.read(await canvas.screenshot({path:join(logs,'web-' + tag + '.png')}));
    const scale = width/480;
    for (const png of [before,after]) {
      assert.deepEqual([png.width,png.height], [480*scale,270*scale]);
    }
    // Check composited pixels, including the actual focus outline. Ignore
    // the outermost anti-aliased edges and scale thresholds with pixel area.
    const count = (x,y,w,h,match) => {
      let n = 0;
      for(let j=Math.round((270-y-h)*scale);j<Math.round((270-y)*scale);j++) {
        for(let i=Math.round(x*scale);i<Math.round((x+w)*scale);i++) {
          const p = 4*(j*after.width+i);
          if (match(after.data[p],after.data[p+1],after.data[p+2],p)) n++;
        }
      }
      return n/(scale*scale);
    };
    const mint = (r,g,b) => g>175 && g-r>45 && b>150;
    const cream = (r,g,b) => r>188 && g>180 && b>155;
    const gold = (r,g,b) => r>228 && g>190 && b<190;
    const moved = (r,g,b,i) => Math.abs(before.data[i]-r)+Math.abs(before.data[i+1]-g)+Math.abs(before.data[i+2]-b)>20;
    assert(count(hosted ? 345 : 31,29,104,10,gold)>380, tag+' missing focus');
    assert(count(170,28,62,12,mint)>35, tag+' missing room');
    assert(count(251,28,8,12,cream)>4, tag+' missing star count');
    assert(count(285,28,23,12,cream)>4, tag+' missing nug count');
    assert(count(28,7,110,12,mint)>45, tag+' missing version');
    assert(count(168,7,144,12,cream)>45, tag+' missing controls');
    assert(count(168,28,144,12,moved)<2, tag+' focus changed save status');
    log('Visible save, version and controls under '+(width === 480 ? 'pointer' : 'keyboard')+' focus on '+tag);
    // Keyboard focus leaves the cursor parked on Continue. Move within
    // its hit box so the next Enter also sees a fresh pointer position.
    await point(360,216);
    await frames();
  }

  async function checkEffect(cue, action, heldKey) {
    const before = (await readEffects()).length;
    try {
      if (heldKey) await page.keyboard.down(heldKey);
      else await action();
      await page.waitForFunction(({ cue, before }) =>
        window.readEffects().slice(before).some(e => e.cue === cue && e.rms > .0001),
        { cue, before }, { timeout: 12_000 });
      if (heldKey === 'KeyW') await delay(350);
    } catch (error) {
      log('Waiting for '+cue+', observed '+JSON.stringify((await readEffects()).slice(before)));
      throw error;
    } finally {
      if (heldKey) await page.keyboard.up(heldKey);
    }
    const events = (await readEffects()).slice(before).filter(e => e.cue === cue);
    assert.equal(events.length, 1, 'Expected one ' + cue + ' cue');
    log('Effect ' + JSON.stringify(events[0]));
  }
  const freezeTime = () => page.evaluateHandle(() => {
    const original = performance.now;
    let now = performance.now();
    performance.now = () => now;
    return {
      advance(ticks=3) { now += ticks*1000/60; },
      // Lagging software renderers may take longer than a whole phase
      // to copy one frame. Don't simulate that entire delay in one go.
      follow() { now = Math.min(now + 8*1000/60, original.call(performance)); },
      restore() { performance.now = original; },
    };
  });
  // Check sound at normal speed. For the screenshot, hold the browser's
  // monotonic clock, queue a second key press and advance exactly three
  // fixed ticks. This catches a 200 ms swing even on software WebGL. The
  // controls, WebGL renderer and hit tests are the same as in free play.
  async function strike(key, marker, cue, name, up) {
    await checkEffect(cue, () => press(key, marker));
    await delay(450);
    await frames();
    const {spawn, floor} = JSON.parse(await readFile(new URL('../levels/kitchen.json', import.meta.url)));
    const box = await canvas.boundingBox();
    const idle = PNG.sync.read(await page.screenshot({clip: box}));
    const since = markers.length;
    let png;
    const clock = await freezeTime();
    try {
      await frames();
      await page.keyboard.press(key);
      await frames();
      await clock.evaluate(c => c.advance());
      await expect(marker, since, Date.now() + 12_000);
      await frames();
      png = await page.screenshot({clip:box, timeout:10_000});
    } finally {
      await delay(50); // Restoring the real clock must never move time backwards.
      await clock.evaluate(c => c.restore());
      await clock.dispose();
    }
    const {width, height, data} = PNG.sync.read(png);
    const unit = width / 480;
    let count = 0;
    for (let y = 0; y < height; y++) {
      const dy = (height-y)/unit - floor;
      if (up ? dy < 36 || dy > 53 : dy < 0 || dy > 26) continue;
      for (let x = Math.floor((spawn+(up?-14:18))*unit); x < (spawn+(up?14:38))*unit; x++) {
        const i = (y*width+x)*4;
        const r = data[i], g = data[i+1], b = data[i+2];
        if (up ? g > 180 && b > 105 && r < g-55 : r > 215 && r > g+22 && b < 125) {
          if (Math.abs(r-idle.data[i])+Math.abs(g-idle.data[i+1])+Math.abs(b-idle.data[i+2]) > 70) count++;
        }
      }
    }
    assert(count > 12*unit*unit, 'Missing arc for '+marker+' ('+count+' matching pixels)');
    await writeFile(join(logs,'web-'+name+'.png'), png);
    log(name+' painted '+count+' matching pixels');
  }

  await checkEffect('Jump', null, 'KeyW');
  await checkEffect('DieReady', () => checkEffect('Die', () => press('Space', 'attack')));
  await press('KeyR','room=Kitchen');
  await strike('KeyJ','melee=Richie direction=Forward','Paint','strike',false);
  await press('KeyR','room=Kitchen');
  await checkEffect('Hurt', null, 'KeyD');
  await press('KeyR','room=Kitchen');
  await checkEffect('Swap', () => press('KeyQ','active=Iulia'));
  await checkEffect('MissileReady', () => checkEffect('Missile', () => press('KeyE','upcast')));
  await strike('KeyI','melee=Iulia direction=Up','Ribbon','strike-up',true);
  await sound('muted');
  await press('KeyM', 'audio music=true effects=true');
  await sound('playing');
  await press('KeyN', 'audio music=true effects=false');
  await sound('playing');
  await press('KeyR','room=Kitchen');
  await sound('playing');
  await press('KeyP', 'paused=true');
  await sound('paused');
  await click(240, 117, 'menu=Rooms');
  await click(240, 166, 'playing=Lounge practice=true');
  await sound('playing');
  assert((await readMusic()).states.includes('suspended'), 'No pause event');
  await press('KeyN', 'audio music=true effects=true');
  await checkEffect('Jump', null, 'KeyW');

  // Start in the apartment. After switching to Clockwork, reopening the
  // picker from a paused room must stay in the same stage through Orbit.
  for (const [room, x, y] of practiceCards) {
    await press('KeyP', 'paused=true');
    await click(240, 117, 'menu=Rooms');
    if (room === 'Clockwork') {
      const apartment = await capture('paused-after-dark');
      await click(240, 218, 'stage=2');
      await capture('paused-dream', apartment, .025);
    }
    await click(x, y, 'playing=' + room + ' practice=true');
    await sound('playing');
    await press('KeyW', 'jump');
    await press('KeyR', 'room=' + room);
    assert.equal(await current(), null, room + ' practice wrote a campaign');
    assert.equal(await backup(), null, room + ' practice wrote a backup');
  }

  // Exercise optional dialogue in practice. Keep the campaign and its controls
  // checks independent, with effects enabled here to catch leaked gameplay input.
  await press('KeyP', 'paused=true');
  await click(240, 117, 'menu=Rooms');
  await click(240, 218, 'stage=1');
  await click(97, 166, 'playing=Bedroom practice=true');
  await sound('playing');
  const turns = dialogue.find(scene => scene.room === 'Bedroom' && !scene.buddy).lines;
  assert.deepEqual(turns.map(t => t.speaker), ['Iulia', 'Richie', 'Iulia', 'Richie', 'Iulia']);
  const turn = i => `talk=Bedroom line=${i+1}/${turns.length} speaker=${turns[i].speaker} tick=`;
  const talkStart = markers.length;
  const effectStart = (await readEffects()).length;
  const spoken = () => markers.slice(talkStart).filter(m => m.includes('FLATSPELL talk='));
  async function holdSpace(marker, check) {
    const since = markers.length;
    await page.keyboard.down('Space');
    try {
      const next = await expect(marker, since, Date.now() + 20_000);
      await frames();
      await check(next);
    } finally {
      await page.keyboard.up('Space');
    }
  }

  // Hold jump across the final page and keep Space down into play.
  async function dismiss(marker, check) {
    await page.keyboard.down('KeyW');
    try {
      await frames();
      await holdSpace(marker, check);
    } finally {
      await page.keyboard.up('KeyW');
    }
  }

  await press('KeyT', turn(0));
  await sound('paused');
  const heldAt = (await readMusic()).time;
  await frames();
  const firstPage = await capture('talk');
  await holdSpace(turn(1), async () => {
    // The apartment is stationary. Only the portrait and text need to change.
    await capture('talk-next', firstPage, .004);
    assert.equal(spoken().length, 2, 'Held Space advanced more than one turn');
  });
  for (let i = 2; i < turns.length; i++) await press('Enter', turn(i));
  const ticks = spoken().map(m => m.match(/\btick=(\d+)/)?.[1]);
  assert(ticks[0] && ticks.length === turns.length && ticks.every(t => t === ticks[0]),
    'Dialogue skipped a turn or advanced the simulation: ' + JSON.stringify(ticks));
  assert.equal((await readMusic()).time, heldAt, 'Music progressed during dialogue');

  await dismiss('talk=closed', () => sound('playing'));
  assert.equal(spoken().length, turns.length + 1, 'Unexpected dialogue transition');
  await press('KeyT', turn(0));
  await sound('paused');
  await press('Escape', 'talk=closed');
  await sound('playing');
  assert.equal(spoken().length, turns.length + 3, 'Escape did not skip the conversation');
  assert(!markers.slice(talkStart).some(m => /FLATSPELL (attack|jump|upcast)\b/.test(m)),
    'Dialogue input leaked into gameplay');
  assert(!(await readEffects()).slice(effectStart).some(e => ['Jump', 'Die', 'Missile'].includes(e.cue)),
    'Dialogue triggered a gameplay sound');
  await press('KeyN', 'audio music=true effects=false');
  await sound('playing');
  await press('KeyP', 'paused=true');
  await click(240, 65, 'menu=Title');
  assert.equal(await current(), null, 'Practice must not create a campaign');
  assert(!markers.some(m => m.includes('FLATSPELL intro=')), 'Intro started before New game');

  const beat = (n, preview = false, still = false) =>
    `intro=${n}/${beats.length} shot=${beats[n-1].id} preview=${preview} still=${still}`;
  // The top of the frame contains only the illustration. A caption change
  // or moving the button focus cannot satisfy the visual comparison.
  const picture = .60;
  async function newGame() {
    const start = markers.length;
    const shown = () => markers.slice(start).filter(m => m.includes('FLATSPELL intro='));
    let previous = title;
    async function shot(n) {
      // The animation settles, but only the reader can advance the text.
      await delay(50 + Math.ceil(1000 * beats[n-1].ticks / 60));
      await frames();
      previous = await capture('intro-' + n, previous, .025, picture);
      assert.equal(shown().length, n, 'Intro advanced without a fresh press');
    }
    await sound('paused');
    const clock = (await readMusic()).time;
    await holdSpace(beat(1), () => shot(1));
    const firstSave = await current();
    assert.equal(JSON.parse(firstSave).state.tick, 0);
    await press('KeyP', 'intro_paused=true');
    await press('Enter', 'intro_paused=false');
    await press('KeyR', 'intro_still=true');
    await press('KeyR', 'intro_still=false');
    await press('KeyM', 'audio music=false effects=false');
    await press('KeyN', 'audio music=false effects=true');
    await press('KeyM', 'audio music=true effects=true');
    await press('KeyN', 'audio music=true effects=false');
    assert.equal(shown().length, 1, 'Intro controls advanced the scene');
    const pad = await virtualPad(page, frames);
    try {
      for (let n = 2; n <= beats.length; n++) {
        if (n % 3 === 0) {
          const before = markers.length;
          await pad.tap(0); // South on a standard pad
          await expect(beat(n), before, Date.now() + 20_000);
        } else {
          await press(n % 2 ? 'Space' : 'Enter', beat(n));
        }
        // Extra lines may hold the same illustration.
        if (beats[n-1].shot !== beats[n-2].shot) await shot(n);
      }
    } finally {
      await pad.remove();
    }
    assert.equal(shown().length, beats.length, 'Expected each opening line exactly once');
    assert.equal(await current(), firstSave, 'The opening changed the initial checkpoint');
    assert.equal(await backup(), null, 'The opening created a backup');
    assert.equal((await readMusic()).time, clock, 'Music progressed during the intro');
    assert(!markers.slice(start).some(m => m.includes('FLATSPELL playing=')), 'Early gameplay');
    await dismiss('intro_end=play', async next => {
      await expect('playing=Bedroom practice=false', next, Date.now() + 20_000);
      await sound('playing');
    });
    // The handoff is already playable. Let the 26-tick visual blend clear
    // before taking the Bedroom reference used later in the replay.
    await delay(500);
    await frames();
    const bedroom = await capture('bedroom', previous);
    assert(!markers.slice(start).some(m => /FLATSPELL (attack|jump|upcast)\b/.test(m)),
      'Intro input leaked into gameplay');
    return bedroom;
  }
  const bedroom = await newGame();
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
  await press('KeyM', 'audio music=false effects=false');
  await sound('muted');
  const preferences = () => page.evaluate(() => JSON.parse(localStorage.getItem('flatspell.audio.v1')));
  assert.deepEqual(await preferences(), { music: false, effects: false });
  await press('KeyP', 'paused=true');
  await capture('paused');
  const saved = await current();
  assert.equal(JSON.parse(saved).state.active, 1);
  await click(240, 65, 'menu=Title');
  await checkTitleFooter(1200);
  assert.equal(await current(), saved, 'Focusing a title action changed the paused campaign');
  const previous = markers.length;
  await page.reload({waitUntil:'domcontentloaded'});
  await expect('ready', previous, Date.now() + 30_000);
  await canvas.focus();
  await press('Enter', 'playing=Bedroom practice=false active=Iulia');
  assert(!markers.slice(previous).some(m => m.includes('FLATSPELL intro=')), 'Continue opened the intro');
  assert.deepEqual(await preferences(), { music: false, effects: false });
  await press('KeyN', 'audio music=false effects=true');
  assert.equal((await readMusic()).starts, 0, 'Reload ignored music preference');
  await press('KeyM', 'audio music=true effects=true');
  await sound('playing');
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
  const baseline = (await readEffects()).length;
  deadline = Date.now() + 360_000;
  await page.evaluate(() => window.armShortCues());
  replayOrder = [...rooms.map(name => 'room=' + name), 'won'];
  const replay = await press('F8', 'replay');
  await sound('playing');
  const checkpoint = await current();
  const loungeStart = await expect('room=Lounge', replay);
  await sound('playing');
  const lounge = await capture('lounge', bedroom);
  const joined = await expect('buddy=joined', loungeStart);
  await press('F4','boxes=true');
  const crossing = await expect('obstacle=rail', joined);
  const rail = await freezeTime();
  try {
    await frames();
    await capture('rail-bounds');
  } finally {
    await rail.evaluate(c => c.restore());
    await rail.dispose();
  }
  await press('F4','boxes=false');
  const kitchenStart = await expect('room=Kitchen', crossing);
  await page.evaluate(() => {
    const times = [];
    let last = 0, id;
    function sample(t) {
      if (last) times.push(t - last);
      last = t;
      id = requestAnimationFrame(sample);
    }
    id = requestAnimationFrame(sample);
    window.kitchenIntervals = () => {
      cancelAnimationFrame(id);
      return times.sort((a,b) => a-b);
    };
  });
  await sound('playing');
  const track = await readMusic();
  assert(track.time > track.duration, 'Replay never crossed the loop boundary');
  // Hold time *before* copying each phase. Waiting until after the
  // warning screenshot could miss the entire column on a slow GPU.
  // Follow the actual demo without changing its inputs or the game clock
  // outside this one crossing. Never run ahead of real time.
  let roomFrame;
  const water = await freezeTime();
  let cursor = kitchenStart;
  async function phase(label) {
    const limit = Math.min(deadline, Date.now() + 45_000);
    const prefix = 'FLATSPELL obstacle=tap-';
    while (Date.now() < limit) {
      if (error) throw error;
      const at = markers.findIndex((m, i) => i >= cursor && m.includes(prefix));
      if (at >= 0) {
        assert(markers[at].includes(prefix + label), 'Unexpected tap phase ' + markers[at]);
        cursor = at + 1;
        return;
      }
      await water.evaluate(c => c.follow());
      await frames();
    }
    throw Error('Missing tap phase ' + label);
  }
  try {
    await frames();
    roomFrame = await capture('kitchen', lounge);
    await phase('warning');
    await capture('tap-warning');
    await phase('flow');
    await capture('tap-flow');
    // F4 still responds on display frames with simulation time held.
    await press('F4','boxes=true');
    await frames();
    await capture('tap-bounds');
    await press('F4','boxes=false');
    await phase('safe');
    await capture('tap-safe');
  } finally {
    await water.evaluate(c => c.restore());
    await water.dispose();
  }
  let roomStart = await expect('room=Bathroom', kitchenStart);
  const intervals = await page.evaluate(() => window.kitchenIntervals());
  if (intervals.length) {
    const p = q => intervals[Math.floor(intervals.length*q)].toFixed(2);
    log('Kitchen animation frames ' + intervals.length + ', p50 ' + p(.5) + ' ms, p95 ' + p(.95) + ' ms');
  }

  // Keep the first three rooms, loop check and Kitchen timings at 1×.
  // Hold the real demo shortcut through the remaining seven rooms. Keep
  // the previous total four-minute allowance beyond the Kitchen.
  deadline += 240_000;
  await page.keyboard.down('Shift');
  try {
    await expect('fast_forward=4', roomStart, Date.now() + 20_000);
    for (let i = 3; i < rooms.length; i++) {
      if (i > 3) roomStart = await expect('room=' + rooms[i], roomStart);
      // Wait for a fresh simulation sample, then check the composited
      // picture before the next door. Keep every sample for parity below.
      await expect('enemies=' + i + '-120-', roomStart);
      await sound('playing');
      roomFrame = await capture(rooms[i].toLowerCase(), roomFrame);
      assert(!markers.slice(roomStart).some(m => /FLATSPELL (room=|won\b)/.test(m)),
        'Passed ' + rooms[i] + ' before its screenshot');
    }
    await expect('won', roomStart);
  } finally {
    await page.keyboard.up('Shift');
  }
  assert.deepEqual(replayOrder, []);
  replayOrder = undefined;
  const expected = (await readFile(join(logs, 'encounter-replay.txt'), 'utf8')).trim().split(/\r?\n/);
  const actual = markers.slice(replay).flatMap(m => m.match(/FLATSPELL enemies=([0-9a-f-]+)/)?.slice(1) || []);
  assert.deepEqual(actual, expected, 'Browser encounter sequence differs from simulation');
  log('WebGL matched all ' + actual.length + ' enemy state samples');
  await capture('won');
  assert(!markers.slice(replay).some(m => /FLATSPELL (talk|intro)=/.test(m)), 'Story interrupted replay');
  const cues = (await readEffects()).slice(baseline);
  const counts = {};
  for (const shot of cues) counts[shot.cue] = (counts[shot.cue] ?? 0) + 1;
  log('Replay effects ' + JSON.stringify(counts));
  for (const cue of ['BunnyAlert','MothAlert','WispAlert','Drip','Pour']) {
    assert(cues.some(e => e.cue === cue && e.renderRms > .0001), 'No rendered warning for ' + cue);
  }
  assert.equal(counts.Star, 30, 'Expected three stars in each of the ten rooms');
  assert.equal(counts.Unlock, rooms.length);
  assert.equal(counts.Swap, rooms.length);
  assert.equal(counts.Buddy, 1);
  // The only join chirp may play entirely during the Lounge screenshot.
  const buddy = cues.find(e => e.cue === 'Buddy');
  log('Buddy join ' + JSON.stringify(buddy));
  assert(buddy.renderRms > .0001, 'No audio signal for Buddy');
  for (const cue of ['Star','Unlock','Jump','Swap','Die','Missile','Slam','Nug','Spring']) {
    assert(cues.some(e => e.cue === cue && e.rms > .0001), 'No audio signal for ' + cue);
  }
  assert.equal((await readMusic()).starts, 1, 'Replay restarted the score');
  assert.equal(await current(), checkpoint, 'Replay overwrote the campaign');
  // A restored run can enter play and hit a spill in a single display
  // frame. Slow this one page load so at least one fixed tick is due.
  const lastStep = await readFile(join(logs, 'last-step.json'), 'utf8');
  const restoredAt = markers.length;
  await page.evaluate(raw => localStorage.setItem('flatspell.save', raw), lastStep);
  await page.addInitScript(raw => {
    if (localStorage.getItem('flatspell.save') !== raw) return;
    const frame = requestAnimationFrame.bind(window);
    window.requestAnimationFrame = cb => frame(() => setTimeout(() => cb(performance.now()), 60));
  }, lastStep);
  await page.reload({waitUntil:'domcontentloaded'});
  await expect('ready', restoredAt, Date.now() + 40_000);
  await canvas.focus();
  await page.keyboard.press('Shift');
  await page.evaluate(() => window.armShortCues());
  await press('Enter', 'dead');
  await page.waitForFunction(() => window.readEffects().some(e => e.cue === 'Hurt' && e.ended && e.renderRms > .0001),
    null, {timeout: 10_000});
  const lastHit = (await readEffects()).filter(e => e.cue === 'Hurt');
  assert.equal(lastHit.length, 1);
  assert(lastHit[0].renderRms > .0001, 'Last hit was silent');
  log('Final hit after Continue ' + JSON.stringify(lastHit[0]));
  async function playKeys(motion,steps,label) {
    let held = '', previous;
    try {
      for (const [ticks,keys,name] of steps) {
        for (const key of held) if (!keys.includes(key)) await page.keyboard.up('Key'+key);
        for (const key of keys) if (!held.includes(key)) await page.keyboard.down('Key'+key);
        held = keys;
        await frames();
        for (let left=ticks;left>0;left-=8) {
          await motion.evaluate((c,n)=>c.advance(n),Math.min(left,8));
          await frames();
        }
        const frame = await capture(label+'-'+name,previous,.025);
        if (label.startsWith('climb-')) previous = frame;
      }
    } finally {
      for (const key of held) await page.keyboard.up('Key'+key);
    }
  }

  // Repeat the native checkpoint and key sequence on the public client.
  // The display keeps updating while simulated time advances in small steps.
  // This makes the captures reproducible even on a software WebGL renderer.
  const [startLow, steps] = JSON.parse(await readFile(join(logs,'sneak-route.json'),'utf8'));
  const firstLow = markers.length;
  await page.evaluate(raw => localStorage.setItem('flatspell.save',raw), startLow);
  await page.reload({waitUntil:'domcontentloaded'});
  await expect('ready',firstLow,Date.now()+40_000);
  await canvas.focus();
  // Freeze while still on the title screen. Otherwise one or two idle
  // updates can move the camera between Continue and the first low step.
  const motion = await freezeTime();
  try {
    await frames();
    await press('Enter','playing=Bedroom practice=false');
    await playKeys(motion,steps,'sneak');
    await press('KeyP','paused=true');
    const {player,active,tuning,tick} = JSON.parse(await current()).state;
    const elapsed = steps.reduce((sum,[ticks])=>sum+ticks,0);
    assert.equal(tick,JSON.parse(startLow).state.tick+elapsed,'Unexpected idle ticks during the crouch route');
    const bedroom = JSON.parse(await readFile(new URL('../levels/bedroom.json',import.meta.url)));
    const arc = bedroom.hazards.find(h=>h.kind==='arc');
    assert.equal(active,1);
    assert.equal(player.hp,tuning.max_hp);
    assert(player.crouching && !player.slide_ticks && player.x>arc.x+arc.w+7);
    const poses = markers.slice(firstLow).flatMap(line=>
      line.match(/FLATSPELL sneak=((?:true|false) lead=\d+)/)?.slice(1) ?? []);
    assert.deepEqual(poses,['true lead=0','false lead=0','true lead=1']);
    log('Sneak crossed the Bedroom arc at full health. Final x='+player.x+' on tick '+tick);
  } finally {
    await motion.evaluate(c=>c.restore());
    await motion.dispose();
  }
  // Resume an input-only F8 save on the same cushion as the desktop
  // test. Feed W, D and Q at the same fixed ticks at both resolutions.
  const [perch, ascent] = JSON.parse(await readFile(join(logs,'climb-route.json'),'utf8'));
  for (const [view,width,height] of [['small',480,270],['large',1920,1080]]) {
    const begin = markers.length;
    await page.setViewportSize({width,height});
    await page.evaluate(raw => localStorage.setItem('flatspell.save',raw), perch);
    await page.reload({waitUntil:'domcontentloaded'});
    await expect('ready',begin,Date.now()+40_000);
    await canvas.focus();
    const clock = await freezeTime();
    try {
      await frames();
      await press('Enter','playing=Lounge practice=false');
      await playKeys(clock,ascent,'climb-'+view);
      assert.deepEqual(await canvas.evaluate(c=>[c.width,c.height]),[width,height]);
      await press('KeyP','paused=true');
      const {state} = JSON.parse(await current());
      const initial = JSON.parse(perch).state;
      assert.equal(state.tick,initial.tick+ascent.reduce((n,[ticks])=>n+ticks,0));
      assert.equal(state.active,1);
      assert.equal(state.player.hp,state.tuning.max_hp);
      assert(state.buddy && state.player.y<280 && state.player.y>=200);
      assert.equal(state.opened.length,initial.opened.length+1);
      assert.equal(state.opened.at(-1).y,333);
      log('Climbed, swapped, opened flag chest and descended at '+width+'×'+height);
    } finally {
      await clock.evaluate(c=>c.restore());
      await clock.dispose();
    }
  }
  // Both former final doors now lead to a new room. The title must not
  // rewrite the old file, and Continue must keep the party and its score.
  for (const [fixture, next, nugs] of [
    ['kitchen-0.1.16', 3, 505],
    ['balcony-0.1.17', 5, 799],
  ]) {
    const cleared = (await readFile(new URL('../tests/fixtures/' + fixture + '.json', import.meta.url), 'utf8')).trimEnd();
    const start = markers.length;
    const recovery = await backup();
    await page.evaluate(raw => localStorage.setItem('flatspell.save', raw), cleared);
    await page.reload({waitUntil:'domcontentloaded'});
    await expect('ready', start, Date.now()+40_000);
    await canvas.focus();
    if (next === 3) await checkTitleFooter(1920); // Bathroom, longest physical room name.
    assert.equal(await current(), cleared);
    await press('Enter', 'playing=' + rooms[next] + ' practice=false active=Iulia');
    await press('KeyP', 'paused=true');
    const {state} = JSON.parse(await current());
    assert.deepEqual([state.room, state.status, state.active, state.buddy, state.nugs],
      [next, 'playing', 1, true, nugs]);
    assert.equal(await backup(), recovery);
    log('Continued ' + fixture + ' in ' + rooms[next] + ' with Iulia, Buddy and ' + nugs + ' nugs.');
  }
  // Go directly from an old campaign to New game, before any autosave
  // has a chance to rewrite the primary file in the expanded layout.
  const previousFile = (await readFile(new URL('../tests/fixtures/lounge-0.1.15.json',import.meta.url),'utf8')).trimEnd();
  const migrated = markers.length;
  await page.evaluate(raw=>localStorage.setItem('flatspell.save',raw),previousFile);
  await page.reload({waitUntil:'domcontentloaded'});
  await expect('ready',migrated,Date.now()+40_000);
  await canvas.focus();
  await click(365,186,'menu=Confirm(Start)');
  assert.equal(await current(),previousFile);
  await click(302,98,beat(1));
  assert.equal(await backup(),previousFile,'Replacing an older run must preserve its original bytes');
  assert.equal(JSON.parse(await current()).state.tick,0);
  log('New campaign preserved a v0.1.15 Lounge save before any autosave.');
  await page.evaluate(([raw,backup])=>{
    localStorage.setItem('flatspell.save',raw);
    localStorage.setItem('flatspell.save.backup',backup);
  },[checkpoint,restored]);
  // A fresh, compact title has Continue and both recovery slots occupied.
  const small = markers.length;
  await page.addInitScript(() => {
    for (const name of ['AudioContext', 'webkitAudioContext']) {
      Object.defineProperty(window, name, { value: undefined, configurable: true });
    }
  });
  await page.setViewportSize({width:480,height:270});
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.reload({waitUntil:'domcontentloaded'});
  await expect('ready', small, Date.now() + 30_000);
  await canvas.focus();
  async function compact(name) {
    await frames();
    const frame = measure(await canvas.screenshot({path:join(logs, 'web-' + name + '-small.png')}));
    assert.equal(frame.width, 480);
    assert.equal(frame.height, 270);
    assert(frame.colours > 45, 'Missing small ' + name + ' frame');
    return frame.data;
  }
  await checkTitleFooter(480);
  await click(397,13,label(history.length));
  await compact('notes');
  await press('Escape','menu=Title');
  assert.equal(await current(),checkpoint,'Release notes changed the campaign');
  assert.equal(await backup(),restored,'Release notes changed the backup');
  const preview = markers.length;
  await click(104, 35, beat(1, true, true));
  const still = await compact('intro');
  await frames();
  assert(measure(await canvas.screenshot(), still, picture).changed < .001,
    'Reduced-motion preview kept animating');
  // The first toggle turns off the browser's reduced-motion default.
  await press('KeyR', 'intro_still=false');
  await press('KeyR', 'intro_still=true');
  // The first Next resumes on the same line. The second advances once.
  await click(178, 18, 'intro_paused=true');
  await click(398, 18, 'intro_paused=false');
  await click(398, 18, beat(2, true, true));
  assert.equal(markers.slice(preview).filter(m => m.includes('FLATSPELL intro=')).length, 2);
  const skipped = await press('Escape', 'intro_end=title');
  await expect('menu=Title', skipped, Date.now() + 20_000);
  assert(!markers.slice(preview).some(m => /FLATSPELL (playing=|attack\b|jump\b|upcast\b)/.test(m)),
    'Watch intro entered gameplay');
  assert.equal(await current(), checkpoint, 'Watching the intro changed the campaign');
  assert.equal(await backup(), restored, 'Watching the intro changed the backup');
  await click(365, 216, 'playing=Bedroom practice=false');
  await press('KeyP', 'paused=true');
  assert.equal((await readMusic()).starts, 0, 'Audio fallback failed');
  if (error) throw error;
}

let browser;
let page;
const transcript = [];
const log = line => transcript.push(`${new Date().toISOString()} ${line}`);
try {
  if (process.env.FLATSPELL_TEST_ORIGIN) {
    assert.match(process.env.FLATSPELL_TEST_ORIGIN, /^http:\/\/127\.0\.0\.1:\d+$/);
  } else {
    server.listen(0, '127.0.0.1');
    await once(server, 'listening');
  }
  // Match the Chromium display scale to the Playwright context. Winit reads
  // the physical ResizeObserver box, which context emulation alone leaves at 1×.
  for (const dpr of [1, 2]) {
    browser = await chromium.launch({
      ...(process.env.CHROME_BIN ? { executablePath: process.env.CHROME_BIN } : { channel: 'chrome' }),
      headless: true,
      args: [
        '--enable-webgl', '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader',
        '--disable-background-networking', '--no-proxy-server', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1',
        '--force-device-scale-factor=' + dpr,
      ],
    });
    page = await browser.newPage({
      viewport: dpr === 1 ? { width: 1200, height: 675 } : { width: 960, height: 540 },
      deviceScaleFactor: dpr, serviceWorkers: 'block', reducedMotion: 'no-preference',
    });
    await exercise(page, log, dpr === 2);
    await browser.close();
    browser = page = undefined;
  }
  console.log('Chrome passed WebGL 2, HiDPI Lite, directional melee, recharge, loop and audio controls, intro, dialogue, release notes at both sizes, menus, room switching, reload, backup, transfers, controls and ' + rooms.length + '-room replay. See logs/web-*.png');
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
  if (server.listening) server.close();
  await writeFile(join(logs, 'web-test.log'), transcript.join('\n') + '\n');
}
