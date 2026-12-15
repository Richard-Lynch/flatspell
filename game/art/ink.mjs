// All measurements are in the 48-unit actor cell. The shared rim is baked last.
export const ink = '#24152e';
export const ivory = '#fff9e8';
export const shape = (d, fill, width = .92, colour = ink) =>
  `<path d="${d}" fill="${fill}" stroke="${width ? colour : 'none'}" stroke-width="${width}"/>`;
export const paint = (d, fill) => shape(d,fill,0);
export const pen = (d, colour = ink, width = .62) => shape(d,'none',width,colour);
export const dot = (x, y, rx, ry, fill, width = 0, colour = ink) =>
  `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${fill}" stroke="${width ? colour : 'none'}" stroke-width="${width}"/>`;
export const move = (t, art) => `<g transform="${t}">${art}</g>`;
export const place = (x, y, a, art, w = 1, h = w) =>
  move(`translate(${x} ${y}) rotate(${a}) scale(${w} ${h})`, art);
