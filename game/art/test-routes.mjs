// Exercise the exported file in a clean offline browser, without a local server.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {chromium} from 'playwright-core';

const url = new URL('../../data/routes/index.html',import.meta.url);
const original = JSON.parse(await readFile(new URL('../encounters.json',import.meta.url),'utf8'));
const browser = await chromium.launch({
  ...(process.env.CHROME_BIN ? {executablePath:process.env.CHROME_BIN} : {channel:'chrome'}),
  headless:true, args:['--disable-background-networking','--no-proxy-server'],
});
try {
  const page = await browser.newPage({viewport:{width:1192,height:810},offline:true,serviceWorkers:'block'});
  const errors = [];
  page.on('pageerror',err=>errors.push(err.message));
  page.on('console',msg=>{ if (msg.type() === 'error') errors.push(msg.text()); });
  page.on('request',req=>{ if (req.url() !== url.href && !/^(data|blob):/.test(req.url())) errors.push(req.url()); });
  page.on('requestfailed',req=>errors.push(req.url()));
  const at = id => page.locator('#' + id);
  const click = id => at(id).click();
  const field = (i,key) => page.getByLabel('Point '+i+' '+key,{exact:true});
  async function edit(input,value) {
    await input.fill(String(value));
    await input.press('Enter');
  }
  async function save() {
    const [file] = await Promise.all([page.waitForEvent('download'),click('export')]);
    assert.equal(file.suggestedFilename(),'encounters.json');
    return JSON.parse(await readFile(await file.path(),'utf8'));
  }
  async function upload(data) {
    const [chooser] = await Promise.all([page.waitForEvent('filechooser'),click('import')]);
    await chooser.setFiles({name:'new.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(data))});
  }
  await page.goto(url.href);
  assert.deepEqual(errors,[]);
  assert.deepEqual(await save(),original);
  const {preview,levels} = await at('data').evaluate(node=>{
    const {preview,levels} = JSON.parse(node.textContent);
    return {preview,levels};
  });
  const options = select => at(select).locator('option').evaluateAll(nodes=>nodes.map(n=>n.value));
  const rooms = await options('room');
  const {scenes} = JSON.parse(await readFile(new URL('../assets/atlas.json',import.meta.url),'utf8'));
  const {stages} = JSON.parse(await readFile(new URL('../stages.json',import.meta.url),'utf8'));
  assert.deepEqual(stages.map(s=>s.name),['After Dark','Lucid Dream']);
  assert.deepEqual(stages.map(s=>s.rooms.length),[5,5]);
  assert.deepEqual(stages.flatMap(s=>s.rooms),scenes);
  assert.deepEqual(rooms.map(name=>name.toLowerCase()),scenes);
  const groups = await at('room').locator('optgroup').evaluateAll(nodes=>nodes.map(group=>({
    title:group.label, labels:[...group.children].map(o=>o.label),
  })));
  assert.deepEqual(groups,stages.map(({name,rooms:keys},index)=>({
    title:'Stage '+(index+1)+' · '+name,
    labels:keys.map((key,i)=>index ? rooms[i]+' · '+rooms[scenes.indexOf(key)] : rooms[i]),
  })));
  assert.deepEqual(rooms.slice().sort(),Object.keys(original.rooms).filter(r=>Object.keys(original.rooms[r].paths).length).sort());
  // Include the room floor, regular furniture and both optional climbs.
  async function checkPlatforms({name,platforms,routes=[]}) {
    const id = name.toLowerCase();
    const skin = stages.find(s=>s.rooms.includes(id)).rides?.[id] ?? 'planter';
    const materials = [...platforms,...routes.flatMap(r=>r.platforms)].map(({kind})=>
      kind.planter ? skin : kind === 'spring' ? 'fixtures-cap-1' : kind);
    const floor = {Bathroom:'mosaic',Balcony:'deck',Lagoon:'mosaic',Orbit:'deck'}[name] ?? 'floor';
    const complete = await at('world').evaluate((world,{floor,materials})=>{
      const {images} = JSON.parse(document.querySelector('#data').textContent);
      const shown = new Set([...world.querySelectorAll('image')].map(img=>img.href.baseVal));
      return document.querySelector('#boards image').href.baseVal === images[floor] &&
        materials.every(key=>images[key] && shown.has(images[key]));
    },{floor,materials});
    assert(complete,name+' is missing platform art');

    const moving = platforms.filter(p=>p.kind.planter);
    const guides = at('world').locator('[data-swing]');
    assert.equal(await guides.count(),moving.length);
    assert.equal(await at('travel').isVisible(),moving.length>0);
    for (const [i,{x,y,w,h,kind}] of moving.entries()) {
      const {swing,ticks,offset} = kind.planter;
      const period = 2*ticks;
      const samples = await guides.nth(i).evaluate((guide,positions)=>{
        const slider = document.querySelector('#scrub');
        return positions.map(n=>{
          slider.value = n;
          slider.dispatchEvent(new Event('input'));
          const box = guide.querySelector('rect').getBBox();
          return {tick:slider.valueAsNumber,left:guide.querySelector('image').getBBox().x,
            bounds:[box.x,box.y,box.width,box.height]};
        });
      },[0,Math.floor(ticks/2),(ticks+period-offset)%period,(period-offset)%period,0]);
      for (const {tick,left,bounds} of samples) {
        assert.deepEqual(bounds,[x-swing,-y-h,w+2*swing,h]);
        const u = Math.abs((tick+offset)%period-ticks)/ticks;
        assert(Math.abs(left-(x+swing-2*swing*u*u*(3-2*u)))<.01,'Planter missed its tick');
      }
    }
  }
  // Compare the full reserved rectangles, even for hazards outside the fitted view.
  async function checkZones(room) {
    const hazards = levels.find(l=>l.name===room).hazards.filter(h=>typeof h.kind !== 'string');
    const zones = at('world').locator('[data-zone]');
    assert.equal(await zones.count(),hazards.length);
    for (const [index,{kind,x,y,w,h}] of hazards.entries()) {
      const zone = zones.nth(index);
      const actual = await zone.evaluate(async group=>{
        const bounds = group.querySelector('rect[stroke]').getBBox();
        const fixtures = [...group.querySelectorAll('image')];
        for (const sprite of fixtures) {
          const image = new Image();
          image.src = sprite.href.baseVal;
          await image.decode();
        }
        const marker = group.querySelector('[data-fixture="faucet"],[data-fixture="rail-spark"]').getBBox();
        return {
          type:group.dataset.zone, bounds:[bounds.x,bounds.y,bounds.width,bounds.height],
          fixtures:fixtures.map(f=>f.dataset.fixture).sort(),
          centre:[marker.x+marker.width/2,-marker.y-marker.height/2],
        };
      });
      assert.equal(actual.type,kind.tap ? 'tap' : 'rail');
      assert.deepEqual(actual.bounds,[x,-y-h,kind.tap ? w : w+kind.rail.travel,h]);
      assert.deepEqual(actual.fixtures,kind.tap ? ['cascade','droplet','faucet','splash'] : ['conduit','rail-spark']);
      assert(Math.hypot(actual.centre[0]-x-w/2,actual.centre[1]-y-(kind.tap ? h+21 : h/2)) < .01);
    }
    if (hazards.length) {
      const still = await at('scrub').evaluate(slider=>{
        const snapshot = () => [...document.querySelectorAll('#world [data-zone]')].map(g=>g.outerHTML).join('');
        const before = snapshot();
        slider.value = slider.max;
        slider.dispatchEvent(new Event('input'));
        return before === snapshot();
      });
      assert(still,'Patrol timing changed a reserved zone');
    }
  }
  // Climbs are read-only room geometry. Project their pins back to feet coordinates
  // through the actual SVG transforms, including after panning above the lower view.
  const focus = key => page.locator('[data-focus="'+key+'"]');
  const map = at('map');
  const camera = () => at('world').evaluate(node=>node.getAttribute('transform'));
  let climbs = 0;
  async function checkClimbs({routes=[],height}) {
    assert.equal(await at('climbs').isHidden(),!routes.length);
    const lower = await camera();
    for (const [i,route] of routes.entries()) {
      await at('climb').selectOption({index:i});
      await focus('climb').click();
      const detail = await at('inspect').innerText();
      assert(detail.includes('Rise '+(route.checkpoint.y-route.entry.y)));
      assert(detail.includes('Drop '+(route.checkpoint.y-route.landing.y)));
      assert(detail.includes('Ceiling '+height));
      const group = at('world').locator('[data-climb]').nth(i);
      assert.equal(await group.locator('rect').count(),route.platforms.length);
      assert.equal(await group.locator('[data-sign]').count(),2);
      const pickups = (route.trails ?? []).reduce((total,t)=>total+t.count,route.rewards?.length ?? 0);
      assert.equal(await group.locator('[data-loot]').count(),pickups);
      const pins = await map.evaluate(async (map,index)=>{
        const geometry = map.querySelectorAll('[data-climb]')[index];
        await Promise.all([...geometry.querySelectorAll('image')].map(sprite=>{
          const image = new Image();
          image.src = sprite.href.baseVal;
          return image.decode();
        }));
        const box = map.getBoundingClientRect(), world = map.querySelector('#world').getScreenCTM().inverse();
        return [...map.querySelectorAll('[data-mark]')].map(pin=>{
          const pt = new DOMPoint().matrixTransform(pin.getScreenCTM()).matrixTransform(world);
          const rect = pin.getBoundingClientRect();
          return {key:pin.dataset.mark,x:pt.x,y:-pt.y,visible:rect.left>=box.left && rect.right<=box.right &&
            rect.top>=box.top && rect.bottom<=box.bottom};
        });
      },i);
      assert.deepEqual(pins.map(p=>p.key),['entry','checkpoint','landing']);
      for (const {key,x,y,visible} of pins) {
        assert(visible && Math.hypot(x-route[key].x,y-route[key].y)<.02,route.name+' / '+key);
      }
      if (!climbs++) await page.screenshot({path:fileURLToPath(new URL('../../logs/paths-climb.png',import.meta.url))});
      await focus('checkpoint').press('Enter');
      assert((await at('inspect').innerText()).includes('Y '+route.checkpoint.y));
      if (height>270 && route.checkpoint.y>270) {
        assert(await at('ruler').evaluate(g=>[...g.children].some(t=>t.getAttribute('x')==='19' && Number(t.textContent)>270)));
        const high = await camera();
        await map.press('ArrowDown');
        const down = await camera();
        assert.notEqual(down,high);
        const box = await map.boundingBox();
        await page.mouse.move(box.x+75,box.y+75);
        await page.mouse.down();
        await page.mouse.move(box.x+75,box.y+107,{steps:3});
        await page.mouse.up();
        assert.notEqual(await camera(),down);
      }
      await click('fit');
      assert.equal(await camera(),lower,'Fit path did not return to the original patrol');
    }
  }
  let count = 0;
  for (const room of rooms) {
    await at('room').selectOption(room);
    const stage = stages.findIndex(s=>s.rooms.includes(room.toLowerCase()));
    assert.equal(await at('stage').innerText(),groups[stage].title);
    await checkZones(room);
    const level = levels.find(l=>l.name===room);
    assert.equal(level.routes.length,2,room+' climbs');
    assert(original.rooms[room].actors.length >= 3,room+' patrols');
    await checkPlatforms(level);
    await checkClimbs(level);
    const paths = original.rooms[room].paths;
    assert.deepEqual(await options('path'),Object.keys(paths));
    for (const [name,path] of Object.entries(paths)) {
      await at('path').selectOption(name);
      assert.equal(await at('rows').locator('tr').count(),path.points.length);
      assert.equal(await at('pins').locator('circle').count(),path.points.length);
      assert.equal(await at('mode').inputValue(),path.mode);
      assert.equal(await at('speed').inputValue(),String(path.speed));
      if (preview) {
        assert.equal(await at('scrub').getAttribute('max'),String(preview[room][name].length-1));
        assert.equal(await at('line').getAttribute('stroke-dasharray'),'none');
      }
      assert.equal(await field(1,'x').inputValue(),String(path.points[0].x));
      assert.equal(await field(1,'y').inputValue(),String(path.points[0].y));
      assert(await field(1,'x').evaluate(n=>n.readOnly));
      assert(await field(1,'y').evaluate(n=>n.readOnly));
      assert(await at('remove').isDisabled());
      assert(await at('sprite').locator('image').count());
      count++;
    }
  }

  assert.deepEqual(await save(),original,'Inspecting a climb changed the patrol book');

  // These two maps share a physical room. Only the chosen layout may
  // change, and Undo needs to restore the stage as well as the patrol.
  await at('room').selectOption('Clockwork');
  const dream = structuredClone(original);
  const patrol = dream.rooms.Clockwork.paths[await at('path').inputValue()];
  patrol.speed = patrol.speed === 60 ? 61 : 60;
  await edit(at('speed'),patrol.speed);
  await at('room').selectOption('Bedroom');
  assert.equal(await at('stage').innerText(),groups[0].title);
  assert.deepEqual(await save(),dream);
  await click('undo');
  assert.equal(await at('room').inputValue(),'Clockwork');
  assert.equal(await at('stage').innerText(),groups[1].title);
  assert.deepEqual(await save(),original);
  await page.screenshot({path:fileURLToPath(new URL('../../logs/paths-dream.png',import.meta.url))});

  // An enemy's body can clip a moving basket even when its feet are
  // outside the guide. Undo from another room must restore the correct map.
  async function checkFooting(movingRoom) {
    const basket = movingRoom.platforms.find(p=>p.kind.planter);
    const [name,path] = Object.entries(original.rooms[movingRoom.name].paths)[0];
    const edge = basket.x-basket.kind.planter.swing;
    const x = edge-(path.points[1].x===edge-4 ? 5 : 4);
    const y = basket.y+(path.points[1].y===basket.y ? 1 : 0);
    await at('room').selectOption(movingRoom.name);
    await at('path').selectOption(name);
    await edit(field(2,'x'),x);
    await edit(field(2,'y'),y);
    await click('export');
    assert.match(await at('status').innerText(),/moving platform/);
    await at('room').selectOption(rooms.find(r=>r!==movingRoom.name));
    await click('undo');
    assert.equal(await at('room').inputValue(),movingRoom.name);
    assert.equal(await at('path').inputValue(),name);
    await click('undo');
    await checkPlatforms(movingRoom);
    assert.deepEqual(await save(),original);
    const rejected = structuredClone(original);
    const group = rejected.rooms[movingRoom.name];
    const bunny = group.actors.find(a=>movingRoom.enemies[a.spawn].kind==='bunny');
    if (bunny) {
      Object.assign(group.paths[bunny.path].points[1],{x:basket.x+basket.w/2,y:basket.y+basket.h});
    } else {
      Object.assign(group.paths[name].points[1],{x,y});
    }
    await upload(rejected);
    await at('status').filter({hasText:'moving platform'}).waitFor();
    assert.deepEqual(await save(),original);
  }

  const balcony = levels.find(l=>l.name==='Balcony');
  assert(balcony.platforms.some(p=>p.kind.planter),'No moving platforms in the Balcony');
  await checkFooting(balcony);

  // Use a short, deterministic path to check both modes, stops and loop closure.
  const room = rooms[0], key = Object.keys(original.rooms[room].paths)[0];
  const fixture = structuredClone(original);
  const route = fixture.rooms[room].paths[key];
  const {x,y} = route.points[0];
  const dx = x < levels.find(l=>l.name===room).width/2 ? 60 : -60;
  Object.assign(route,{speed:60,mode:'reverse',
    points:[{x,y,wait:24},{x:x+dx,y},{x:x+dx,y:y+30,wait:6}]});
  await upload(fixture);
  await page.getByText('Imported new.json').waitFor();
  assert.match(await at('hint').innerText(),/Direct waypoint/);
  assert.equal(await at('scrub').getAttribute('max'),'210');
  const before = await at('sprite').getAttribute('transform');
  await at('scrub').press('Home');
  await at('scrub').press('ArrowRight');
  assert.equal(await at('sprite').getAttribute('transform'),before);
  await click('play');
  await page.waitForFunction(()=>Number(document.querySelector('#scrub').value)>26);
  await click('play');
  assert.equal(await at('play').innerText(),'Play');
  await at('scrub').press('End');
  assert.equal(await at('scrub').inputValue(),'210');
  await at('mode').selectOption('loop');
  route.mode = 'loop';
  assert.equal(await at('scrub').getAttribute('max'),String(120+Math.ceil(Math.hypot(60,30))));
  await edit(at('speed'),145);
  assert.equal(await at('speed').inputValue(),'60');
  await edit(at('speed'),48);
  route.speed = 48;
  await edit(field(1,'wait'),601);
  assert.equal(await field(1,'wait').inputValue(),'24');
  await edit(field(1,'wait'),60);
  route.points[0].wait = 60;
  await click('add');
  assert.equal(await at('rows').locator('tr').count(),4);
  await edit(field(2,'x'),x+dx/3);
  route.points.splice(1,0,{x:x+dx/3,y,wait:0});
  await click('remove');
  assert.equal(await at('rows').locator('tr').count(),3);
  await at('undo').press('Enter');
  assert.deepEqual(await save(),fixture);

  const pin = at('pins').locator('circle').nth(1);
  const initial = await pin.boundingBox();
  await click('in');
  assert.notEqual((await pin.boundingBox()).x,initial.x);
  await click('fit');
  const box = await pin.boundingBox();
  const px = box.x+box.width/2, py = box.y+box.height/2;
  await page.mouse.move(px,py);
  await page.mouse.down();
  await page.mouse.move(px,py-27,{steps:5});
  await page.mouse.up();
  const moved = Number(await field(2,'y').inputValue());
  assert(moved>y);
  route.points[1].y = moved;
  const edited = await save();
  assert.deepEqual(edited,fixture);
  // Editing, dragging and import must all respect the actual room ceiling.
  const ceiling = levels.find(l=>l.name===room).height;
  await edit(field(2,'y'),ceiling+1);
  assert.equal(await field(2,'y').inputValue(),String(moved));
  await edit(field(2,'y'),ceiling-10);
  const high = await save();
  assert.equal(high.rooms[room].paths[key].points[1].y,ceiling-10);
  const start = await pin.boundingBox();
  await page.mouse.move(start.x+start.width/2,start.y+start.height/2);
  await page.mouse.down();
  await page.mouse.move(start.x+start.width/2,start.y-24,{steps:3});
  await page.mouse.up();
  assert.equal(await field(2,'y').inputValue(),String(ceiling));
  await click('undo');
  await click('undo');
  assert.deepEqual(await save(),edited);
  await upload(high);
  await page.getByText('Imported new.json').waitFor();
  assert.deepEqual(await save(),high);
  await upload(edited);
  await page.getByText('Imported new.json').waitFor();
  assert.deepEqual(await save(),edited);
  const broken = structuredClone(edited);
  broken.rooms[room].paths[key].points[0].x++;
  await upload(broken);
  await at('status').filter({hasText:'Check the spawn'}).waitFor();
  assert.deepEqual(await save(),edited);

  await upload(original);
  await page.getByText('Imported new.json').waitFor();
  assert.deepEqual(await save(),original);
  if (preview) {
    // The checked arc over a solid box cannot be drawn by linear interpolation.
    await at('room').selectOption('Lounge');
    await at('path').selectOption('cushion-steps');
    const samples = preview.Lounge['cushion-steps'];
    const peak = samples.reduce((best,p,i)=>p[1] > samples[best][1] ? i : best,0);
    assert(samples[peak][1] > original.rooms.Lounge.paths['cushion-steps'].points[1].y);
    const error = await page.evaluate(({peak,point})=>{
      const scrub = document.querySelector('#scrub');
      scrub.value = peak;
      scrub.dispatchEvent(new Event('input'));
      const world = document.querySelector('#world').getCTM();
      const sprite = document.querySelector('#sprite').getCTM();
      const expected = new DOMPoint(point[0],-point[1]).matrixTransform(world);
      return Math.hypot(sprite.e-expected.x,sprite.f-expected.y);
    },{peak,point:samples[peak]});
    assert(error<.05,'Sprite missed the actual jump');
  }
  await page.screenshot({path:fileURLToPath(new URL('../../logs/paths.png',import.meta.url))});
  if (preview) {
    await edit(at('speed'),Number(await at('speed').inputValue())===40 ? 41 : 40);
    assert.match(await at('hint').innerText(),/Direct waypoint/);
    await click('undo');
    assert.match(await at('hint').innerText(),/Game patrol/);
    assert.deepEqual(await save(),original);
  }
  await page.setViewportSize({width:375,height:810});
  await at('room').selectOption('Clockwork');
  if (await at('climbs').isVisible()) await focus('climb').click();
  assert(await page.evaluate(()=>document.body.scrollWidth <= innerWidth),'Mobile overflow');
  assert.deepEqual(errors,[]);
  console.log('Offline editor passed '+rooms.length+' rooms, '+count+' paths, '+climbs+' climbs, platform motion, hazard bounds, timing, pointer and keyboard edits, undo and lossless transfers.');
} finally {
  await browser.close();
}
