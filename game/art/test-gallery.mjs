// Test the same art book offline and on an isolated loopback release.
import assert from 'node:assert/strict';
import { checkStudies } from './test-studies.mjs';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { checkFavicon } from './check-favicon.mjs';
import { chromium } from 'playwright-core';

const origin = process.env.FLATSPELL_TEST_ORIGIN;
if (origin) assert.match(origin, /^http:\/\/127\.0\.0\.1:\d+$/);
const url = origin ? new URL('/art/', origin) : new URL('../../data/art/index.html', import.meta.url);
const manifest = new URL('atlas.json',url);
const atlas = origin ? await (await fetch(manifest, {redirect:'error'})).json() : JSON.parse(await readFile(manifest));
// Match the decoded crop and its physical display size, including on HiDPI monitors.
async function checkPixels(section, [w,h], [u,v]) {
  const displayed = await section.locator('.window img').evaluate(async image => {
    await image.decode();
    const {width,height} = image.getBoundingClientRect();
    return [image.naturalWidth, image.naturalHeight,
      Math.round(width * devicePixelRatio), Math.round(height * devicePixelRatio)];
  });
  assert.deepEqual(displayed,[w,h,w,h]);
  assert.equal(await section.locator('.pixels').getAttribute('aria-pressed'),'true');
  assert.equal(await section.locator('.measure').textContent(),
    `${w} × ${h} px · ${u} × ${v} units · ${Number((w/u).toFixed(2))}×`);
}
const crops = new Map(atlas.sheets.flatMap(sheet => sheet.frames.map(({name,rect}) =>
  [name,[rect.slice(2),sheet.logical]])));
