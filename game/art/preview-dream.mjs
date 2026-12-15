// Pair landmarks in the first panel of each room. Read only the intersecting
// strips of the game textures. The offline book is not required.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { Resvg } from '@resvg/resvg-js';
import { PNG } from 'pngjs';
import { atlas, manifestText, stages } from './layout.mjs';
import { encode, parts } from './packing.mjs';

const asset = name => new URL('../assets/'+name,import.meta.url);
assert(readFileSync(asset('atlas.json'),'utf8') === manifestText(),'Run make art first');
assert.deepEqual(stages.map(stage=>stage.rooms.length),[5,5]);
const font = fileURLToPath(asset('Fredoka.ttf'));
const centres = {bedroom:283,lounge:258,kitchen:625,bathroom:332,balcony:305,
  clockwork:253,vinyl:257,kettle:270,lagoon:261,orbit:278};
const unit = atlas.panel_size[0]/atlas.panel_logical[0];
const strip = atlas.panel_size[0]/atlas.panel_columns;
const width = 240*unit, height = 210*unit;
function crop(key) {
  const x = centres[key]*unit-width/2;
  const names = parts(key);
  const frame = new PNG({width,height});
  for (let i=Math.floor(x/strip); i*strip<x+width; i++) {
    const image = PNG.sync.read(readFileSync(asset(names[i]+'.png')));
    assert.deepEqual([image.width,image.height],[strip,atlas.panel_size[1]]);
    const left = Math.max(x,i*strip), right = Math.min(x+width,(i+1)*strip);
    PNG.bitblt(image,frame,left-i*strip,0,right-left,height,left-x,0);
  }
  return frame;
}
const scenes = stages.map(stage=>stage.rooms.map(crop));

// Average whole blocks of source pixels at the chosen reduction. Keep the
// headings and plate numbers sharp at the final size.
function draw(output,source,x,y,step) {
  const w = width/step, h = height/step;
  for (let j=0;j<h;j++) {
    for (let i=0;i<w;i++) {
      const pixel = 4*((y+j)*output.width+x+i);
      const dx = Math.max(0,10-Math.min(i+.5,w-i-.5));
      const dy = Math.max(0,10-Math.min(j+.5,h-j-.5));
      const coverage = Math.min(1,Math.max(0,10.5-Math.hypot(dx,dy)));
      for (let k=0;k<3;k++) {
        let sum = 0;
        for (let v=0;v<step;v++) {
          const row = 4*((j*step+v)*width+i*step)+k;
          for (let u=0;u<step;u++) sum+=source.data[row+4*u];
        }
        output.data[pixel+k] = Math.round(coverage*sum/(step*step)+(1-coverage)*output.data[pixel+k]);
      }
    }
  }
}

function compose(step) {
  const w = width/step, h = height/step, pitch = w+12, row = h+99;
  const W = pitch*5+28, H = row*2+16;
  const rows = stages.map(({name,rooms},s)=>{
    const colour = s ? '#8ce9d0' : '#ffca84';
    const cards = rooms.map((key,i)=>`<g transform="translate(${20+pitch*i} 56)">
      <rect x="-2" y="-2" width="${w+4}" height="${h+38}" rx="12" fill="#392545" stroke="#614066"/>
      <text x="10" y="${h+23}" fill="${colour}" font-size="14">0${i+1}</text>
      <text x="${w/2+6}" y="${h+24}" text-anchor="middle" fill="#fff2d9" font-size="${w<140?15:18}">${key[0].toUpperCase()+key.slice(1)}</text>
    </g>`).join('');
    return `<g transform="translate(0 ${s*row})" fill="${colour}">
      <path d="M20 31H${W-211}" stroke="#67496f" stroke-width="1.3"/>
      <rect x="20" y="16" width="74" height="29" rx="14"/>
      <text x="57" y="36" text-anchor="middle" font-size="16" fill="#281936">Stage ${s+1}</text>
      <path d="M${W-190} 19q1 11 9 12q-8 1 -9 12q-1 -11 -9 -12q8 -1 9 -12"/>
      <text x="${W-20}" y="40" text-anchor="end" font-size="27">${name}</text>
      ${cards}
    </g>`;
  }).join('');
  const svg = `<svg width="${W}" height="${H}" xmlns="http://www.w3.org/2000/svg"
      font-family="Fredoka" font-weight="600">
    <rect width="${W}" height="${H}" fill="#20142f"/>${rows}
  </svg>`;
  const output = PNG.sync.read(new Resvg(svg,{font:{fontFiles:[font],loadSystemFonts:false}}).render().asPng());
  scenes.forEach((rooms,s)=>rooms.forEach((image,i)=>draw(output,image,20+pitch*i,56+s*row,step)));
  return output;
}

for (const step of [5,6,8]) {
  const page = compose(step);
  const png = encode(page,true);
  if (png.length>=500*1024 && step<8) continue;
  assert(png.length<500*1024 && PNG.sync.read(png).data.equals(page.data));
  writeFileSync(new URL('../../docs/dream.png',import.meta.url),png);
  console.log('docs/dream.png',page.width+'×'+page.height,png.length,'bytes');
  break;
}
