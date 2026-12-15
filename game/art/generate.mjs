// Generate from code. No photo library, web calls, system fonts or random seeds.
import assert from 'node:assert/strict';
import { linkSync, lstatSync, symlinkSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Resvg } from '@resvg/resvg-js';
import { PNG } from 'pngjs';
import { actors } from './actors.mjs';
import { checkSneak } from './sneak-contact.mjs';
import { outline } from './outline.mjs';
import { withFavicon } from './star-icon.mjs';
import { props } from './props.mjs';
import { room } from './rooms.mjs';
import { encode, gutters, parts, splitPanel } from './packing.mjs';
import { atlas, manifestText, pages, panels, panelSize, stages } from './layout.mjs';

const scenes = panels.flat();
const task = process.argv[2];
const assets = fileURLToPath(new URL('../assets', import.meta.url));
const exportDir = fileURLToPath(new URL('../../data/art', import.meta.url));
const sprites = Object.fromEntries(atlas.sheets.map(sheet => [sheet.file.slice(0,-4),sheet]));
const characters = pages.map(p => p.name);
const groups = { ...Object.fromEntries(pages.map(p => [p.name, () => actors(p)])),
  props, ...Object.fromEntries(scenes.map(n => [n, () => room(n,panelSize)])) };
const names = Object.keys(groups);

function generate(dest, selection) {
  mkdirSync(dest, {recursive:true});
  const write = (id, png) => {
    if (task === 'rooms') console.log(id,png.length,'bytes');
    if (task !== 'export') assert(png.length < 500*1024,id+' exceeds 500 KiB. Reduce page rows or increase panel columns.');
    writeFileSync(join(dest,id+'.png'),png);
  };
  for (const name of selection) {
    const source = groups[name](), sheet = sprites[name];
    assert(!/NaN|undefined|<image\b|<script\b/.test(source), 'Bad geometry or external content in ' + name);
    const render = new Resvg(source, {font: {loadSystemFonts:false}}).render();
    assert.deepEqual([render.width,render.height],sheet?.size ?? panelSize,name+' dimensions');
    const image = PNG.sync.read(outline(render.asPng(),sheet));
    if (sheet) write(name,encode(gutters(image,sheet)));
    else if (task === 'export') write(name,encode(image,true));
    else {
      const ids=parts(name);
      let index=0;
      for (const strip of splitPanel(image)) write(ids[index++],encode(strip,true));
    }
    if (task === 'export') writeFileSync(join(dest,name+'.svg'),source);
  }
  writeFileSync(join(dest,'atlas.json'),manifestText());
}

// Retire only PNG files explicitly listed in the previous generated manifest.
function outputs(manifest) {
  return [
    ...manifest.sheets.map(s=>s.file),
    ...manifest.panels.flat().flatMap(panel=>manifest.version===1?[panel+'.png']:
      Array.from({length:manifest.panel_columns},(_,i)=>`${panel}-part-${i+1}.png`)),
  ];
}

// The offline book exports complete panels alongside their SVG sources.
// A fresh checkout or recovery from an invalid manifest needs no deletion.
function retired(dir, book = false) {
  function files(m) {
    if (!book) return outputs(m);
    const base = [...m.sheets.map(s => s.file.slice(0,-4)), ...m.panels.flat()];
    return base.flatMap(id => [id+'.png', id+'.svg']);
  }
  const keep = new Set(files(atlas));
  try {
    const prior = JSON.parse(readFileSync(join(dir,'atlas.json'),'utf8'));
    if (![1,2].includes(prior.version) || prior.panel_columns > 64) return [];
    if (book && !readFileSync(join(dir,'index.html'),'utf8').includes('<title>Flatspell · Art book</title>')) return [];
    return files(prior).filter(file => /^[a-z][a-z0-9-]*\.(?:png|svg)$/.test(file) && !keep.has(file));
  } catch (error) {
    if (error.code === 'ENOENT' || error instanceof SyntaxError || error instanceof TypeError) return [];
    throw error;
  }
}

