// Flatspell character drawings. All coordinates are in logical pixels.
import { atlas } from './layout.mjs';
import { brushBuddy } from './buddy.mjs';
import { sample } from './motion.mjs';
import { magic } from './magic.mjs';
import { melee, swingPose } from './melee.mjs';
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

const richie = {
  light: '#434056', mid: '#1d1b29', shadow: '#100f1a', rib: '#f88232',
  hand: '#ffbe8b', hair: '#523037', jeans: '#4c4469', shade: '#343052',
};
const iulia = {
  light: '#fffad3', mid: '#ffe581', shadow: '#f2a641', rib: '#29c8b6',
  hand: '#ffca99', hair: '#ed5824', jeans: '#15adad', shade: '#147286',
};

function daisy(x, y, size) {
  return group(`translate(${x} ${y}) scale(${size})`,
    path('M-.83 -1.23A.88 .95 0 1 1 .83 -1.23A.95 .88 0 1 1 1.4 0A.95 .88 0 1 1 .83 1.23A.88 .95 0 1 1 -.83 1.23A.95 .88 0 1 1 -1.4 0A.95 .88 0 1 1 -.83 -1.23Z', cream, .4) +
    oval(0, 0, .83, .83, '#ffab21'));
}

function eyes(p, expression) {
  if (expression === 'ouch') return line('M-.3 -.4 2.3 .9 0 2.3M8.7 -.4 6.5 .9 9 2.4', ink, 1.15);
  const focus = expression === 'focus';
  const closed = expression === 'blink' || expression === 'laugh';
  const raise = ['fall','bright','laugh','side'].includes(expression);
  const iris = p === richie ? '#5795b3' : '#69362e';
  const eye = (far) => {
    const lashes = p === iulia ?
      line(far ? 'M1.42 -.17 2.37 -1.2M1.7 -.85 2 -1.85' : 'M-1.45 -.18 -2.7 -1.3M-1.68 -.7 -2.06 -1.79',ink,.59) : '';
    if (closed || (!far && expression === 'wink')) {
      return line(expression === 'blink' ? 'M-1.71 .17Q0 1.44 1.77 .22' : 'M-1.8 .84Q-.1 -1.57 1.8 .68',ink,.94) + lashes;
    }
    const dx = expression === 'side' ? -.92 : expression === 'fall' ? -.1 : .33;
    const dy = expression === 'bright' ? -.31 : expression === 'fall' ? .43 : .06;
    return oval(0,0,2,2.18,cream,.5) + at(dx,dy,0,
      oval(0,0,1.59,1.88,iris,.34) +
      oval(.17,-.24,1.18,1.47,ink) +
      (expression === 'bright' ? paint('M0 -1.78 .49 -.7 1.55 -.31 .49 .17 0 1.32 -.49 .17 -1.55 -.31 -.49 -.7Z',cream)
        : oval(.64,-.95,.58,.58,cream))) + lashes;
  };
  const brow = focus ? 'M-1.4 -3.1 2.7 -2.1M6.4 -2.3 8.6 -3.1'
    : raise ? 'M-1.5 -2.7Q.2 -4.29 2.55 -3.15M6 -3Q7.2 -4.1 8.6 -3.05'
    : 'M-1.5 -2.6Q0 -3.5 2.7 -2.9M6.2 -2.7Q7.5 -3.4 8.4 -2.8';
  const y = p === richie ? .86 : 1.36;
  return at(1,y,p === iulia ? -8 : 0,eye(false)) +
    at(7.44,y-.16,0,group('scale(.79 .95)',eye(true))) +
    at(0,y-.83,0,line(brow, p === richie ? richie.hair : '#723336', p === richie ? 1.05 : .71));
}

function expressionMouth(expression, mouths, lift) {
  if (expression === 'laugh' || expression === 'bright') {
    return at(4.5,lift,0,path('M-2.93 -.84Q0 -.16 2.8 -1Q2.53 2.13 -.22 1.98Q-2.37 1.82 -2.93 -.84Z','#552237',.58) +
      paint('M-1.81 .83 Q0 -.16 1.44 1 Q0 2.34 -1.81 .83Z','#fc7a84') +
      line('M-2.2 -.49Q-.1 .24 2.17 -.57',cream,.52));
  }
  if (expression === 'side') return mouths.fall;
  return mouths[expression] ?? mouths.smile;
}

