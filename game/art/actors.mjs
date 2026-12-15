// Flatspell character drawings. All coordinates are in logical pixels.
import { atlas } from './layout.mjs';
import { brushBuddy } from './buddy.mjs';
import { figure } from './figure.mjs';
import { magic } from './magic.mjs';
import { melee } from './melee.mjs';
import { objectArt } from './objects.mjs';
import { skyTiles } from './sky.mjs';
import { sleepoverTiles } from './sleepover.mjs';
const ink = '#251532';
const cream = '#fffae4';
const path = (d, fill, weight = 1.15, stroke = ink) =>
  `<path d="${d}" fill="${fill}" stroke="${weight ? stroke : 'none'}" stroke-width="${weight}"/>`;
const paint = (d, fill) => path(d, fill, 0);
const line = (d, stroke = ink, weight = .75) => path(d, 'none', weight, stroke);
const oval = (x, y, rx, ry, fill, weight = 0) =>
  `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${fill}" stroke="${weight ? ink : 'none'}" stroke-width="${weight}"/>`;
const group = (transform, image) => `<g transform="${transform}">${image}</g>`;
const at = (x, y, angle, image) => group(`translate(${x} ${y}) rotate(${angle})`, image);
const ramp = (id, a, b) => `<linearGradient id="${id}" x2="20%" y2="100%">
  <stop stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>`;

function dust(frame) {
  const [y, sx, sy, tilt] = [
    [36,.88,1.16,-23], [37,.94,1.05,-10], [38,1,.94,15], [37,.98,1,21],
    [40,1.16,.72,10], [38,1,1,0], [38.4,1.04,.94,4], [39,1.1,.85,-9],
  ][frame];
  const ear = path('M-2 0Q0 -3 -3 -8Q-3 -10 -.9 -9Q3 -6 2 0Z', '#a191df') +
    line('M.55 -1Q.55 -5 -.9 -6.5', '#654894', 1.5);
  const fluff = path('M-7 -4Q-5 -8 0 -6Q4 -8 6 -4Q11 -5 10 0Q13 3 9 5Q9 8 4 7Q1 9 -3 7Q-8 9 -8 5Q-13 5 -10 1Q-12 -3 -7 -4Z', 'url(#dust)');
  const glare = path('M-1 -1Q1 1 4 1Q3 4 1 3Q-1 2 -1 -1Z', '#ffdc49', .55) +
    oval(.5, .55, .5, .5, cream);
  return group(`translate(0 ${y}) scale(${sx} ${sy})`,
    at(-2, -4, -29 + tilt, ear) + at(3, -4, 21 + tilt, ear) +
    oval(-11, -1.2, 2.1, 2.4, '#c8bafb', .95) +
    oval(-13, 3, .88, .86, '#9681d9', .65) + fluff +
    line('M-9.3 0Q-10 -2 -7 -2Q-6 -5 -3 -4', '#eee4ff', .95) +
    path('M-4 0Q-5 -3 1 -2Q4 0 7 -2Q10 -3 9 2Q10 5 5 5Q-4 6 -4 0Z', '#332041', .85) +
    at(-2, -.9, 0, glare) + group('translate(8.35 -.9) scale(-.85 1)', glare) +
    paint('M2.3 3H5L4.2 5.4 3.7 4.3 3.2 5.4Z', cream));
}

