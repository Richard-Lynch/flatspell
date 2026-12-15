// Read the two F4 captures after a real replay. The camera scrolls between
// ticks, so find the sides in the image rather than hard-coding a screen x.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {PNG} from 'pngjs';

const read = path => readFileSync(new URL(path,import.meta.url));
function boundary(image,zone,name) {
  const {width,height,data} = image;
  const sx = width/480, sy = height/270;
  const {x,y,w,h} = zone;
  const top = (270-y-h)*sy, bottom = (270-y)*sy;
  const hot = (a,b) => {
    if (a<0 || b<0 || a>=width || b>=height) return false;
    const i = (a+b*width)*4;
    return data[i]>235 && Math.abs(data[i+1]-66)<24 && Math.abs(data[i+2]-97)<22;
  };
  const sides = [];
  for (let a=0; a<width; a++) {
    let count = 0;
    for (let b=Math.ceil(top); b<Math.floor(bottom); b++) count += +hot(a,b);
    if (count>(bottom-top)*.75) sides.push(a);
  }
  // Allow rounding and part of the stroke to straddle a physical pixel.
  function edge(left,level) {
    for (let b=Math.floor(level-sy); b<=level+sy*1.6; b++) {
      let count = 0;
      for (let a=left; a<left+w*sx; a++) count += +hot(a,b);
      if (count>.75*w*sx) return true;
    }
    return false;
  }
  const match = sides.find(a=>sides.some(r=>Math.abs(r-a-w*sx)<1.5) &&
    edge(a,top) && edge(a,bottom));
  assert(match!==undefined, name+' has no F4 rectangle of '+w+' × '+h+' at world height '+y+' near x='+x);
  console.log(name+' passed all four edges at '+w*sx+' × '+h*sy+' px');
}
const clients = process.argv.slice(2);
if (!clients.length) clients.push('native', 'web');
assert(clients.every(name => ['native','web'].includes(name)), 'Expected native or web');
for (const [id,type] of [['lounge','rail'],['kitchen','tap']]) {
  const room = JSON.parse(read('../levels/'+id+'.json'));
  const zone = room.hazards.find(h=>h.kind[type]);
  assert(zone,'Missing '+type+' in '+id);
  for (const client of clients) {
    const name = client+'-'+type+'-bounds';
    boundary(PNG.sync.read(read('../../logs/'+name+'.png')),zone,name);
  }
}
