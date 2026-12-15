import assert from 'node:assert/strict';
import { atlas } from './layout.mjs';
import { fileURLToPath } from 'node:url';

// Use the book's existing reduced-motion page on both file: and loopback.
export async function checkStudies(page) {
  const actor = page.locator('#actor');
  const original = await actor.inputValue();
  await page.locator('#jump a[href="#studies"]').click();
  const section = page.locator('#studies');
  const row = section.locator('#study-lineup');
  const button = name => section.getByRole('button',{name,exact:true});
  const frame = section.locator('#study-frame');
  const play = section.locator('#study-play');
  const select = async name => {
    await button(name).click();
    assert.equal(await button(name).getAttribute('aria-pressed'),'true');
  };
  const actions = id => (id==='buddy'?['peek','zoom']:['idle','run'])
    .map(name=>atlas.actors.find(a=>a.id===(id==='buddy'?'brush-buddy':id))
      .clips.find(c=>c.name===name).ticks);
  const size = id => actions(id).flat().length;
  const position = async (move,step) => {
    const start = actions('richie')[move].slice(0,step).reduce((a,b)=>a+b,0);
    const values = await row.locator('img').evaluateAll(images =>
      images.map(image => [image.dataset.cast,parseFloat(getComputedStyle(image).objectPosition)]));
    for (const [id,value] of values) {
      const ticks=actions(id)[move];
      let at=start % ticks.reduce((a,b)=>a+b);
      const frame=ticks.findIndex(hold=>(at-=hold)<0);
      const index=(move?actions(id)[0].length:0)+frame;
      assert(Math.abs(value-100*index/(size(id)-1)) < .001,id+' phase at tick '+start);
    }
  };
  const geometry = async actual => {
    const [lead, buddy, partner, ...rest] = await row.locator('img').evaluateAll(images =>
      images.map(image => {
        const {width,height,top} = image.getBoundingClientRect();
        return {width,height,floor:top + height*46/48};
      }));
    assert(actual ? lead.width === 42 : lead.width > 80);
    assert(Math.abs(buddy.width - (actual?39:lead.width*.52)) < .1);
    assert.equal(lead.width,partner.width);
    for (const image of [lead,buddy,partner,...rest]) {
      assert.equal(image.width,image.height);
      assert(Math.abs(image.floor - lead.floor) < .1, 'Different study baselines');
    }
  };

  assert.deepEqual(await row.locator('h3').allTextContents(),['Pair 01','Pair 02','Pair 03','Pair 04','Pair 05']);
  for (const who of ['richie','iulia','buddy']) {
    const distinct = await row.locator('img[data-cast="'+who+'"]').evaluateAll(images =>
      new Set(images.map(image => image.src)).size);
    assert.equal(distinct,who === 'buddy' ? 1 : 5,who+' strip count');
  }
  const notes = row.locator('.study-note');
  assert.equal(await notes.count(),10);
  for (const id of ['richie','iulia']) {
    assert.equal(await row.locator('.study-note[data-lead="'+id+'"][data-picked]').count(),1);
  }
  assert(await notes.evaluateAll(items => items.every(n =>
    n.querySelector('strong').textContent.trim() && n.querySelector('p').textContent.trim())));
  assert.equal(await play.innerText(),'Play','Reduced motion should start paused');
  assert.equal(await button('Idle').getAttribute('aria-pressed'),'true');
  const idle = Number((await frame.innerText()).split('/')[1]);
  await select('Run');
  const run = Number((await frame.innerText()).split('/')[1]);
  assert.equal(idle + run,size('richie'));
  assert(idle > 1 && run > 1);
  const strips = await row.locator('img').evaluateAll(async images => {
    await Promise.all(images.map(image => image.decode()));
    return images.map(i => [i.dataset.cast,i.naturalWidth,i.naturalHeight,i.src.startsWith('data:image/png;base64,')]);
  });
  assert.equal(strips.length,15);
  for(const [id,...dims] of strips) assert.deepEqual(dims,[144*size(id),144,true]);
  await geometry(false);
  await position(1,0);
  await button('Previous study frame').press('Enter');
  await position(1,run-1);
  await button('Next study frame').click();
  await position(1,0);
  await page.mouse.move(0,0);
  await section.screenshot({path:fileURLToPath(new URL('../../logs/web-gallery-studies.png',import.meta.url))});

  await select('42 px');
  await geometry(true);
  await select('Silhouette');
  assert(await row.locator('img').evaluateAll(images =>
    images.every(i => getComputedStyle(i).filter.includes('brightness(0)'))));
  await select('Bedroom');
  const backdrop = () => row.locator('.study-set').first().evaluate(el => getComputedStyle(el,'::before').backgroundImage);
  assert.match(await backdrop(),/bedroom\.png/);
  await play.press('Enter');
  await page.waitForFunction(() => !document.querySelector('#study-frame').textContent.startsWith('1 /'));
  await play.click();
  assert.equal(await play.innerText(),'Play');
  await select('Idle');
  await position(0,0);
  await select('Dark');
  assert.doesNotMatch(await backdrop(),/bedroom\.png/);
  await select('Colour');
  await select('Enlarged');

  const viewport = page.viewportSize();
  try {
    await page.setViewportSize({width:375,height:812});
    await row.locator('article').last().scrollIntoViewIfNeeded();
    assert(await row.evaluate(el => el.scrollLeft > 0 && document.body.scrollWidth <= innerWidth),
      'The study row should scroll inside the mobile page');
    await geometry(false);
  } finally {
    await page.setViewportSize(viewport);
  }
  await section.locator('a[href="#jump"]').click();
  assert.equal(await actor.inputValue(),original,'Study controls changed the main preview');
}
