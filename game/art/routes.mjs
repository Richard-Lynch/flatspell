// Make a single portable editor. Crop just the sprites needed for the map.
import assert from 'node:assert/strict';
import {lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync} from 'node:fs';
import {PNG} from 'pngjs';
import {withFavicon} from './star-icon.mjs';

const url = path => new URL(path, import.meta.url);
const json = path => JSON.parse(readFileSync(url(path), 'utf8'));
const levels = readdirSync(url('../levels/')).filter(name => name.endsWith('.json'))
  .sort().map(name => json('../levels/' + name));
const payload = readFileSync(0,'utf8');
assert(payload.trim(), 'No checked paths supplied. Run make paths.');
const {encounters, preview} = JSON.parse(payload);
if (preview) {
  for (const [room,group] of Object.entries(encounters.rooms)) {
    for (const [key,path] of Object.entries(group.paths)) {
      const ticks = preview[room]?.[key], spawn = path.points[0];
      assert(ticks?.length > 1 && ticks.every(p => p.length === 2 && p.every(Number.isFinite)) &&
        [ticks[0],ticks.at(-1)].every(([x,y]) => x === spawn.x && y === spawn.y),
        'Missing or incomplete patrol cycle for ' + room + ' / ' + key);
    }
  }
}
const atlas = json('../assets/atlas.json');
const clips = Object.fromEntries(atlas.actors.filter(a => a.role === 'enemy').map(a =>
  [a.id, {name:a.name, ...a.clips[0]}]));
const wanted = new Set(['star','floor','box','books','table','cushion','shelf',
  'fixtures-cap-1','fixtures-steam-1','fixtures-arc-1','fixtures-spill-1',
  'loot-chest-1','loot-nug-1','loot-star-1','loot-heart-1','loot-magnet-1',
  ...Object.values(clips).flatMap(c => c.frames)]);
if (levels.some(level => level.routes?.length)) {
  for (const name of ['bookstep','stitch','handle','trail','checkpoint']) wanted.add(name);
}
// A still frame is enough to identify a timed hazard. Older maps need none.
for (const {hazards} of levels) {
  for (const {kind} of hazards) {
    if (typeof kind === 'string') continue;
    const parts = kind?.tap ? ['faucet','droplet','cascade','splash']
      : kind?.rail ? ['conduit','rail-spark'] : null;
    assert(parts,'Unknown hazard in the route preview');
    for (const part of parts) wanted.add('fixtures-'+part+'-1');
  }
}
const images = {};
for (const sheet of atlas.sheets) {
  const frames = sheet.frames.filter(f => wanted.has(f.name));
  if (!frames.length) continue;
  const source = PNG.sync.read(readFileSync(url('../assets/' + sheet.file)));
  for (const {name,rect:[x,y,width,height]} of frames) {
    const tile = new PNG({width,height});
    PNG.bitblt(source,tile,x,y,width,height,0,0);
    images[name] = 'data:image/png;base64,' + PNG.sync.write(tile).toString('base64');
    wanted.delete(name);
  }
}
assert.equal(wanted.size,0,'Missing sprite ' + [...wanted].join(', '));
const template = withFavicon(readFileSync(url('routes.html'),'utf8'));
const data = JSON.stringify({levels,encounters,clips,images,preview}).replaceAll('<','\\u003c');
const marker = '<!--ROUTE_DATA-->';
assert.equal(template.split(marker).length,2);
const dir = url('../../data/routes/');
const output = new URL('index.html',dir);
for (const folder of [url('../../data'),url('../../data/routes')]) {
  const stat = lstatSync(folder,{throwIfNoEntry:false});
  assert(!stat || stat.isDirectory(),'Unsafe output directory');
}
const stat = lstatSync(output,{throwIfNoEntry:false});
assert(!stat || (stat.isFile() && stat.nlink === 1),'Unsafe route export');
mkdirSync(dir,{recursive:true});
writeFileSync(output,template.replace(marker,()=>data));
console.log('Open data/routes/index.html to edit enemy paths offline.');
