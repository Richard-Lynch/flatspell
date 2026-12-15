// Drive the same practice actions and F8 route on both clients.
// No visitor-specific simulation state, privileged controls or persistent profile.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';
import { PNG } from 'pngjs';
import { observeAudio } from './check-audio.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const logs = join(root, 'logs', 'visitors');
const revision = process.env.VISITOR_BASELINE === '1' ? 'before' : 'after';
const rooms = ['bedroom', 'lounge', 'kitchen'];
const extraRooms = ['Bathroom', 'Balcony', 'Clockwork', 'Vinyl', 'Kettle', 'Lagoon', 'Orbit'];
const moments = ['idle', 'early', 'late'];
const actions = ['bedroom-scatter', 'bedroom-paused', 'bedroom-gone', 'bedroom-retry', 'kitchen-bob'];
const labels = [...rooms.flatMap(room => moments.map(m => room + '-' + m)), ...actions, 'won'];
const size = { width: 1200, height: 675 };
const raw = (engine, label) => engine + '-' + label + '.png';

function readFrame(path) {
  const frame = PNG.sync.read(readFileSync(path));
  assert.deepEqual([frame.width, frame.height], [size.width, size.height], path);
  const colours = new Set();
  for (let i = 0; i < frame.data.length; i += 4 * 71) colours.add(frame.data.readUInt32BE(i));
  assert(colours.size > 100, 'Blank capture ' + path);
  return frame;
}

// Default to the patch of floor around the loose page, clear of pause UI.
function changes(a, b, left = 219, top = 518, width = 72, height = 72) {
  let count = 0;
  for (let y = top; y < top + height; y++) {
    for (let x = left; x < left + width; x++) {
      const i = (y * a.width + x) * 4;
      if ([0, 1, 2].some(c => Math.abs(a.data[i+c] - b.data[i+c]) > 20)) count++;
    }
  }
  return count;
}

function verify(transcript, build) {
  assert.match(transcript, /FLATSPELL quality=Full /);
  const [practice, replay] = transcript.split('FLATSPELL replay');
  assert.match(replay ?? '', /FLATSPELL room=Bedroom.*FLATSPELL room=Lounge.*FLATSPELL buddy=joined.*FLATSPELL room=Kitchen.*FLATSPELL won/s);
  assert.match(practice, /FLATSPELL playing=Bedroom practice=true.*FLATSPELL paused=true.*FLATSPELL paused=false.*FLATSPELL room=Bedroom.*FLATSPELL playing=Lounge practice=true.*FLATSPELL playing=Kitchen practice=true/s);
  const swings = practice.match(/FLATSPELL melee=Richie direction=Forward recharge=0 reserve=0 tick=61\b/g);
  assert.equal(swings?.length, 2, 'Expected two strikes after 60 idle ticks');
  if (build === 'after') {
    const doors = Array.from(replay.matchAll(/FLATSPELL room=(\w+)/g), match => match[1]);
    assert.deepEqual(doors, ['Bedroom', 'Lounge', 'Kitchen', ...extraRooms]);
  }
  if (build === 'before') {
    assert(!transcript.includes('FLATSPELL visitor='), 'Expected the pre-visitor build');
  } else {
    assert.match(practice, /FLATSPELL visitor=page event=scatter\b/);
    assert.match(practice, /FLATSPELL visitor=duck event=bob\b/);
  }
}

function native(work) {
  const executable = resolve(process.env.VISITOR_EXE || join(root, 'data/target/debug/flatspell'));
  const result = spawnSync(executable, ['--smoke', '--visitors'], {
    cwd: work, encoding: 'utf8', timeout: 330_000,
    env: { ...process.env, FLATSPELL_SAVE_DIR: work, FLATSPELL_QUALITY: 'full', RUST_LOG: 'info,wgpu=error,naga=warn' },
  });
  const transcript = result.stdout + '\n' + result.stderr;
  writeFileSync(join(work, 'native.log'), transcript);
  if (result.error) throw result.error;
  assert.equal(result.status, 0, transcript.slice(-2500));
  assert.match(transcript, /FLATSPELL visitors verified/);
  for (const slot of ['save.json', 'backup.json']) assert(!existsSync(join(work, slot)));
}

