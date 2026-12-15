import assert from 'node:assert/strict';
import { Resvg } from '@resvg/resvg-js';
import { PNG } from 'pngjs';
import { atlas } from './layout.mjs';
import { outline } from './outline.mjs';
import { encode } from './packing.mjs';
import { builds } from './builds.mjs';
import { figure } from './figure.mjs';
import { brushBuddy } from './buddy.mjs';
import { place } from './ink.mjs';

const moves = ['idle','run'];
const clip = (id,action) => atlas.actors.find(a => a.id===id).clips.find(c => c.name===action);
const scale = 3, cell = 48*scale;

// Embedded strips give the offline and served books the same comparison
// without exposing other files to the server or packing trials into the game.
function strip(id, draw, ticks) {
  let j=0, body='';
  for (const move of moves) {
    const sequence=ticks[move];
    for(let i=0;i<sequence.length;i++) {
      body+=place(cell*(j+.5),0,0,draw(move,i,sequence.length),scale);
      j++;
    }
  }
  const source=`<svg xmlns="http://www.w3.org/2000/svg" width="${j*cell}" height="${cell}"
    stroke-linecap="round" stroke-linejoin="round">${body}</svg>`;
  const png = new Resvg(source, {font:{loadSystemFonts:false}}).render().asPng();
  const frames=Array.from({length:j},(_,i)=>({name:id,rect:[i*cell,0,cell,cell]}));
  const pixels=PNG.sync.read(outline(png,{logical:[48,48],frames}));
  for (let k=0;k<j;k++) {
    for(let y=0;y<cell;y++) {
      const index=4*(y*pixels.width+k*cell);
      assert(!pixels.data[index+3] && !pixels.data[index+4*cell-1], 'Study strip leaks between frames');
    }
  }
  return 'data:image/png;base64,'+encode(pixels).toString('base64');
}

export function studyData() {
  const data={ticks:{}};
  const holds=(id,names)=>Object.fromEntries(moves.map((move,i)=>[move,clip(id,names[i]).ticks]));
  for (const id of ['richie','iulia']) {
    assert(builds[id].length>=5 && builds[id].filter(b=>b.chosen).length===1);
    data.ticks[id]=holds(id,moves);
    data[id]=builds[id].map(b=>{
      const sheet=strip(id,(action,i,count)=>figure(id,action,i,count,b),data.ticks[id]);
      return {name:b.name,summary:b.summary,chosen:b.chosen,sheet};
    });
  }
  assert.equal(data.richie.length,data.iulia.length,'Choose a pair for each study');
  data.ticks.buddy=holds('brush-buddy',['peek','zoom']);
  data.buddy={sheet:strip('brush-buddy',(action,i,count)=>{
    const move=action==='idle'?'peek':'zoom';
    return place(0,2,0,brushBuddy(move,i,count));
  },data.ticks.buddy)};
  return data;
}
