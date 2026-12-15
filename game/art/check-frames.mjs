// Reject a blank render pass or stale screenshot even when the simulation wins.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { PNG } from 'pngjs';

// The Bedroom's first F8 capture keeps its original 'jump' label.
const rooms = ['jump', 'lounge', 'kitchen', 'bathroom', 'balcony',
  'clockwork', 'vinyl', 'kettle', 'lagoon', 'orbit'];
let start, previousRoom, picker;
for (const name of [
  'title', 'title-saved', 'notes', 'controls', 'rooms', 'rooms-dream', 'practice', 'confirm', 'files',
  'bedroom', 'swap', 'stats', 'paused', 'sofa', 'buddy', ...rooms,
  'tap-warning', 'tap-flow', 'tap-safe', 'rail', 'rail-bounds', 'tap-bounds',
  'enemy-warn', 'enemy-hunt', 'enemy-dodge', 'die', 'missile', 'upcast', 'slide', 'slam', 'spring', 'chest', 'treasure', 'door', 'won',
]) {
  const path = new URL('../../logs/native-' + name + '.png', import.meta.url);
  const { width, height, data } = PNG.sync.read(readFileSync(path));
  const colours = new Set();
  const room = rooms.includes(name);
  const previous = room ? previousRoom : name === 'rooms-dream' ? picker : null;
  let changed = 0, differences = 0;
  for (let i = 0; i < data.length; i += 4 * 19) {
    const r = data[i], g = data[i+1], b = data[i+2];
    colours.add(((r >> 4) << 8) | ((g >> 4) << 4) | (b >> 4));
    if (start && Math.abs(start[i]-r)+Math.abs(start[i+1]-g)+Math.abs(start[i+2]-b) > 50) changed++;
    if (previous && Math.abs(previous[i]-r) + Math.abs(previous[i+1]-g)
        + Math.abs(previous[i+2]-b) > 50) differences++;
  }
  assert(colours.size > 100, name + ' has too few colours');
  if (start) assert(changed > width * height / 19 * 0.01, name + ' is stale');
  else start = data;
  if (previous) assert(differences > width * height / 19 * (room ? .1 : .025),
    name + ' repeats the previous ' + (room ? 'room' : 'picker'));
  if (name === 'rooms') picker = data;
  if (room) previousRoom = data;
  console.log(name, width, height, colours.size, 'colours');
}