function face(p, expression) {
  return path('M-8 -1Q-7 -8 1 -8Q9 -8 9.25 1L9.1 2.7Q10.2 6.8 4 7.85Q-3 8.7 -6 5.4L-8 3Z', '#ffdbb2') +
    paint('M-7 -3Q-4 -4 5 -5L-3 -2Q-4 7 5 7.3Q-7 9 -7 -3Z', p.hand) +
    oval(4.9, 3.12, .85, .41, '#e98462') +
    oval(-1.4, 3.68, 1.86, 1.04, '#ff9f84') +
    eyes(p, expression);
}

function richieHead(expression) {
  const smiles = {
    ouch: path('M2.4 6.5Q3.5 4.4 6.3 6.3L6.2 6.8Z', cream, .52),
    focus: line('M3.42 6.23Q4.83 6.55 6.71 5.57', '#fec597', .67),
    fall: oval(4.7, 6, .86, 1.02, ink, .45),
    smile: path('M2.3 5.4Q4.2 5.95 6.9 5Q5.2 8 2.3 5.4Z', cream, .47),
  };
  const beard = path('M-6 -1L-4 -.5Q-3 3 -.3 3.88Q2.1 5 4 3.36Q6 4.1 9 3.25Q9 7.4 6.55 8.57L6.68 9.1Q2.1 11.6 -.9 9.28Q-5.8 8 -6 -1Z', '#703830', .94) +
    paint('M-3.8 4Q-2.1 6 -1.2 6Q-1.8 5.7 -.9 5.1Q.8 8.2 3.4 8.2Q6.33 8.3 8.3 6.3Q4 12 -2 8Z', '#482733') +
    line('M-3 4.5Q-2.7 6 -1.6 6.4M-1.14 6.95l.6 .45M7.7 6.7l-.6 .66', '#c57640', .59) +
    paint('M.35 5Q1.4 5.15 2.65 4.18Q3.6 3.3 4.91 4Q6.02 3.22 7.34 4.25L8.6 4.9Q7.35 6 5 4.98Q2.1 6.64 .35 5Z', '#42212b') +
    expressionMouth(expression, smiles, 6);
  const glasses = line('M-5 .03 -2.13 .22M4.05 .45Q4.66 -.1 5.26 .5', '#352035', .81) +
    oval(1, .93, 3.12, 3.02, 'none', .65) + oval(7.56, .73, 2.43, 2.89, 'none', .65) +
    line('M-.45 3.57Q1 4.31 2.41 3.62M6.76 3.42Q8 4 9.1 2.87', '#a4afc2', .4) +
    line('M-1.9 .11Q-1.45 -1.36 -.38 -1.71M5.55 -.4Q6 -1.6 7.08 -1.97', '#fff4cc', .49);
  const quiff = path('M-7 3.25Q-10.2 2.25 -9.1 -3Q-10 -6 -7 -7.1Q-5.8 -10 -2 -9Q1 -12 5.6 -10Q8.2 -10 8.9 -7Q10 -4.55 7.43 -3.67Q8 -5.97 5.43 -6.2Q6.1 -3.8 3.53 -3.31Q4.25 -4.7 2.1 -5.6Q-2 -4.32 -4.53 -4.2L-5.07 .7Z', richie.hair) +
    paint('M-8.77 -2.47Q-7.16 -4 -5 -3.64L-5.4 .17 -8.1 1.02Z', '#8e5340') +
    paint('M-7 -6Q-4.2 -9.28 -.3 -8.64Q3.52 -11.5 6.67 -8.48Q2.89 -9.02 1 -7.32L1.35 -8.1Q-1.2 -6.75 -4.87 -6.1L-3.71 -7.25Z', '#a66139') +
    line('M-5.45 -7.35Q-4 -8.29 -2.18 -8.36M.7 -9Q2.5 -9.95 3.95 -9.58', '#e89554', .63);
  return face(richie, expression) + quiff + beard +
    path('M-4 1C-6.2 -2 -9 2.77 -5.5 4.1L-4.06 4.4', richie.hand, .93) +
    line('M-6 1.27Q-5.01 1.12 -4.98 2.19', '#c36654', .63) + glasses;
}

// The back locks follow the head and drift out behind Iulia as she runs.
function waves(sway = 0) {
  const locks = path('M-3 -3Q-6 -1.82 -5 2.2C-3.32 6 -8 4.41 -6.65 9.61Q-6 12 -8.1 12.6Q-6.7 15 -3.3 13.8Q-1 17.48 2.27 15.61Q.86 15.23 1.71 13Q6 13 6 8.4L3 -1Z', '#b43224') +
    paint('M-4 1C-1.35 7 -8.1 6 -5.71 10.87Q-5 12 -6.39 12.91Q-2.33 12.28 -4 9.25C-5.66 6.5 1.5 5.28 -4 1ZM0 4C.77 9.05 -6.2 11.09 -.56 15Q-1.99 12.63 .36 9.51Q1.78 7.3 0 4Z', '#ff7533') +
    line('M-5.34 7.45Q-6.65 8.32 -5.66 10.25', '#ffa449', .87);
  return at(-5, -.6, sway, locks);
}

