import { Resvg } from '@resvg/resvg-js';
import { writeFileSync } from 'node:fs';
import { builds } from './builds.mjs';
import { figure } from './figure.mjs';
import { brushBuddy } from './buddy.mjs';
import { place, shape, dot, pen } from './ink.mjs';

// One drawing scale and one floor per row. The last row has the same
// on-screen size as a 480 × 270 window.
function row(k,action,i,scale,silhouette=false) {
  const count = action==='idle'?12:16;
  const running=action==='run';
  const person = id => figure(id,action,i,count,builds[id][k]);
  const space = running ? 24.2 : 25.35;
  const buddy = brushBuddy(running?'zoom':'peek',running?2:4,running?12:8);
  const people = place(-space,-46,0,person('richie'))
    + place(space,-46,0,person('iulia'),running?1:-1,1);
  const art = people + place(-.15,-21.7,0,buddy,.496);
  const flat = art.replace(/(fill|stroke)="(?!none)[^"]+"/g, '$1="#23162f"');
  const shadow = dot(-space,0,13,1.8,'#171024') + dot(space,0,13,1.8,'#171024')
    + dot(0,0,9,.82,'#171024');
  return place(0,0,0,silhouette?flat:shadow+art,scale);
}

const numbers=[
  'M-3 -3 0 -5V5M-3 5H3',
  'M-3 -2Q-3 -5 0 -5C4 -5 4 -2 1 .7L-3 5H3',
  'M-3 -4Q3 -7 3 -2.7Q3 -.3 -.6 -.3Q3 0 3 2.8Q3 6.4 -3 4.3',
  'M2 5V-5H.9L-3 1.6H4',
  'M2.9 -5H-2.7L-3 -.35Q3 -2.39 3 2Q3 6.79 -3 4.21',
];
const swatches=['#feac83','#9effd9','#fde489','#ff9bbd','#ada7fe'];
export function studyBoard(path) {
  let cells='';
  for (let k=0;k<5;k++) {
    const c=swatches[k];
    const floor=(y,fill)=>shape(`M-148 ${y}h296v2h-296z`,fill,0);
    const cell = shape('M-148 0H148V625H-148Z', k%2?'#38243d':'#35223f',0)
      + shape('M-148 415H148V544H-148Z',c,0)
      + dot(0,24,14,14,c)
      + place(0,24,0,pen(numbers[k],'#271631',2.4),1.1)
      + floor(207,'#9c6984') + floor(393,'#996887') + floor(603,'#9c6984')
      + place(0,207,0,row(k,'idle',0,3.4))
      + place(0,393,0,row(k,'run',14,3.12))
      + place(0,530,0,row(k,'idle',0,2.29,true))
      + place(-67,603,0,row(k,'idle',0,42/48))
      + place(67,603,0,row(k,'run',6,42/48));
    cells+=place(159+k*306,8,0,cell);
  }
  const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="1542" height="641" stroke-linecap="round" stroke-linejoin="round">
    <rect width="100%" height="100%" fill="#190f23"/>${cells}</svg>`;
  writeFileSync(path,new Resvg(svg,{font:{loadSystemFonts:false}}).render().asPng());
}