async function run(engine) {
  const dest = join(logs, revision);
  mkdirSync(dest, { recursive: true });
  const work = mkdtempSync(join(dest, '.' + engine + '-'));
  const frames = join(work, 'logs');
  mkdirSync(frames);
  try {
    if (engine === 'native') native(work);
    else await web(work);
    const log = engine + '.log';
    verify(readFileSync(join(work, log), 'utf8'), revision);
    const files = labels.map(name => raw(engine, name));
    const shots = files.map(file => readFrame(join(frames, file)));
    const get = name => shots[labels.indexOf('bedroom-' + name)];
    assert(changes(get('idle'), get('retry')) < 35, 'Retry changed the starting patch of floor');
    if (revision === 'after') {
      // Restrict this comparison to the bottom fold and wax seal. The
      // floating nug nearby moves between the idle and empty-floor shots.
      const seal = (a, b) => changes(get(a), get(b), 252, 569, 23, 14);
      assert(seal('idle', 'gone') > 100, 'Missing visible page removal');
      assert(seal('idle', 'retry') < 10, 'Missing seal on retry');
      assert(seal('gone', 'retry') > 100, 'Page did not return on retry');
    }
    for (const file of files) renameSync(join(frames, file), join(dest, file));
    renameSync(join(work, log), join(dest, log));
    rmSync(work, { recursive: true });
    console.log(engine, revision, files.length, 'fresh frames and F8 victory in', dest);
  } catch (error) {
    console.error('Incomplete capture kept in', work);
    throw error;
  }
}

