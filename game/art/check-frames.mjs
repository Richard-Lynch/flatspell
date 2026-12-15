// Reject a blank render pass or stale screenshot even when the simulation wins.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { PNG } from 'pngjs';

let start, previousRoom;
for (const name of [
  'title', 'notes', 'controls', 'rooms', 'practice', 'confirm', 'files', 'bedroom', 'swap', 'stats', 'paused', 'jump', 'sofa', 'buddy', 'lounge', 'kitchen', 'bathroom', 'balcony',
  'tap-warning', 'tap-flow', 'tap-safe', 'rail', 'rail-bounds', 'tap-bounds',
  'enemy-warn', 'enemy-hunt', 'enemy-dodge', 'die', 'missile', 'upcast', 'slide', 'slam', 'spring', 'chest', 'treasure', 'door', 'won',
]) {
  const path = new URL('../../logs/native-' + name + '.png', import.meta.url);
  const { width, height, data } = PNG.sync.read(readFileSync(path));
  const colours = new Set();
  const room = ['kitchen', 'bathroom', 'balcony'].includes(name);
  let changed = 0, newRoom = 0;
  for (let i = 0; i < data.length; i += 4 * 19) {
    const r = data[i], g = data[i+1], b = data[i+2];
    colours.add(((r >> 4) << 8) | ((g >> 4) << 4) | (b >> 4));
    if (start && Math.abs(start[i]-r)+Math.abs(start[i+1]-g)+Math.abs(start[i+2]-b) > 50) changed++;
    if (room && previousRoom && Math.abs(previousRoom[i]-r) + Math.abs(previousRoom[i+1]-g)
        + Math.abs(previousRoom[i+2]-b) > 50) newRoom++;
  }
  assert(colours.size > 100, name + ' has too few colours');
  if (start) assert(changed > width * height / 19 * 0.01, name + ' is stale');
  else start = data;
  if (room) {
    if (previousRoom) assert(newRoom > width * height / 19 * 0.1, name + ' repeats the previous room');
    previousRoom = data;
  }
  console.log(name, width, height, colours.size, 'colours');
}