const browser = await chromium.launch({
  ...(process.env.CHROME_BIN ? { executablePath: process.env.CHROME_BIN } : { channel: 'chrome' }),
  headless:true,
});
try {
  const errors = [];
  async function openPage(options) {
    const tab = await browser.newPage({...options, offline:!origin, serviceWorkers:'block'});
    tab.on('pageerror', err => errors.push(err.message));
    tab.on('requestfailed', req => {
      // Scrubbing the animation can cancel an in-flight frame.
      if (req.failure()?.errorText !== 'net::ERR_ABORTED') errors.push(req.url());
    });
    tab.on('response', res => { if (!res.ok()) errors.push(res.url()); });
    if (origin) await tab.route('**/*', route => {
      const target = new URL(route.request().url());
      if (target.origin === origin) return route.continue();
      errors.push('Outside the local service ' + target.origin);
      return route.abort('blockedbyclient');
    });
    return tab;
  }
  const page = await openPage({viewport:{width:1120,height:790}, reducedMotion:'reduce'});
  const loaded = await page.goto(url.href);
  if (origin) {
    assert.equal(page.url(),url.href);
    assert.match(process.env.FLATSPELL_TEST_COMMIT ?? '', /^[0-9a-f]{40}$/);
    assert.equal(await loaded.headerValue('x-flatspell-commit'), process.env.FLATSPELL_TEST_COMMIT);
  }
  await checkFavicon(page);
  assert.equal(await page.locator('#returnToGame').isVisible(),!!origin);
  const pathFor = async (selector, key) => {
    const href = await page.locator(selector).evaluate(a=>a.href);
    assert.equal(href, new URL(key, url).href);
  };
  const first = atlas.sheets.find(s=>s.frames.some(f=>f.name==='richie-run-1')).file;
  await pathFor('#sheet', first);
  await pathFor('#vector', first.replace(/\.png$/,'.svg'));
  await pathFor('#frame', 'actors/richie-run-1.png');
  await pathFor('a[href="atlas.json"]', 'atlas.json');
  if (origin) {
    const [frame] = await Promise.all([page.waitForEvent('download'),page.locator('#frame').click()]);
    assert.equal(frame.suggestedFilename(),'richie-run-1.png');
    const reference = await readFile(new URL('../../data/art/actors/richie-run-1.png',import.meta.url));
    assert((await readFile(await frame.path())).equals(reference), 'Downloaded frame differs from export');
  }
  const pose = page.locator('#pose');
  const name = () => pose.getAttribute('alt');
  assert.equal(await name(), 'richie-run-1');
  await page.screenshot({path:fileURLToPath(new URL('../../logs/gallery.png',import.meta.url))});
  const stage = page.locator('#stage');
  await stage.getByRole('button',{name:/1:1 pixels/}).click();
  await checkPixels(stage,...crops.get(await name()));
  await page.locator('#prev').click();
  assert.equal(await name(), 'richie-run-16');
  await page.locator('#next').click();
  assert.equal(await name(), 'richie-run-1');
  await page.locator('#flip').check();
  assert.equal(await pose.evaluate(img => img.style.transform), 'scaleX(-1)');
  await page.locator('#flip').uncheck();
  await page.locator('#light').check();
  assert.equal(await page.locator('#stage.light').count(),1);
  await page.locator('#light').uncheck();
  await page.locator('#play').click();
  await page.waitForFunction(() => document.querySelector('#pose').alt !== 'richie-run-1');
  await page.locator('#play').click();
  // The same page can run in slow motion or at full game speed. Supply a
  // controlled display clock so variable CI framerates cannot mask drift.
  const clock = await openPage({reducedMotion:'no-preference'});
  await clock.addInitScript(() => {
    let render, count=0, now=0;
    performance.now = () => now;
    window.requestAnimationFrame = fn => { render=fn; return ++count; };
    window.cancelAnimationFrame = id => { if (id===count) render=null; };
    window.advanceBy = ms => { now+=ms; render(now); return document.querySelector('#pose').alt; };
  });
  await clock.goto(url.href);
  const advanceBy = ms => clock.evaluate(value => window.advanceBy(value),ms);
  assert.equal(await advanceBy(49),'richie-run-1');
  assert.equal(await advanceBy(2),'richie-run-2');
  assert.equal(await advanceBy(748),'richie-run-16');
  assert.equal(await advanceBy(2),'richie-run-1');
  // Sample the middle of every tick through the wrap, avoiding rounded millisecond
  // boundaries. Finish on Richie for the cast timing check below.
  assert.equal(atlas.tick_hz,60);
  for (const actor of ['iulia','richie']) {
    const clip = atlas.actors.find(a=>a.id===actor).clips.find(c=>c.name==='sneak');
    assert(clip?.looping,actor+' needs a looping sneak');
    assert.deepEqual(clip.ticks,Array(16).fill(2));
    const observed = await clock.evaluate(id=>{
      const select = document.querySelector('#actor');
      select.value = id;
      select.dispatchEvent(new Event('change'));
      [...document.querySelectorAll('#actions button')].find(b=>b.textContent==='Sneak').click();
      return Array.from({length:33},(_,i)=>window.advanceBy((i ? 1000 : 500)/60));
    },actor);
    const expected = Array.from({length:16},(_,i)=>actor+'-sneak-'+(i+1));
    assert.deepEqual(clip.frames,expected);
    assert.deepEqual(observed,[...expected.flatMap(name=>[name,name]),expected[0]]);
  }
  await clock.evaluate(() => {
    [...document.querySelectorAll('#actions button')].find(b=>b.textContent==='Cast').click();
  });
  assert.equal(await advanceBy(399),'richie-cast-10');
  assert.equal(await advanceBy(650),'richie-cast-10');
  assert.equal(await advanceBy(2),'richie-cast-1');
  await clock.evaluate(() => {
    document.querySelector('#gap').click();
    const speed=document.querySelector('#speed');
    speed.value=50;
    speed.dispatchEvent(new Event('input'));
  });
  assert.equal(await advanceBy(796),'richie-cast-10');
  assert.equal(await advanceBy(4),'richie-cast-1');
  assert.match(await clock.locator('#length').textContent(),/0.80 s preview/);
  await clock.close();
  await checkStudies(page);
  const effects = atlas.actors.filter(a => a.role === 'effect');
  assert.equal(await page.locator('#actor option').count(),atlas.actors.length);
  assert.equal(await page.locator('#actor optgroup[label="Effects"] option').count(),effects.length);
  const files = new Map(atlas.sheets.flatMap(sheet => sheet.frames.map(frame=>[frame.name,sheet.file])));
  const sets=atlas.actors.flatMap(actor=>actor.clips.map(clip=>({actor:actor.id,...clip})));
  for (const {actor,name:action,frames:poses,ticks,looping} of sets) {
    const count=poses.length;
    const total=ticks.reduce((a,b)=>a+b,0);
    await page.selectOption('#actor',actor);
    await page.locator('#actions button').filter({hasText: new RegExp('^'+action+'$','i')}).click();
    const frames = page.locator('#strip button');
    assert.equal(await frames.count(),count);
    assert.equal(await name(),poses[0]);
    assert.equal(await page.locator('#sheet').getAttribute('href'),files.get(poses[0]));
    assert.equal(await page.locator('#length').textContent(),total+' ticks · '+(total/atlas.tick_hz).toFixed(2)+' s');
    assert.equal(await page.locator('#rest').isHidden(),looping);
    assert.equal(await page.isDisabled('#play'),count === 1);
    await frames.last().click();
    assert.equal(await name(), poses.at(-1));
    await checkPixels(stage,...crops.get(poses.at(-1)));
    assert.equal(await page.locator('#sheet').getAttribute('href'),files.get(poses.at(-1)));
    await page.locator('#strip img').evaluateAll(images => Promise.all(images.map(img => img.decode())));
    if (action === 'sneak') {
      await frames.nth(actor === 'richie' ? 3 : 11).click();
      await pose.evaluate(img=>img.decode());
      await page.mouse.move(0,0);
      const path = fileURLToPath(new URL('../../logs/web-gallery-sneak-'+actor+'.png',import.meta.url));
      await page.locator('#sprites').screenshot({path});
    }
  }
  await stage.locator('.pixels').click();
  assert.equal(await stage.locator('.pixels').getAttribute('aria-pressed'),'false');
  await page.goto(url.href+'#brush-buddy/cheer');
  await page.waitForFunction(() => document.querySelector('#pose').alt === 'brush-buddy-cheer-1');
  await page.screenshot({path:fileURLToPath(new URL('../../logs/gallery-buddy.png',import.meta.url))});
  assert.equal(await page.locator('#tiles a').count(), atlas.props.length);
  const props = page.locator('#propStage');
  await props.locator('.pixels').click();
  await checkPixels(props,...crops.get(atlas.props[0]));
  const lastProp = atlas.props.at(-1);
  await page.getByRole('button',{name:'Preview ' + lastProp,exact:true}).press('Enter');
  assert.equal(await page.locator('#tiles [aria-pressed=true] img').getAttribute('src'),'props/'+lastProp+'.png');
  assert.equal(await page.locator('#propFile').getAttribute('href'),'props/'+lastProp+'.png');
  assert.equal(await page.locator('#propImage').getAttribute('alt'),lastProp);
  await checkPixels(props,...crops.get(lastProp));
  await page.locator('#effectJump').click();
  assert.equal(await name(),effects[0].clips[0].frames[0]);
  await page.locator('#castJump').click();
  assert.equal(await name(),'richie-run-1');
  await page.locator('#jump a[href="#scenes"]').click();
  assert.equal(await page.locator('#scenes article').count(),atlas.scenes.length);
  assert.equal(await page.locator('#scenes .panels img').count(),atlas.panels.flat().length);
  assert.equal(atlas.panels.length,atlas.scenes.length);
  const {stages} = JSON.parse(await readFile(new URL('../stages.json',import.meta.url)));
  assert.deepEqual(stages.flatMap(s=>s.rooms),atlas.scenes);
  const themes = page.locator('#themes button');
  assert.deepEqual(await themes.allTextContents(),['All stages','Stage 1 · After Dark','Stage 2 · Lucid Dream']);
  assert.equal(await themes.first().getAttribute('aria-pressed'),'true');
  const places = stages[0].rooms;
  assert.deepEqual(await page.locator('#roomFilter option').evaluateAll(nodes=>nodes.map(n=>n.value)),['',...places]);
  const cap = s => s[0].toUpperCase()+s.slice(1);
  assert(await page.locator('#scenes img').evaluateAll(
    images => images.every(img => img.loading === 'lazy')), 'Offscreen panoramas should be deferred');
  for (const [i,panels] of atlas.panels.entries()) {
    const room = page.locator('#scenes article').nth(i);
    assert.equal(panels[0],atlas.scenes[i]);
    const group = Math.floor(i/places.length);
    const theme = 'Stage '+(group+1)+' · '+stages[group].name;
    const place = cap(places[i%places.length]);
    const label = group ? place + ' · ' + cap(panels[0]) : place;
    assert.equal(await room.locator('.theme').innerText(),theme);
    assert.equal(await room.locator('.subject').innerText(),label);
    assert.equal(await room.getAttribute('aria-label'),theme+' / '+label);
    await room.locator('.pixels').click();
    const check = async n => {
      const file = panels[n];
      assert.equal(await room.locator('output').textContent(),`${n + 1} / ${panels.length}`);
      assert.equal(await room.locator('.landscape img').getAttribute('src'),file+'.png');
      await checkPixels(room,atlas.panel_size,atlas.panel_logical);
      assert.equal(await room.locator('.png').getAttribute('href'),file+'.png');
      assert.equal(await room.locator('.svg').getAttribute('href'),file+'.svg');
      assert.equal(await room.locator('[aria-pressed=true] img').getAttribute('src'),file+'.png');
    };
    await check(0);
    await room.getByRole('button',{name:'Previous panel'}).click();
    await check(panels.length - 1);
    await room.getByRole('button',{name:'Next panel'}).click();
    await check(0);
    for (const n of panels.keys()) {
      await room.locator('.panels button').nth(n).click();
      await check(n);
    }
    // Decode in groups of five to stay within the browser's image budget.
    await room.locator('.panels img').evaluateAll(images=>Promise.all(images.map(img=>img.decode())));
  }
  await page.evaluate(() => Promise.all([...document.images].filter(img=>!img.closest('#scenes')).map(img=>img.decode())));
  const visible = page.locator('#scenes article:visible');
  await page.selectOption('#roomFilter','bedroom');
  assert.deepEqual(await visible.locator('.subject').allTextContents(),['Bedroom','Bedroom · Clockwork']);
  await themes.nth(2).press('Enter');
  assert.equal(await themes.nth(2).getAttribute('aria-pressed'),'true');
  assert.equal(await visible.locator('.landscape img').getAttribute('src'),'clockwork-5.png');
  assert.equal(await visible.locator('.pixels').getAttribute('aria-pressed'),'true');
  await page.selectOption('#roomFilter','');
  assert.equal(await visible.count(),stages[1].rooms.length);
  await themes.nth(1).click();
  assert.deepEqual(await visible.locator('.subject').allTextContents(),places.map(cap));
  await themes.first().click();
  assert.equal(await visible.count(),atlas.scenes.length);
  await page.setViewportSize({width:375,height:812});
  await page.locator('#effectJump').click();
  await page.selectOption('#actor','fixtures');
  assert.equal(await name(),atlas.actors.find(a=>a.id==='fixtures').clips[0].frames[0]);
  assert(await page.evaluate(() => document.body.scrollWidth <= window.innerWidth), 'Mobile overflow');
  const retina = await openPage({viewport:{width:375,height:812},deviceScaleFactor:2,
    reducedMotion:'reduce'});
  await retina.goto(url.href+'#magic/roll');
  const die = retina.locator('#stage');
  await die.locator('.pixels').click();
  assert.equal(await die.locator('img').getAttribute('alt'),'magic-roll-1');
  await checkPixels(die,...crops.get('magic-roll-1'));
  const bedroom = retina.locator('#scenes article').first();
  await bedroom.locator('.pixels').click();
  await checkPixels(bedroom,atlas.panel_size,atlas.panel_logical);
  assert(await bedroom.locator('.landscape').evaluate(box => box.scrollWidth > box.clientWidth && box.scrollLeft > 0));
  await bedroom.locator('.pixels').click();
  assert(await bedroom.locator('.landscape').evaluate(box => box.scrollWidth === box.clientWidth));
  await retina.getByRole('button',{name:'Stage 2 · Lucid Dream',exact:true}).click();
  await retina.selectOption('#roomFilter','balcony');
  const orbit = retina.locator('#scenes article:visible');
  assert.equal(await orbit.locator('.subject').innerText(),'Balcony · Orbit');
  await orbit.locator('.pixels').click();
  await checkPixels(orbit,atlas.panel_size,atlas.panel_logical);
  assert.equal(await die.locator('img').getAttribute('alt'),'magic-roll-1');
  assert(await retina.evaluate(() => document.body.scrollWidth <= window.innerWidth),'HiDPI overflow');
  await retina.close();
  assert.deepEqual(errors,[]);
  console.log(`${origin ? 'Local HTTP' : 'Offline'} viewer passed ${sets.length} animations, controls, ${atlas.panels.flat().length} room panels and ${atlas.props.length} props.`);
} finally {
  await browser.close();
}
