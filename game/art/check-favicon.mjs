// Check the actual HTML and decode the inline PNG even in an offline tab.
import assert from 'node:assert/strict';
import { writeFile } from 'node:fs/promises';
import { PNG } from 'pngjs';
import { starIcon } from './star-icon.mjs';

export async function checkFavicon(page) {
  const link = page.locator('link[rel="icon"]');
  assert.equal(await link.count(),1);
  const src = await link.getAttribute('href');
  assert.match(src, /^data:image\/png;base64,/);
  const png = Buffer.from(src.split(',')[1],'base64');
  assert(png.equals(starIcon(32)), 'Tab icon differs from the 32px Finder icon');
  const {data} = PNG.sync.read(png);
  assert.equal(data[3],0, 'Expected a transparent corner');
  assert.equal(data[(16 * 32 + 16) * 4 + 3],255,'Expected an opaque centre');
  const sizes = await link.evaluate(async el => {
    const image = new Image();
    image.src = el.href;
    await image.decode();
    return [image.naturalWidth, image.naturalHeight];
  });
  assert.deepEqual(sizes,[32,32]);
  await writeFile(new URL('../../logs/web-favicon.png',import.meta.url), png);
  console.log('Decoded gold star favicon in Chrome.');
}