function iuliaHead(expression) {
  const mouths = {
    ouch: path('M2.6 6.3Q4 3.8 6.4 5.6L6.2 6.3Z', cream, .65),
    focus: line('M3.16 5.54 5.79 5.18'),
    fall: oval(4.48, 5.54, .93, 1.11, ink),
    smile: path('M2.48 5.05Q4.26 5.64 6.48 4.83Q5 7.72 2.48 5.05Z', '#e85e63', .55),
  };
  const bangs = path('M-5.1 2.86Q-12.6 1.67 -8.45 -5.1Q-5.57 -11 2.65 -8.66Q8.77 -10 10 -3.25Q10.4 -1 9.25 -.11Q7.83 -3.7 3.06 -5.56Q.25 -2.18 -4 -1.15Q-3.23 .04 -4.55 2.05Z', iulia.hair, 1.09) +
    paint('M-8 -3C-7 -7 -2 -9 1.75 -7.4Q-2.32 -7.5 -4.38 -4.65L-4.54 -5.64Q-6.85 -4.74 -8 -3Z', '#ffad41') +
    line('M-6.21 -5.69Q-3.91 -7.7 -1.2 -7.77M4.21 -7.7Q7.14 -7.67 8.15 -5.33', '#ffe088', .78) +
    line('M-4.52 -2.76Q-.53 -3.38 1.36 -5.45M3.23 -7.21Q4.28 -5.93 6.54 -5.27', '#b83522', .68);
  return face(iulia, expression) + expressionMouth(expression, mouths, 5.49) + bangs +
    path('M-4.33 2Q-7.11 .16 -7.05 3.01Q-7.1 5.2 -4.51 5.13', iulia.hand, .88) +
    path('M-8.5 -1C-10 1 -8 2 -9.4 5C-11 9 -7 11 -8.3 12Q-4.9 11.55 -6.88 7.37C-8.7 4.1 -4.31 3.39 -6.04 -.61', iulia.hair, .82) +
    line('M-8.62 5.05Q-9.77 7.7 -8 9.14', '#ffac44', .8) +
    oval(-4.93, 4.93, 1.48, 1.68, '#ffcd21', .51) +
    oval(-4.93, 4.93, .69, .87, '#ad3c21') +
    line('M-6.06 4.52L-5.76 4.12', cream, .53) +
    daisy(-6.16, -.55, 1.2);
}

// Limb joints use the centreline of the cell as x=0. Y is measured from the top.
function leg(p, near, hip, [kx, ky, x, y, angle]) {
  const hipX = near ? -3.3 : 3.1;
  const d = `M${hipX} ${hip - 1}L${kx} ${ky}L${x} ${y}`;
  const shoe = p === richie
    ? path('M-2.8 -1.45Q-.6 -.53 1.75 -1.5L3 .21Q5.94 .16 5.7 2.8Q4.8 3.9 -2.97 3.58Z', near ? '#fffcf4' : '#e6e2eb', 1)
      + paint('M-2.48 -.56L-1.45 .13 -1.05 1.36 -2.51 1.3Z', '#afa8be')
      + path('M-2.8 1.6Q3.18 2 5.65 1.28L5.7 3.03Q4.8 3.92 -2.97 3.65Z', near ? '#ff7820' : '#ed5917', .47)
      + line('M-2.3 2.1H2.71', '#ffc063', .35) + line('M.1 -.15 1.34 -.55M.92 .78 2.12 .37', '#9996ab', .43)
    : path('M-2.5 -1L1.7 -1Q2.1 .7 3.5 .65Q5.6 .8 5.1 3.5L-2.6 3.5Z', near ? p.mid : p.shadow, 1)
      + line('M-2 2.5H4.45', cream, 1.05) + line('M.6 .45l1.1 -.37', cream, .68);
  return line(d, ink, 6.4) + line(d, near ? p.jeans : p.shade, 4.35) +
    (near ? line(`M${hipX - 1.5} ${hip}L${kx - 1.5} ${ky}`, p === richie ? '#9374b6' : '#78fdea', .95) : '') +
    at(x, y, angle, shoe);
}

