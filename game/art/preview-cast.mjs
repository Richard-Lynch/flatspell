// An animated PNG for reviewing the actual packed art without running the game.
// Build the timeline from the three independent 60 Hz clips and skip identical
// holds. Keep an ordinary first PNG frame for readers without animation.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
import { Resvg } from '@resvg/resvg-js';
import { PNG } from 'pngjs';
import crc from 'pngjs/lib/crc.js';
import { studyBoard } from './study-board.mjs';

const at = file=>new URL('../../'+file,import.meta.url);
const atlas=JSON.parse(readFileSync(at('game/assets/atlas.json')));
const width=252, height=94;
const pages=new Map(), art=new Map();

function tile(key) {
  if (art.has(key)) return art.get(key);
  const sheet=atlas.sheets.find(s=>s.frames.some(f=>f.name===key));
  const [x,y,w,h]=sheet.frames.find(f=>f.name===key).rect;
  if (!pages.has(sheet.file))
    pages.set(sheet.file,PNG.sync.read(readFileSync(at('game/assets/'+sheet.file))));
  const cell = new PNG({width:w,height:h});
  PNG.bitblt(pages.get(sheet.file),cell,x,y,w,h,0,0);
  const image=PNG.sync.write(cell).toString('base64');
  art.set(key,image);
  return image;
}

function track(id,action,x,side) {
  const clip=atlas.actors.find(a=>a.id===id).clips.find(c=>c.name===action);
  const keys=clip.frames.flatMap((frame,i)=>Array(clip.ticks[i]).fill(frame));
  return {x,side,keys};
}

function paint(keys,cast) {
  const cells=keys.map((key,i)=>{
    const {x,side}=cast[i];
    return `<image x="${x}" y="${89-side}" width="${side}" height="${side}"
      xlink:href="data:image/png;base64,${tile(key)}"/>`;
  });
  const svg=`<svg width="${width}" height="${height}" xmlns="http://www.w3.org/2000/svg"
    xmlns:xlink="http://www.w3.org/1999/xlink"><rect width="100%" height="100%" fill="#251833"/>
    <path d="M0 86H252" stroke="#dca46f"/>${cells.join('')}</svg>`;
  return new Resvg(svg,{font:{loadSystemFonts:false}}).render().pixels;
}

function motion() {
  const cast=[track('richie','run',0,84),track('brush-buddy','zoom',87,78),track('iulia','run',168,84)];
  const frames=[];
  const period=cast[0].keys.length;
  assert(cast.every(t=>period%t.keys.length===0),'Choose complete cycles for the motion preview');
  for(let tick=0;tick<period;tick++) {
    const keys=cast.map(t=>t.keys[tick%t.keys.length]);
    const last=frames.at(-1);
    if(last&&last.keys.every((key,i)=>key===keys[i])) last.hold++;
    else frames.push({keys,hold:1});
  }
  return frames.map(f=>({hold:f.hold, image:paint(f.keys,cast)}));
}

// Use the game's portrait window. Alternate two phrases with a resting
// beat. Include the 20 px status icon next to each enlarged portrait.
function portraits() {
  const ids=['richie','iulia'];
  const rest=ids.map(id=>track(id,'idle').keys[0]);
  const [left,top,w,h]=atlas.portrait;
  const frames=[];
  function add(keys,hold) {
    const cells=keys.map((key,i)=>{
      const badge=i?224:8, x=i?130:38;
      const art=`<image width="48" height="48" xlink:href="data:image/png;base64,${tile(key)}"/>`;
      const crop=(px,py,d)=>`<svg x="${px}" y="${py}" width="${d}" height="${d}" viewBox="${left} ${top} ${w} ${h}">${art}</svg>`;
      return crop(x,5,84)+crop(badge,37,20);
    });
    const svg=`<svg width="${width}" height="${height}" xmlns="http://www.w3.org/2000/svg"
      xmlns:xlink="http://www.w3.org/1999/xlink"><rect width="100%" height="100%" fill="#251833"/>
      ${cells.join('')}</svg>`;
    const image=new Resvg(svg,{font:{loadSystemFonts:false}}).render().pixels;
    const last=frames.at(-1);
    if (last?.image.equals(image)) last.hold+=hold;
    else frames.push({image,hold});
  }
  for (const [i,id] of ids.entries()) {
    add(rest,14);
    const clip=atlas.actors.find(a=>a.id===id).clips.find(c=>c.name==='speak');
    clip.frames.forEach((key,j)=>add(rest.with(i,key),clip.ticks[j]));
  }
  return frames;
}

