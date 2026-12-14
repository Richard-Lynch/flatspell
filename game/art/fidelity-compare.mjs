// Lossless 1:1 details from two runs. No interpolation or re-rendering.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { PNG } from 'pngjs';

const root = new URL('../../logs/fidelity/', import.meta.url);
const labels = [process.env.BEFORE || 'before', process.env.AFTER || 'after'];
for (const s of labels) assert.match(s, /^[a-zA-Z0-9_-]+$/);
const read = (label, path) => readFileSync(new URL(`${label}/${path}`, root));
const captures = (label, size) => {
  const log = read(label, `native-${size}/run.log`).toString();
  assert.match(log, /FLATSPELL won\b/);
  const route = log.match(/FLATSPELL capture=.+/g);
  assert(route && route.length > 0, 'Replay has no markers');
  return route;
};

for (const size of ['960x540', '1920x1080']) {
  const [original, candidate] = labels.map(label => captures(label, size));
  assert.deepEqual(original, candidate, 'Changed action, room, tick or position at ' + size);
  console.log(size, original.length, 'matching checkpoints and two wins');
}

function compare(name, source, x, y, width, height) {
  const pair = new PNG({width, height: height*2 + 4});
  pair.data.fill(255);
  for (const [i,label] of labels.entries()) {
    const screen = PNG.sync.read(read(label, source));
    assert.deepEqual([screen.width,screen.height], [1920,1080]);
    PNG.bitblt(screen, pair, x, y, width, height, 0, i*(height+4));
  }
  const file = PNG.sync.write(pair, {colorType:2, deflateStrategy:1, deflateLevel:9});
  assert(PNG.sync.read(file).data.equals(pair.data));
  assert(file.length < 500*1024, 'Use a smaller detail');
  writeFileSync(new URL(name, root), file);
  if (process.env.FIDELITY_DOCS === '1')
    writeFileSync(new URL('../../docs/' + name, import.meta.url), file);
  console.log(name, file.length, 'bytes', labels.join(' above '));
}
compare('detail-native.png', 'native-1920x1080/native-die.png', 454, 176, 716, 410);
compare('detail-web.png', 'web/1920x1080-bedroom.png', 34, 508, 716, 448);