// Serve only the three shipped files on an ephemeral loopback port.
// Intercepting the larger Wasm body over the browser protocol stalls
// Chromium before the game can start.
async function web(work) {
  const site = resolve(process.env.VISITOR_SITE || join(root, 'data/site'));
  const files = new Map([
    ['/', ['index.html', 'text/html']],
    ['/flatspell.js', ['flatspell.js', 'text/javascript']],
    ['/flatspell_bg.wasm', ['flatspell_bg.wasm', 'application/wasm']],
  ]);
  const browser = await chromium.launch({
    ...(process.env.CHROME_BIN ? { executablePath: process.env.CHROME_BIN } : { channel: 'chrome' }),
    args: ['--enable-webgl', '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader',
      '--disable-background-networking', '--no-proxy-server', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1',
      '--force-device-scale-factor=1'],
  });
  const server = createServer(async (req, res) => {
    const file = files.get(new URL(req.url, 'http://127.0.0.1').pathname);
    if (!file || req.method !== 'GET') return res.writeHead(404).end();
    try {
      const body = await readFile(join(site, file[0]));
      res.writeHead(200, { 'Content-Type': file[1] });
      res.end(body);
    } catch {
      res.writeHead(404).end();
    }
  });
  const timeout = setTimeout(() => browser.close(), 360_000);
  const lines = [];
  try {
    await new Promise((done, reject) => server.once('error', reject).listen(0, '127.0.0.1', done));
    const origin = 'http://127.0.0.1:' + server.address().port;
    const page = await browser.newPage({ viewport: size, deviceScaleFactor: 1, serviceWorkers: 'block' });
    const { readEffects } = await observeAudio(page, line => lines.push(line));
    let failure;
    page.on('console', msg => lines.push(msg.text()));
    page.on('pageerror', error => { failure ??= error; });
    page.on('crash', () => { failure ??= Error('Chrome crashed'); });
    await page.routeWebSocket('**/*', socket => socket.close());
    await page.route('**/*', route => {
      const url = new URL(route.request().url());
      const file = files.get(url.pathname);
      if (url.origin !== origin || !file) return route.abort('blockedbyclient');
      return route.continue();
    });
    async function expect(marker, since = 0, ms = 12_000) {
      const end = Date.now() + ms;
      while (Date.now() < end) {
        if (failure) throw failure;
        if (lines.slice(since).some(line => line.includes('FLATSPELL ' + marker))) return;
        await delay(20);
      }
      throw Error('Missing marker ' + marker + '\n' + lines.slice(-12).join('\n'));
    }
    // Include boot time in the stepped test clock. The pause button's
    // gems otherwise pick up a different phase from title-screen loading.
    await page.addInitScript(() => {
      const start = performance.now();
      performance.now = () => start;
    });
    await page.goto(origin + '/?quality=full', { waitUntil: 'domcontentloaded', timeout: 60_000 });
    await expect('ready', 0, 60_000);
    await page.locator('#notice').waitFor({ state: 'detached' });
    const canvas = page.locator('canvas#game');
    const buffer = await canvas.evaluate(node => {
      const gl = node.getContext('webgl2');
      return gl && !gl.isContextLost() && [gl.drawingBufferWidth, gl.drawingBufferHeight];
    });
    assert.deepEqual(buffer, [size.width, size.height]);

    // Hold this disposable page's clock between screenshots. Each step is
    // below Bevy's 250 ms cap. Two animation frames allow Winit to consume
    // the elapsed time and draw, even with software WebGL. Closing the page
    // discards the clock without ever moving simulation time backwards.
    const clock = await page.evaluateHandle(() => {
      let now = performance.now();
      performance.now = () => now;
      return async ticks => {
        do {
          const step = Math.min(12, ticks);
          now += step * 16.666667;
          ticks -= step;
          await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        } while (ticks > 0);
      };
    });
    const advance = ticks => clock.evaluate((step, n) => step(n), ticks);
    async function shot(label) {
      await advance(0);
      if (failure) throw failure;
      return page.screenshot({ path: join(work, 'logs', raw('web', label)), timeout: 15_000 });
    }
    async function click(x, y, marker) {
      const start = lines.length;
      await page.mouse.move(x * 2.5, (270 - y) * 2.5);
      await page.mouse.down();
      try { await expect(marker, start); } finally { await page.mouse.up(); }
    }
    async function key(code, marker) {
      const start = lines.length;
      await page.keyboard.down(code);
      try { await expect(marker, start); } finally { await page.keyboard.up(code); }
    }
    async function practice(index) {
      if (index === 0) {
        await click(365, 171, 'menu=Rooms');
      } else {
        await key('KeyP', 'paused=true');
        await click(240, 117, 'menu=Rooms');
      }
      await click([97, 240, 383][index], revision === 'before' ? 134 : 166,
        'playing=' + ['Bedroom', 'Lounge', 'Kitchen'][index]);
      await advance(60);
      await shot(rooms[index] + '-idle');
    }
    async function swing(label) {
      const since = lines.length;
      await page.keyboard.press('KeyJ');
      await advance(0);
      await advance(8);
      await expect('melee=Richie direction=Forward', since);
      await shot(label);
      if (revision === 'after') {
        const cue = label === 'kitchen-bob' ? 'Squeak' : 'Flutter';
        const end = Date.now() + 5000;
        let voices;
        do {
          await delay(40);
          voices = (await readEffects()).filter(s => s.cue === cue);
        } while (!voices.some(s => s.ended && s.renderRms > .0001) && Date.now() < end);
        assert.equal(voices.length, 1, cue + ' must sound once per contact');
        assert(voices[0].ended && voices[0].renderRms > .0001, 'Silent or interrupted ' + cue);
        lines.push('Visitor audio ' + JSON.stringify(voices[0]));
      }
    }

    await advance(0);
    await practice(0);
    if (revision === 'after') await page.evaluate(() => window.armShortCues());
    await swing('bedroom-scatter');
    await key('KeyP', 'paused=true');
    const paused = PNG.sync.read(await shot('bedroom-paused'));
    await advance(32);
    assert(changes(paused, PNG.sync.read(await page.screenshot())) < 35, 'Floor moved during pause');
    await key('KeyP', 'paused=false');
    await advance(48);
    await shot('bedroom-gone');
    await key('KeyR', 'room=Bedroom');
    await advance(60);
    await shot('bedroom-retry');
    await practice(1);
    await practice(2);
    await swing('kitchen-bob');

    // Absolute ticks since F8, matching game/src/smoke/visitors.rs.
    const replay = lines.length;
    await key('F8', 'replay');
    let elapsed = 0;
    for (const [room, early, late] of [
      ['Bedroom', 600, 1380], ['Lounge', 2580, 3360], ['Kitchen', 4560, 5340],
    ]) {
      for (const [name, at] of [['early', early], ['late', late]]) {
        await advance(at - elapsed);
        elapsed = at;
        const actual = lines.slice(replay).join('\n').match(/FLATSPELL room=\w+/g)?.at(-1);
        assert.equal(actual, 'FLATSPELL room=' + room, 'Unexpected room at F8 tick ' + elapsed);
        await shot(room.toLowerCase() + '-' + name);
      }
    }
    await advance(6060 - elapsed);
    if (revision === 'after') {
      // The baseline ends in Kitchen. Only after the matched captures
      // use the demo shortcut for the rest of the current campaign.
      await page.keyboard.down('Shift');
      try {
        await expect('fast_forward=4', replay);
        for (let n = 0; n < extraRooms.length * 2700; n += 4 * 120) {
          if (lines.slice(replay).some(line => line.includes('FLATSPELL won'))) break;
          await advance(120);
        }
      } finally {
        await page.keyboard.up('Shift');
      }
    }
    await expect('won', replay);
    await shot('won');
    assert(await page.evaluate(() => !localStorage.getItem('flatspell.save')
      && !localStorage.getItem('flatspell.save.backup')), 'Practice or F8 wrote a campaign save');
    if (failure) throw failure;
  } finally {
    clearTimeout(timeout);
    server.close();
    await browser.close();
    writeFileSync(join(work, 'web.log'), lines.join('\n') + '\n');
  }
}