function arm(p, near, hip, lean, [ex, ey, x, y, gesture]) {
  const a = lean * Math.PI / 180;
  const sx = (near ? -4.1 : 4.1) * Math.cos(a) + 6 * Math.sin(a);
  const sy = hip - 6 * Math.cos(a) + (near ? -4.1 : 4.1) * Math.sin(a);
  const angle = Math.atan2(y - ey, x - ex);
  const endX = x - Math.cos(angle) * 1.65;
  const endY = y - Math.sin(angle) * 1.65;
  const d = `M${sx} ${sy}L${ex} ${ey}L${endX} ${endY}`;
  const hand = gesture === 'cast'
    ? path('M-1 -1Q.5 -4 1.2 -3.4L1 -1.6Q3.9 -3 4 -2L2 -.55Q5 -.5 4 .5L1.9 .8Q3.8 2.5 2 2.4L.5 1.8 -1 1.6Z', p.hand, .86)
    : path('M-1.6 -1.3Q-.2 -3 1.5 -1.4Q2.7 1.4 .9 1.85Q-.8 2.6 -1.6 1.2Z', p.hand, .92);
  const tee = `M${sx} ${sy}L${ex} ${ey}`;
  return line(d, ink, 6.5) + line(d, p === richie ? (near ? p.hand : '#da895f') : near ? p.jeans : p.shade, 4.45) +
    line(tee, near ? p.mid : p.shadow, 4.55) +
    line(`M${sx - 1} ${sy} L${ex - 1} ${ey}`, near ? p.light : p.mid, 1.05) +
    at(x, y, angle * 180 / Math.PI,
      hand + (p === iulia && gesture === 'cast' ? oval(3.21,-2,.6,.43,'#50e7b1') + oval(3.44,.17,.5,.36,'#47c994') : '') + path('M-3.2 -2.4H-1.15V2.35H-3.2Z', p.rib, .7));
}

function outfit(p) {
  if (p === richie) {
    return path('M-6 -9Q0 -13 6 -9Q8 -5 7.5 0Q5.45 2.38 -7.3 1Z', p.mid) +
      line('M-6 -.85Q-.56 .64 6.88 -.92', p.shadow, 1.72) +
      line('M-4.57 -8.77 5.78 -.65', '#130e1c', 2.38) +
      line('M-4.57 -8.77 5.78 -.65', '#845040', 1.1) +
      line('M-5.7 -2.4L-3.3 -3.7M-.4 -.5L-2.82 -.98', '#383547', .7) +
      at(4.07, -.96, 11,
        path('M-3.33 -2.57H3.67V1.87Q3.43 3 -3.18 2.61Z', '#b36334', .88) +
        path('M-3.4 -2.7H3.6V-.5Q1 .97 -3.41 -.1Z', '#ffbc6a', .67) +
        line('M.36 -.4V.76', '#ffe6a0', .89));
  }
  return path('M-5 -8Q0 -10 4.5 -8Q8 -5 6.24 -3L7 0Q-.58 2.34 -6.78 -.1L-5.4 -4Z', p.mid) +
    line('M-5.65 -1.44Q-2 .04 5.82 -.99', p.shadow, 1.08) +
    daisy(2, -3.64, .96);
}

function player(p, [hip, lean, tilt, expr, frontLeg, backLeg, frontArm, backArm, sway]) {
  const head = p === richie ? at(0, -17.5, tilt, richieHead(expr)) : at(0, -14.8, tilt, iuliaHead(expr));
  const hair = p === iulia ? at(0, hip, lean, at(0, -14.8, tilt, waves(sway))) : '';
  return hair + leg(p, false, hip, backLeg) + arm(p, false, hip, lean, backArm) +
    leg(p, true, hip, frontLeg) +
    at(0, hip, lean, outfit(p) + head) +
    arm(p, true, hip, lean, frontArm);
}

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
        const joints = name.startsWith('swing') ? swingPose(name,i,actor.id)
          : sample(name,i,keys.length,actor.id);
        const pose = player({richie,iulia}[actor.id], joints);
        // Keep the trailing hair and extended shoe inside this frame even at full speed.
        return name==='slide' ? group('translate(1.1 0) scale(.84 1)',pose) : pose;
      });
    });
  }
}

export function actors({meta}) {
  const defs = ramp('dust', '#f5dfff', '#947ed2') + ramp('plum', '#ffb2d3', '#ff5989')
    + ramp('fur','#fffefb','#f9f6ed') + ramp('tuft','#fffefb','#f4f0e7');
  const sheet = meta.frames.map(({name,rect:[x,y,w]}) =>
    group(`translate(${x+w/2} ${y}) scale(${w/48})`,frames.get(name)())).join('');
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${meta.size[0]}" height="${meta.size[1]}"
    stroke-linecap="round" stroke-linejoin="round"><defs>${defs}</defs>${sheet}</svg>`;
}
