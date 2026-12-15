// Both destinations use the original drawing from props.mjs.
import { readFileSync, writeFileSync } from 'node:fs';
import { starIcon, withFavicon } from './star-icon.mjs';

function chunk(tag,data) {
  const size=Buffer.alloc(4);
  size.writeUInt32BE(8+data.length);
  return Buffer.concat([Buffer.from(tag),size,data]);
}

if (process.argv[2] === '--html') {
  const html = readFileSync(process.argv[3], 'utf8');
  const {stages} = JSON.parse(readFileSync(new URL('../stages.json',import.meta.url)));
  writeFileSync(process.argv[4], withFavicon(html.replace('/*ROOMS_PER_STAGE*/',String(stages[0].rooms.length))));
} else {
  const sizes = {icp4:16, icp5:32, icp6:64, ic07:128, ic08:256, ic09:512, ic10:1024};
  const icons = Object.entries(sizes).map(([tag, width]) => chunk(tag, starIcon(width)));
  writeFileSync(process.argv[2], chunk('icns', Buffer.concat(icons)));
}
