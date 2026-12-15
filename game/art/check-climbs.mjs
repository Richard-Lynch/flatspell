// Real GPU frames from one saved tick and one keyboard sequence. Compare
// the complete images, including HUD and companions. Cropping is for docs only.
import assert from 'node:assert/strict';
import {readFileSync, writeFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {Resvg} from '@resvg/resvg-js';
import {PNG} from 'pngjs';

const file = path => new URL('../../'+path,import.meta.url);
const [,steps] = JSON.parse(readFileSync(file('logs/climb-route.json')));
const font = fileURLToPath(file('game/assets/Fredoka.ttf'));
const publish = process.argv.includes('--publish');
const clients = ['native','web'];
const names = {edge:'At the edge',swap:'Airborne swap',return:'Down the far side',flag:'Checkpoint set'};
const frames = new Map();

function difference(a,b) {
  let sum=0;
  for (let i=0;i<a.data.length;i++) {
    if (i%4!==3) sum+=Math.abs(a.data[i]-b.data[i]);
  }
  return sum/(3*a.width*a.height);
}

for (const [size,scale] of [['small',1],['large',4]]) {
  let prev;
  for (const [,,pose] of steps) {
    const key = size+'-'+pose;
    const [a,b] = clients.map(c=>{
      const png = PNG.sync.read(readFileSync(file('logs/'+c+'-climb-'+key+'.png')));
      assert.deepEqual([png.width,png.height],[480*scale,270*scale],key);
      return png;
    });
    const delta = difference(a,b);
    const change = prev && Math.min(difference(prev[0],a),difference(prev[1],b));
    console.log(key,'mean channel difference',delta.toFixed(3),'motion',change?.toFixed(3));
    // Different GPUs round texture samples and glyph edges differently.
    assert(delta<6,key+' renderers diverged');
    if (prev) assert(change>0.2,key+' is stale');
    prev=[a,b];
    if (publish && pose in names) frames.set(key,prev);
  }
}

function sheet(size,poses,x0,y0,w,h) {
  const width=2*w+36, height=66+(h+38)*poses.length;
  const lines = poses.map((name,i)=>{
    const step = steps.findIndex(s=>s[2]===name);
    const t = steps.slice(0,step+1).reduce((n,[ticks])=>n+ticks,0);
    const y = 77+i*(h+38);
    return `<text x="15" y="${y}" font-size="18">${names[name]}</text>
      <text x="${width-15}" y="${y}" font-size="16" fill="#77eed5" text-anchor="end">${steps[step][1].split('').join(' + ')}  ·  Tick ${t}</text>`;
  }).join('');
  const svg = `<svg width="${width}" height="${height}" xmlns="http://www.w3.org/2000/svg" font-family="Fredoka" font-weight="600" fill="#fff5dc">
    <rect width="${width}" height="${height}" fill="#20142e"/>
    <text x="15" y="37" font-size="25" fill="#ffcc76">Patchwork ridge</text>
    <text x="${width-15}" y="35" font-size="17" fill="#ffcc76" text-anchor="end">Native left   /   WebGL right   /   ${size==='small'?'480 × 270':'1920 × 1080 detail'}</text>
    <path d="M15 49H${width-15}" stroke="#633d6b"/>
    ${lines}
  </svg>`;
  const output = PNG.sync.read(new Resvg(svg,{font:{fontFiles:[font],loadSystemFonts:false}}).render().asPng());
  for(const [i,pose] of poses.entries()) {
    for (const [j,src] of frames.get(size+'-'+pose).entries()) {
      PNG.bitblt(src,output,x0,y0,w,h,12+j*(w+12),88+i*(h+38));
    }
  }
  const result = [0,1,3].map(deflateStrategy=>PNG.sync.write(output,{colorType:2,deflateLevel:9,deflateStrategy}))
    .sort((a,b)=>a.length-b.length)[0];
  console.log(size,poses.length,'pairs',result.length,'bytes');
  assert(result.length<500*1024 && PNG.sync.read(result).data.equals(output.data));
  writeFileSync(file('docs/climb-'+size+'.png'),result);
}
if (publish) {
  sheet('small',['edge','swap','return'],0,0,480,270);
  sheet('large',['flag'],392,222,680,510);
  const editor = readFileSync(file('logs/paths-climb.png'));
  assert(editor.length<500*1024 && PNG.sync.read(editor).width>=800);
  writeFileSync(file('docs/paths-climb.png'),editor);
}
