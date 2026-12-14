// Use the existing star directly from the prop drawing for the Finder icon.
import { Resvg } from '@resvg/resvg-js';
import { writeFileSync } from 'node:fs';
import { props } from './props.mjs';
import { propNames } from './layout.mjs';
const index=propNames.indexOf('star');
const source=props();
const defs=source.match(/<defs>[\s\S]*?<\/defs>/)?.[0];
const star=[...source.matchAll(/<svg x="[^"]*" y="[^"]*" width="64" height="64">(.+?)<\/svg>/g)][index]?.[1];
if(!defs || !star) throw Error('Missing star prop');
function chunk(tag,data) {
  const size=Buffer.alloc(4);
  size.writeUInt32BE(8+data.length);
  return Buffer.concat([Buffer.from(tag),size,data]);
}
const icons=Object.entries({icp4:16,icp5:32,icp6:64,ic07:128,ic08:256,ic09:512,ic10:1024}).map(([tag,width])=>{
  const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${width}" viewBox="0 0 64 64" stroke-linejoin="round">${defs}${star}</svg>`;
  const icon=new Resvg(svg,{font:{loadSystemFonts:false}}).render();
  if(icon.height!==width) throw Error('Icon must be square');
  return chunk(tag,icon.asPng());
});
writeFileSync(process.argv[2],chunk('icns',Buffer.concat(icons)));