function moth(frame) {
  const [y, near, far] = [
    [37,12,2],[37,-6,12],[37,-25,26],[35.7,-48,48],
    [34.5,-62,53],[35,-41,36],[36,-18,17],[36.6,4,8],
  ][frame];
  const wing = path('M0 1Q-5 6 -10 4Q-12 2 -9 0Q-15 -6 -12 -10Q-6 -11 0 -1Z', 'url(#plum)') +
    paint('M-11 -8Q-6 -7 -.9 -.75Q-7 1 -11 -8Z', '#b84bb8') +
    line('M-10 -8Q-7 -7 -5 -5', '#ffede9', .85) +
    oval(-7.3, -3.5, 1.7, 1.7, '#632371', .67) + oval(-7.2,-3.6,.86,.86,'#ffea7f') +
    oval(-8, 2.1, .85, .85, '#9e2986');
  return group(`translate(0 ${y})`,
    group(`translate(4 0) rotate(${far}) scale(-.85 .94)`, wing) +
    at(0, 0, near, wing) +
    line('M1 -3Q1 -8 -3 -8M5 -2Q7 -8 10 -7', ink, 1.15) +
    oval(-3,-8,1.2,1.2,'#ffeda4',.65) + oval(10,-7,1.2,1.2,'#ffeda4',.65) +
    path('M-4 3Q-6 10 2 7L6 3Z', '#9d47a5') +
    path('M-4 1Q-6 6 -2 5Q0 9 3 5Q8 7 8 2Z', '#ffc353') +
    path('M-2 -3Q4 -7 8 -3Q12 2 7 3Q2 5 -2 2Q-4 1 -2 -3Z', '#492551') +
    oval(1,0,2.15,2.25,'#83ffde',.6) + oval(7.1,-.25,1.57,2.1,'#83ffde',.6) +
    oval(1.6,.2,.62,1.25,ink) + oval(7.6,-.05,.59,1.24,ink) +
    line('M-1 -3 3 -1.7M6 -2 8 -3.4', ink, 1.05));
}

function wisp(t) {
  const lean=Math.sin(t*Math.PI*2)*4;
  const face=path('M-9 -2Q-11 -9 -3 -8Q6 -9 10 -5Q14 2 6 6Q-8 9 -9 -2Z','#552653',1.1)
    +line('M-6 -1Q-4 -2 -2 0M4 -1L7 -2','#fffad7',2)
    +paint('M0 2Q4 5 6 1L4 5Z','#ffc066');
  return at(0,37,0,
    path(`M-8 7Q-16 0 -12 -11Q-12 -5 -9 -6Q-1 -12 ${-6+lean} -21Q3 -18 4 -12Q8 -11 ${10+lean} -16Q14 -11 12 -3Q12 11 -8 7Z`,'#e94e73')
    +paint(`M-7 3Q-11 -2 -5 -7Q-2 -10 ${-3+lean} -15Q3 -13 3 -6Q11 -12 9 1`,'#ffa44c')
    +face+line('M-8 5Q-3 7 8 5','#ffc479',1.3)+oval(15,-11+lean,1.2,1.6,'#ffb05f',.45));
}

const [awake, dozy, asleep, clock, soft, melted] = skyTiles();
const [pillow, blanket, tucked, left, right] = sleepoverTiles();
const bedtime = {
  moon:[awake,dozy,asleep], melt:[clock,soft,melted],
  quilt:[pillow,blanket,tucked], waddle:[left,right],
};
const frames = new Map();
for (const actor of atlas.actors) {
  for (const {name,frames:keys} of actor.clips) {
    keys.forEach((key,i) => {
      frames.set(key, () => {
        if (actor.role === 'effect') {
          const picture = actor.id==='bedtime' ? bedtime[name][i]
            : actor.id==='melee' ? melee(name,i)
            : actor.id==='magic' ? magic(name,i,keys.length) : objectArt(actor.id,name,i,keys.length);
          return group('translate(-24 0) scale(.75)',picture);
        }
        if (actor.id === 'wisp') return wisp(i/keys.length);
        if (actor.id === 'bunny') return dust(i);
        if (actor.id === 'moth') return moth(i);
        if (actor.id === 'brush-buddy') return brushBuddy(name,i,keys.length);
        return figure(actor.id,name,i,keys.length);
      });
    });
  }
}

export function actors({meta}) {
  const defs = ramp('dust', '#f5dfff', '#947ed2') + ramp('plum', '#ffb2d3', '#ff5989');
  const sheet = meta.frames.map(({name,rect:[x,y,w]}) =>
    group(`translate(${x+w/2} ${y}) scale(${w/48})`,frames.get(name)())).join('');
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${meta.size[0]}" height="${meta.size[1]}"
    stroke-linecap="round" stroke-linejoin="round"><defs>${defs}</defs>${sheet}</svg>`;
}
