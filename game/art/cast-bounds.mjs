// Bounds of the opaque artwork including its coloured rim. The game
// computes collision and reaches separately and passes them over stdin.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { PNG } from 'pngjs';

const asset = file => new URL('../assets/'+file, import.meta.url);
const atlas = JSON.parse(readFileSync(asset('atlas.json')));
const rules = JSON.parse(readFileSync(0,'utf8'));
const cast = {};
for (const [id,world] of Object.entries(rules)) {
  const frames = {};
  for (const {file, logical, anchor, frames:cells} of atlas.sheets) {
    const group = cells.filter(cell=>cell.name.startsWith(id+'-'));
    if (!group.length) continue;
    const page = PNG.sync.read(readFileSync(asset(file)));
    for (const {name,rect:[x,y,w,h]} of group) {
      let left=w,top=h,right=0,bottom=0;
      for (let j=0;j<h;j++) for (let i=0;i<w;i++) {
        if (page.data[4*((y+j)*page.width+x+i)+3]<=32) continue;
        left=Math.min(left,i); top=Math.min(top,j);
        right=Math.max(right,i+1); bottom=Math.max(bottom,j+1);
      }
      assert(left<right && top<bottom,name+' is empty');
      const dx=logical[0]/w,dy=logical[1]/h;
      const ink=[left*dx,top*dy,right*dx,bottom*dy].map(v=>Number(v.toFixed(3)));
      frames[name]={logical,anchor,ink};
    }
  }
  const actor=atlas.actors.find(a=>a.id===id);
  for(const key of actor.clips.flatMap(c=>c.frames)) assert(frames[key],key);
  cast[id]={world,frames};
  console.log(id,Object.keys(frames).length,'visible poses',world.standing.body,world.crouching.body);
}
writeFileSync(new URL('../../logs/cast-bounds.json',import.meta.url),JSON.stringify(cast,null,2)+'\n');
