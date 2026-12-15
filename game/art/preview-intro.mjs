// Build a captioned contact sheet from the just-verified native captures.
// The captures are 1200 × 675. Review each at the game's 480 × 270 logical size.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { Resvg } from '@resvg/resvg-js';
import { PNG } from 'pngjs';

const {beats} = JSON.parse(readFileSync(new URL('../opening.json', import.meta.url), 'utf8'));
const logs = new URL('../../logs/', import.meta.url);
const width = 480, height = 270, gap = 8;
const gridW = 2 * width + 3 * gap;
const gridH = Math.ceil(beats.length / 2) * (height + gap) + gap;
const frames = beats.map(({id}, i) => {
  const file = readFileSync(new URL('native-intro-' + (i+1) + '.png', logs));
  const image = PNG.sync.read(file);
  assert.equal(image.width, 1200, id);
  assert.equal(image.height, 675, id);
  const x = gap + i % 2 * (width + gap);
  const y = gap + Math.floor(i/2) * (height + gap);
  return `<image x="${x}" y="${y}" width="${width}" height="${height}" xlink:href="data:image/png;base64,${file.toString('base64')}"/>`;
});
const svg = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="${gridW}" height="${gridH}">
  <rect width="100%" height="100%" fill="#130d23"/>${frames.join('')}</svg>`;
const pixels = new Resvg(svg, {font:{loadSystemFonts:false}}).render().asPng();
assert(pixels.length > 20000 * beats.length, 'Check storyboard captures');
writeFileSync(new URL('intro-board.png',logs), pixels);
console.log('Rendered', beats.length, 'opening shots in logs/intro-board.png');
