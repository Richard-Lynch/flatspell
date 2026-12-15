// Lossless in-game pixels from the same input route. Only the labels and
// gutters come from SVG. Keep the local release URL out of repository proof.
import assert from 'node:assert/strict';
import {readFileSync, writeFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {Resvg} from '@resvg/resvg-js';
import {PNG} from 'pngjs';

const file = path => new URL('../../'+path,import.meta.url);
const [,steps] = JSON.parse(readFileSync(file('logs/sneak-route.json')));
const captions = {
  still:'Crouch', reach:'First step', step:'Change feet', stop:'Stop',
  run:'Swap and run', slide:'Slide', low:'Back to a walk',
  under:'Under the arc', clear:'Five hearts intact',
};
const font = fileURLToPath(file('game/assets/Fredoka.ttf'));
const cards = steps.map(([ticks,keys,name],i)=>({
  x:16+i%3*312,y:62+Math.floor(i/3)*178,keys,name,ticks,
}));
for (const [client,label] of [['native','Native'],['web','WebGL']]) {
  let elapsed=0;
  const bars = cards.map(({x,y,keys,name,ticks})=>{
    assert(captions[name],name);
    elapsed+=ticks;
    return `<g transform="translate(${x} ${y})">
      <rect width="300" height="166" rx="9" fill="#372449"/>
      <text x="12" y="150" fill="#fff5dc" font-size="17">${captions[name]}</text>
      <text x="288" y="150" text-anchor="end" fill="#ffcc76" font-size="16">${keys.split('').join(' + ')}   ·   ${elapsed}</text>
    </g>`;
  }).join('');
  const svg = `<svg width="956" height="600" xmlns="http://www.w3.org/2000/svg" font-family="Fredoka" font-weight="600">
    <rect width="956" height="600" fill="#20142e"/>
    <text x="19" y="40" font-size="27" fill="#ffcc76">On tiptoe</text>
    <text x="937" y="38" text-anchor="end" font-size="17" fill="#77eed5">Bedroom   /   ${label}   /   Keys held and elapsed ticks</text>
    ${bars}
  </svg>`;
  const output = PNG.sync.read(new Resvg(svg,{font:{fontFiles:[font],loadSystemFonts:false}}).render().asPng());
  for(const {name,x,y} of cards) {
    const png = PNG.sync.read(readFileSync(file(`logs/${client}-sneak-${name}.png`)));
    assert.deepEqual([png.width,png.height],[1200,675]);
    PNG.bitblt(png,output,330,476,300,124,x,y);
  }
  const result = PNG.sync.write(output,{colorType:2,deflateLevel:9,deflateStrategy:0});
  assert(result.length<500*1024 && PNG.sync.read(result).data.equals(output.data));
  writeFileSync(file('docs/'+client+'-sneak.png'),result);
  console.log(label,cards.length,'captures,',elapsed,'ticks,',result.length,'bytes');
}
for (const actor of ['iulia','richie']) {
  const png = readFileSync(file('logs/web-gallery-sneak-'+actor+'.png'));
  assert(png.length<500*1024 && PNG.sync.read(png).width>=800);
  writeFileSync(file('docs/'+actor+'-sneak.png'),png);
}
