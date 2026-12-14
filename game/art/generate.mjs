// Generate from code. No photo library, web calls, system fonts or random seeds.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Resvg } from '@resvg/resvg-js';
import { PNG } from 'pngjs';
import { actors } from './actors.mjs';
import { outline } from './outline.mjs';
import { withFavicon } from './star-icon.mjs';
import { props } from './props.mjs';
import { room } from './rooms.mjs';
import { atlas, manifestText, pages, panels } from './layout.mjs';

const scenes = panels.flat();
const task = process.argv[2];
const assets = fileURLToPath(new URL('../assets', import.meta.url));
const exportDir = fileURLToPath(new URL('../../data/art', import.meta.url));
const sprites = Object.fromEntries(atlas.sheets.map(sheet => [sheet.file.slice(0,-4),sheet]));
const characters = pages.map(p => p.name);
const groups = { ...Object.fromEntries(pages.map(p => [p.name, () => actors(p)])),
  props, ...Object.fromEntries(scenes.map(n => [n, () => room(n)])) };
const names = Object.keys(groups);

function generate(dest, selection) {
  mkdirSync(dest, {recursive:true});
  for (const name of selection) {
    const source = groups[name]();
    assert(!/NaN|undefined|<image\b|<script\b/.test(source), 'Bad geometry or external content in ' + name);
    const render = new Resvg(source, {font: {loadSystemFonts:false}}).render();
    const png = outline(render.asPng(), sprites[name]);
    if (task === "rooms") console.log(name, png.length, "bytes");
    assert.deepEqual([render.width,render.height], sprites[name]?.size ?? [1440,405], name + ' dimensions');
    assert(png.length < 500*1024, name + ' would exceed the repository file limit. Reduce rows per sheet.');
    writeFileSync(join(dest, name+'.png'), png);
    if (task === 'export') writeFileSync(join(dest, name+'.svg'), source);
  }
  writeFileSync(join(dest, 'atlas.json'), manifestText());
}

function inspectFrames(dir, write) {
  const unique = new Set();
  const clipped=[];
  for (const [sheet, {file,frames}] of Object.entries(sprites)) {
    const image = PNG.sync.read(readFileSync(join(dir,file)));
    const folder = join(dir, sheet === 'props' ? 'props' : 'actors');
    if (write) mkdirSync(folder, {recursive:true});
    for (const {name,rect:[x,y,w,h]} of frames) {
      assert(/^[a-z][a-z0-9-]*$/.test(name) && !unique.has(name), 'Bad frame name ' + name);
      unique.add(name);
      const tile = new PNG({width:w,height:h});
      PNG.bitblt(image,tile,x,y,w,h,0,0);
      let opaque=0;
      for (let i=3; i<tile.data.length; i+=4) if(tile.data[i]>0) opaque++;
      assert(opaque>100,name+' is empty');
      if (sheet !== 'props') {
        assert(opaque<w*h*.8,name+' has no usable transparency');
        const border = [];
        for (let k=0;k<h;k++) border.push(k*w,k*w+w-1);
        for (let k=0;k<w;k++) border.push(k,(h-1)*w+k);
        if (border.some(px => tile.data[px*4+3]!==0)) clipped.push(name);
      }
      if (write) writeFileSync(join(folder,name+'.png'), PNG.sync.write(tile));
    }
  }
  assert(!clipped.length,'Frames touching cell edges: '+clipped.join(', '));
  return unique.size;
}

function check() {
  const scratch = mkdtempSync(join(tmpdir(),'flatspell-art-'));
  try {
    const first=join(scratch,'one'), second=join(scratch,'two');
    generate(first,names);
    generate(second,names);
    const total=inspectFrames(first,false);
    for (const name of names) {
      const a=readFileSync(join(first,name+'.png')), b=readFileSync(join(second,name+'.png'));
      assert(a.equals(b),name+' does not regenerate byte for byte');
      const committed=readFileSync(join(assets,name+'.png'));
      // SIMD on ARM and x86 can round some anti-aliased edges differently.
      const live=PNG.sync.read(committed), fresh=PNG.sync.read(a);
      assert.deepEqual([live.width,live.height],[fresh.width,fresh.height],name+' size changed');
      let delta=0,large=0;
      for (let i=0;i<live.data.length;i++) {
        const d=Math.abs(live.data[i]-fresh.data[i]);
        delta+=d;
        if (d>8) large++;
      }
      const error=delta/live.data.length;
      console.log(`${name}: ${a.length} bytes, repeat identical, mean error ${error.toFixed(6)}, ${large} large differences`);
      assert(error<.01 && large<live.data.length*.0001,name+' is stale. Run make art.');
    }
    assert.equal(readFileSync(join(assets,'atlas.json'),'utf8'),manifestText(),'Run make art to update atlas.json');
    console.log(`Verified ${total-atlas.props.length} actor frames and ${atlas.props.length} prop tiles.`);
  } finally {
    rmSync(scratch, {recursive:true,force:true});
  }
}

function gallery() {
  generate(exportDir,names);
  inspectFrames(exportDir,true);
  const layout=readFileSync(new URL('./gallery.html',import.meta.url),'utf8');
  writeFileSync(join(exportDir,'index.html'),withFavicon(layout.replace('/*MANIFEST*/',manifestText().trimEnd())));
  console.log('Open '+join(exportDir,'index.html'));
}

if (task==='timing') {
  const prior = JSON.parse(readFileSync(join(assets,'atlas.json')));
  assert.deepEqual(prior.sheets,atlas.sheets,'Changed frame layout. Run make art.');
  writeFileSync(join(assets,'atlas.json'),manifestText());
  for(const actor of atlas.actors) {
    const lengths = actor.clips.map(c => c.name+' '+(c.ticks.reduce((a,b)=>a+b,0)/atlas.tick_hz).toFixed(2)+'s');
    console.log(actor.name, lengths.join(' · '));
  }
}
else if (task==='check') check();
else if (task==='export') gallery();
else {
  const selection={all:names,rooms:scenes,actors:characters,props:['props']}[task];
  if (!selection) throw Error('Unknown asset group');
  generate(assets,selection);
  console.log('Regenerated '+selection.join(', '));
}
