// All crops use physical pixels. The drawable area excludes these gutters.
import assert from 'node:assert/strict';
import { PNG } from 'pngjs';
import { panelSize, atlas } from './layout.mjs';

const columns = atlas.panel_columns;
const strip = panelSize[0] / columns;
assert(Number.isInteger(strip) && strip > 0 && strip % 2 === 0, 'Even panel strips required');

export const parts = name => Array.from({length:columns},(_,i)=>`${name}-part-${i+1}`);

export function encode(image,opaque=false) {
  // Lossless. Deflate uses the full dictionary even across repeated line work.
  return PNG.sync.write(image,{colorType:opaque?2:6,deflateLevel:9,deflateStrategy:0});
}

export function* splitPanel(image) {
  assert.deepEqual([image.width,image.height],panelSize);
  // Backgrounds are painted over an opaque sky. Never silently discard alpha.
  for(let i=3; i<image.data.length; i+=4) {
    if(image.data[i]!==255) throw Error('Panel needs an opaque base');
  }
  for(let i=0;i<columns;i++){
    const part=new PNG({width:strip,height:image.height});
    PNG.bitblt(image,part,i*strip,0,strip,image.height,0,0);
    yield part;
  }
}

// Repeat the nearest edge pixel around each crop. Linear filtering can tap
// the gutter at any zoom without sampling a neighbouring frame.
export function gutters(image,sheet,check=false) {
  const {padding:p,frames}=sheet;
  const {width,height}=image;
  const pixels=new Uint32Array(image.data.buffer,image.data.byteOffset,width*height);
  for(const {name,rect:[x,y,w,h]} of frames){
    assert(x>=p && y>=p && x+w+p<=width && y+h+p<=height, name+' padding outside page');
    const fill=(i,j)=>{
      const at=(j+y)*width+x+i;
      const edge=(y+Math.max(0,Math.min(h-1,j)))*width+x+Math.max(0,Math.min(w-1,i));
      if(check) {
        if(pixels[at]!==pixels[edge]) throw Error(name+' has stale edge padding');
      } else pixels[at]=pixels[edge];
    };
    for(let i=-p;i<w+p;i++) for(let j=1;j<=p;j++){
      fill(i,-j); fill(i,h+j-1);
    }
    for(let j=0;j<h;j++) for(let i=1;i<=p;i++){
      fill(-i,j); fill(w+i-1,j);
    }
  }
  return image;
}