const word = n=>{const b=Buffer.alloc(4);b.writeUInt32BE(n>>>0);return b;};
const half = n=>{const b=Buffer.alloc(2);b.writeUInt16BE(n);return b;};
function chunk(type,...data) {
  const bytes = Buffer.concat([Buffer.from(type),...data]);
  return Buffer.concat([word(bytes.length-4),bytes,word(crc.crc32(bytes))]);
}

// RGB with no transparency. Store only the rectangle of changed pixels. The middle actor can move without repeating either lead.
function encodeMotion(frames) {
  const parts = [Buffer.from('89504e470d0a1a0a','hex'),
    chunk('IHDR',word(width),word(height),Buffer.from([8,2,0,0,0])),
    chunk('acTL',word(frames.length),word(0))];
  let sequence=0, previous, elapsed=0;
  // Chrome truncates each delay to ms. Round absolute boundaries instead
  // so the last frame lands on the exact loop boundary.
  const ms = ticks=>Math.round(ticks*1000/atlas.tick_hz);
  for(const {image,hold} of frames) {
    let x0=width,y0=height,x1=0,y1=0;
    for(let i=0;i<image.length;i+=4){
      if (previous && image[i]===previous[i] && image[i+1]===previous[i+1] && image[i+2]===previous[i+2]) continue;
      const x=(i/4)%width,y=Math.floor(i/4/width);
      x0=Math.min(x0,x); x1=Math.max(x1,x); y0=Math.min(y0,y); y1=Math.max(y1,y);
    }
    assert(x0<=x1 && y0<=y1, 'Two consecutive holds have identical pixels');
    const w=x1+1-x0,h=y1+1-y0;
    parts.push(chunk('fcTL',word(sequence++),word(w),word(h),word(x0),word(y0),
      half(ms(elapsed+hold)-ms(elapsed)),half(1000),Buffer.from([0,0])));
    elapsed+=hold;
    const rows=Buffer.alloc((w*3+1)*h);
    let out=0;
    for(let y=y0;y<=y1;y++) {
      out++;
      for(let x=x0;x<=x1;x++){
        const start=(y*width+x)*4;
        for(let c=0;c<3;c++)rows[out++]=image[start+c];
      }
    }
    const png=deflateSync(rows,{level:9});
    parts.push(previous?chunk('fdAT',word(sequence++),png):chunk('IDAT',png));
    previous=image;
  }
  return Buffer.concat([...parts,chunk('IEND')]);
}

const sequence=motion();
const file=encodeMotion(sequence);
assert(PNG.sync.read(file).data.equals(sequence[0].image));
writeFileSync(at('docs/cast-run.png'),file);
const phrases=portraits();
const speech=encodeMotion(phrases);
assert(PNG.sync.read(speech).data.equals(phrases[0].image));
writeFileSync(at('docs/cast-talk.png'),speech);
studyBoard(at('docs/cast-studies.png'));
for (const name of ['cast-studies','cast-run','cast-talk']) {
  const bytes=readFileSync(at('docs/'+name+'.png')).length;
  console.log(name,bytes,'bytes');
  assert(bytes<500*1024);
}
console.log(sequence.length,'changes,',sequence.reduce((total,f)=>total+f.hold,0),'ticks');
