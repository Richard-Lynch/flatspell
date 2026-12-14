// Use the same transparent gold star on Finder, the game and the art book.
import { Resvg } from '@resvg/resvg-js';
import assert from 'node:assert/strict';
import { props } from './props.mjs';
import { propNames } from './layout.mjs';
const index=propNames.indexOf('star');
const source=props();
const defs=source.match(/<defs>[\s\S]*?<\/defs>/)?.[0];
const star=[...source.matchAll(/<svg x="[^"]*" y="[^"]*" width="64" height="64">(.+?)<\/svg>/g)][index]?.[1];
if(!defs || !star) throw Error('Missing star prop');

export function starIcon(width) {
  const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${width}" viewBox="0 0 64 64" stroke-linejoin="round">${defs}${star}</svg>`;
  const icon=new Resvg(svg,{font:{loadSystemFonts:false}}).render();
  if(icon.height!==width) throw Error('Icon must be square');
  return icon.asPng();
}

export function withFavicon(template) {
  const marker = '<!--TAB_ICON-->';
  assert.equal(template.split(marker).length, 2, 'Expected exactly one icon marker');
  const uri = 'data:image/png;base64,' + starIcon(32).toString('base64');
  return template.replace(marker, '<link rel="icon" type="image/png" sizes="32x32" href="' + uri + '">');
}