function inspectFrames(dir, write) {
  const unique = new Set();
  const clipped=[];
  for (const [sheet, {file,frames}] of Object.entries(sprites)) {
    const image = PNG.sync.read(readFileSync(join(dir,file)));
    gutters(image,sprites[sheet],true);
    const folder = join(dir, sheet === 'props' ? 'props' : 'actors');
    if (write) mkdirSync(folder, {recursive:true});
    for (const {name,rect:[x,y,w,h]} of frames) {
      assert(/^[a-z][a-z0-9-]*$/.test(name) && !unique.has(name), 'Bad frame name ' + name);
      unique.add(name);
      const tile = new PNG({width:w,height:h});
      PNG.bitblt(image,tile,x,y,w,h,0,0);
      checkSneak(name,tile);
      let opaque=0;
      for (let i=3; i<tile.data.length; i+=4) if(tile.data[i]>0) opaque++;
      assert(opaque>100,name+' is empty');
      // Grounded visitors share the y=60 contact line in 64-unit art.
      // Check actual opaque feet on every frame, even after sheet repacking.
      if (/^ambient-(page|duck|sprout|sprig)-/.test(name)) {
        const floor = h * 60 / 64;
        assert(Number.isInteger(floor));
        const alpha = x => tile.data[((floor - 1) * w + x) * 4 + 3];
        let footprint = 0;
        for (let x = 0; x < w; x++) if (alpha(x) >= 128) footprint++;
        assert(footprint >= w/10, name+' floats above the surface');
        for (let i = floor * w * 4 + 3; i < tile.data.length; i += 4)
          assert.equal(tile.data[i], 0, name+' crosses the surface');
      }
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

// Check every exported path before writing anything. A stale symlink or
// hard link in the offline book must never redirect a write into a release.
function checkDestination(root) {
  const directory = path => {
    const info = lstatSync(path, {throwIfNoEntry:false});
    assert(!info || info.isDirectory(), 'Unsafe art directory ' + path);
  };
  const file = path => {
    const info = lstatSync(path, {throwIfNoEntry:false});
    assert(!info || (info.isFile() && info.nlink === 1), 'Unsafe art file ' + path);
  };
  directory(join(root,'..'));
  directory(root);
  for (const name of ['index.html','atlas.json']) file(join(root,name));
  for (const name of names) {
    for (const ext of ['.svg','.png']) file(join(root,name+ext));
  }
  for (const [name,sheet] of Object.entries(sprites)) {
    const sub = join(root,name === 'props' ? 'props' : 'actors');
    directory(sub);
    for (const frame of sheet.frames) file(join(sub,frame.name+'.png'));
  }
}

function testDestination(tmp) {
  const book = join(tmp,'book'), other = join(tmp,'sentinel');
  mkdirSync(book);
  writeFileSync(other,'private');
  checkDestination(book);
  symlinkSync(tmp,join(book,'actors'),'dir');
  assert.throws(() => checkDestination(book),/Unsafe art directory/);
  linkSync(other,join(book,'index.html'));
  assert.throws(() => checkDestination(book),/Unsafe art file/);
  assert.equal(readFileSync(other,'utf8'),'private');
}

function check() {
  const scratch = mkdtempSync(join(tmpdir(),'flatspell-art-'));
  try {
    testDestination(scratch);
    const first=join(scratch,'one'), second=join(scratch,'two');
    generate(first,names);
    generate(second,names);
    const total=inspectFrames(first,false);
    for (const file of outputs(atlas)) {
      const name=file.slice(0,-4);
      const a=readFileSync(join(first,file)), b=readFileSync(join(second,file));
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
  checkDestination(exportDir);
  const obsolete = retired(exportDir, true);
  generate(exportDir,names);
  inspectFrames(exportDir,true);
  const layout=readFileSync(new URL('./gallery.html',import.meta.url),'utf8');
  // Keep the embedded atlas identical to atlas.json for the server's inventory check.
  const book = layout.replace('/*MANIFEST*/',()=>manifestText().trimEnd())
    .replace('/*STAGES*/',()=>JSON.stringify(stages).replaceAll('<','\\u003c'));
  writeFileSync(join(exportDir,'index.html'),withFavicon(book));
  for (const file of obsolete) rmSync(join(exportDir,file),{force:true});
  console.log('Open '+join(exportDir,'index.html'));
}

if (task==='timing') {
  const prior = JSON.parse(readFileSync(join(assets,'atlas.json')));
  for (const key of ['version','sheets','panel_columns','panel_size','panels']) {
    assert.deepEqual(prior[key],atlas[key],'Changed '+key+'. Run make art.');
  }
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
  const obsolete=retired(assets);
  assert(!obsolete.length || task==='all','Use make art to repack sheets');
  generate(assets,selection);
  for (const file of obsolete) {
    assert(/^[a-z][a-z0-9-]*\.png$/.test(file),'Invalid prior file');
    rmSync(join(assets,file),{force:true});
  }
  console.log('Regenerated '+selection.join(', '));
}