// Assemble unscaled crops. Each input is a real camera capture, never
// re-rendered from the visitor definitions or approximated by the generator.
function sheet(name, rows, width, height) {
  const gap = 5;
  const png = new PNG({
    width: (width + gap) * rows[0].length - gap,
    height: (height + gap) * rows.length - gap,
  });
  png.data.fill(255);
  for (const [y, row] of rows.entries()) {
    for (const [x, [frame, left, top]] of row.entries()) {
      PNG.bitblt(frame, png, left, top, width, height, x * (width + gap), y * (height + gap));
    }
  }
  const bytes = [0, 1, 3].map(deflateStrategy =>
    PNG.sync.write(png, {colorType: 2, deflateLevel: 9, deflateStrategy}))
    .sort((a, b) => a.length - b.length)[0];
  assert(bytes.length < 490_000, name + ' needs a smaller crop (' + bytes.length + ')');
  assert(PNG.sync.read(bytes).data.equals(png.data), 'Lossy preview ' + name);
  return ['visitors-' + name + '.png', bytes];
}

function preview() {
  const builds = ['before', 'after'];
  const engines = ['native', 'web'];
  const frames = new Map();
  const outputs = [];
  let reference;
  for (const version of builds) {
    for (const engine of engines) {
      const text = readFileSync(join(logs, version, engine + '.log'), 'utf8');
      verify(text, version);
      if (engine === 'native') {
        const proof = text.match(/FLATSPELL proof=.+/g);
        assert.equal(proof?.length, labels.length);
        // Compare each common shot. Victory is now two rooms later.
        const shared = proof.filter(line=>!line.includes('proof=won '));
        assert.equal(shared.length, labels.length - 1);
        reference ??= shared;
        assert.deepEqual(shared, reference, 'Changed room, tick or camera position');
      }
      for (const label of labels) {
        const name = raw(engine, label);
        frames.set(version + name, readFrame(join(logs, version, name)));
      }
    }
  }
  const frame = (build, engine, label) => frames.get(build + raw(engine, label));
  // Frame the entrance, the first shelf and either the high fireflies
  // or the duck on the floor. Use identical crops on all four clients.
  const origins = {
    bedroom: [[0, 304], [100, 92], [170, 110]],
    lounge:  [[52, 304], [0, 92], [200, 304]],
    kitchen: [[0, 304], [0, 92], [200, 304]],
  };
  const width = 860, height = 308;
  for (const room of rooms) {
    for (const engine of engines) {
      const rows = moments.map((moment, index) => {
        const label = room + '-' + moment;
        const [left, top] = origins[room][index];
        const shots = builds.map(version => frame(version, engine, label));
        // A small local difference is expected. A large change suggests
        // a timing or camera mismatch, especially in the WebGL replay.
        const diff = changes(shots[0], shots[1], left, top, width, height);
        assert(diff > 40 && diff < width * height * 0.05,
          engine + ' ' + label + ' changed ' + diff + ' pixels');
        return shots.map(shot => [shot, left, top]);
      });
      outputs.push(sheet(room + '-' + engine, rows, width, height));
    }
  }
  // Bedroom, Lounge and Kitchen across. Desktop and WebGL down.
  const pair = name => engines.map(engine => frame('after', engine, name));
  const contact = engines.map(engine => rooms.map(room =>
    [frame('after', engine, room + '-idle'), room === 'lounge' ? 666 : 32, 452]));
  outputs.push(sheet('contact', contact, 362, 160));

  // Rows follow the page's lifecycle, then the duck. Separate wide crops
  // show the whole pause card and the frozen interaction underneath it.
  const reactions = ['bedroom-idle', 'bedroom-scatter', 'bedroom-gone', 'bedroom-retry',
    'kitchen-idle', 'kitchen-bob'];
  outputs.push(sheet('reactions', reactions.map(name => pair(name).map(f => [f, 45, 452])), 310, 160));
  outputs.push(sheet('paused', pair('bedroom-paused').map(f => [[f, 36, 64]]), 880, 548));
  for (const [file, bytes] of outputs) {
    writeFileSync(join(root, 'docs', file), bytes);
    console.log(file, bytes.length, 'bytes');
  }
}

const command = process.argv[2];
if (command === 'preview') preview();
else {
  assert(['native', 'web'].includes(command));
  await run(command);
}
