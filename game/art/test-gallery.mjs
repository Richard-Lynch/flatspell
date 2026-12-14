// Use file:// so this exercises exactly the offline export that artists open.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';

const url = new URL('../../data/art/index.html', import.meta.url);
const atlas = JSON.parse(await readFile(new URL('atlas.json',url)));
const browser = await chromium.launch({
  ...(process.env.CHROME_BIN ? { executablePath: process.env.CHROME_BIN } : { channel: 'chrome' }),
  headless:true,
});
try {
  const page = await browser.newPage({viewport:{width:1120,height:790}, reducedMotion:'reduce',offline:true});
  const errors = [];
  page.on('pageerror', err => errors.push(err.message));
  page.on('requestfailed', req => errors.push(req.url()));
  await page.goto(url.href);
  const pose = page.locator('#pose');
  const name = () => pose.getAttribute('alt');
  assert.equal(await name(), 'richie-run-1');
  await page.screenshot({path:fileURLToPath(new URL('../../logs/gallery.png',import.meta.url))});
  await page.locator('#prev').click();
  assert.equal(await name(), 'richie-run-16');
  await page.locator('#next').click();
  assert.equal(await name(), 'richie-run-1');
  await page.locator('#flip').check();
  assert.equal(await pose.evaluate(img => img.style.transform), 'scaleX(-1)');
  await page.locator('#play').click();
  await page.waitForFunction(() => document.querySelector('#pose').alt !== 'richie-run-1');
  await page.locator('#play').click();
  // The same page can run in slow motion or at full game speed. Supply a
  // controlled display clock so variable CI framerates cannot mask drift.
  const clock = await browser.newPage({reducedMotion:'no-preference',offline:true});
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
  const sets=atlas.actors.flatMap(a=>a.clips.map(c=>({actor:a.id,action:c.name,count:c.frames.length,total:c.ticks.reduce((a,b)=>a+b,0),looping:c.looping})));
  for (const {actor,action,count,total,looping} of sets) {
    await page.selectOption('#actor',actor);
    await page.locator('#actions button').filter({hasText: new RegExp('^'+action+'$','i')}).click();
    const frames = page.locator('#strip button');
    assert.equal(await frames.count(),count);
    assert.equal(await page.locator('#length').textContent(),total+' ticks · '+(total/atlas.tick_hz).toFixed(2)+' s');
    assert.equal(await page.locator('#rest').isHidden(),looping);
    assert.equal(await page.isDisabled('#play'),count === 1);
    await frames.last().click();
    assert.equal(await name(), `${actor.toLowerCase()}-${action}-${count}`);
    await page.evaluate(async () => Promise.all([...document.images].map(img => img.decode())));
  }
  await page.goto(url.href+'#brush-buddy/cheer');
  await page.waitForFunction(() => document.querySelector('#pose').alt === 'brush-buddy-cheer-1');
  await page.screenshot({path:fileURLToPath(new URL('../../logs/gallery-buddy.png',import.meta.url))});
  assert.equal(await page.locator('#tiles a').count(), atlas.props.length);
  assert.equal(await page.locator('#scenes img').count(), atlas.scenes.length);
  await page.setViewportSize({width:375,height:812});
  assert(await page.evaluate(() => document.body.scrollWidth <= window.innerWidth), 'Mobile overflow');
  assert.deepEqual(errors,[]);
  console.log(`Offline viewer passed all ${sets.length} animations, controls, room and prop previews.`);
} finally {
  await browser.close();
}
