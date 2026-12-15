// Lossless RGB encoding of the opaque in-game capture for the README.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { PNG } from 'pngjs';

const service = process.argv.includes('--service');
const slot = process.argv.includes('--slot');
const rooms = process.argv.includes('--rooms');
const web = slot || service || process.argv.includes('--web');
const { beats } = JSON.parse(readFileSync(new URL('../opening.json',import.meta.url),'utf8'));
function preview(name) {
  let capture = name;
  if (name.startsWith('intro') && name !== 'intro-play') {
    const shot = ({intro:'bedside','intro-small':'tiny'})[name] ?? name.slice(6);
    const index = beats.findIndex(b => b.shot === shot);
    assert(index >= 0,'Missing preview shot ' + shot);
    capture = 'intro-' + (index + 1);
  }
  const source = new URL(`../../logs/${web || name.startsWith('web-') || name === 'paths' ? '' : 'native-'}${capture}.png`, import.meta.url);
  const frame = PNG.sync.read(readFileSync(source));
  for (let i = 3; i < frame.data.length; i += 4) assert.equal(frame.data[i], 255);
  const encodings = [0, 1, 3].map(deflateStrategy =>
    PNG.sync.write(frame, {colorType: 2, deflateStrategy, deflateLevel: 9}));
  const output = encodings.sort((a,b)=>a.length-b.length)[0];
  assert(output.length < 500*1024, 'Source capture exceeds the documentation size budget');
  assert(PNG.sync.read(output).data.equals(frame.data));
  writeFileSync(new URL(`../../docs/${name}.png`,import.meta.url), output);
  console.log('Verified lossless preview,', name, output.length, 'bytes');
}

const captures = process.argv.includes('--stages')
  ? ['rooms-dream','clockwork','lagoon','orbit','web-vinyl','web-kettle','web-won']
  : rooms ? ['rooms', 'bathroom', 'balcony', 'won', 'web-bathroom', 'web-balcony']
  : process.argv.includes('--enemies') ? ['paths', 'enemy-warn', 'enemy-hunt', 'enemy-dodge'] : slot ? ['web-local-slot'] : service ? ['service-title', 'service-book', 'web-local-saved', 'web-local-saved-small'] : web ? ['web-strike', 'web-strike-up'] : ['bedroom', 'title', 'notes', 'rooms', 'controls', 'swap', 'tap-warning', 'tap-flow', 'tap-safe', 'tap-bounds', 'rail', 'rail-bounds', 'talk', 'talk-next', 'intro', 'intro-snooze', 'intro-melt', 'intro-small', 'intro-duck', 'intro-stars', 'intro-play', 'strike', 'strike-up', 'strike-down'];
for (const name of captures) preview(name);
