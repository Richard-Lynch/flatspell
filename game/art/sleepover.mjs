// Five 64-unit props. Keep the bedding anchored as the little cap sinks
// into the pillow, and the planted web at y=60 on both marching steps.
const ink = '#241930', cream = '#fff4c2', honey = '#ffce77';
const path = (d, fill, w = 0, edge = ink) =>
  `<path d="${d}" fill="${fill}" stroke="${w ? edge : 'none'}" stroke-width="${w}"/>`;
const line = (d, c, w) => path(d, 'none', w, c);
const oval = (x, y, rx, ry, fill, w = 0) =>
  `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${fill}" stroke="${w ? ink : 'none'}" stroke-width="${w}"/>`;
const at = (x, y, angle, art) =>
  `<g transform="translate(${x} ${y}) rotate(${angle})">${art}</g>`;
const ramp = (id, top, base) =>
  `<linearGradient id="${id}" x2="0%" y2="100%"><stop stop-color="${top}"/><stop offset="1" stop-color="${base}"/></linearGradient>`;

function cap(fill) {
  return path('M-23 0C-21 -11 -12 -18 0 -18S21 -10 23 0Q25 10 13 6Q0 2 -13 6Q-25 10 -23 0Z',fill,2.9)
    + path('M-21 1Q-3 -5 13 -2Q20 -1 16 -8Q25 6 15 5Q0 0 -15 5Q-22 7 -21 1Z','#b73255')
    + line('M-19 3Q0 -3 19 3','#ffb678',1.7)
    + at(-10,-8,-28,oval(0,0,4.8,3.7,cream))
    + oval(13,-6,2.8,2.6,cream)
    + path('M3 -12C0 -16 -5 -11 3 -6C11 -11 7 -16 3 -12Z',cream)
    + line('M-17 -7Q-14 -12 -7 -14M-3 -15H-2','#fff2c6',1.6);
}

function face(pose) {
  const eye = pose === 0
    ? oval(0,0,2.65,3.55,ink) + oval(.75,-1.3,1,1.16,'white')
    : pose === 1
      ? line('M-2.6 0Q0 2 2.6 0',ink,2.1)
      : line('M-3 -1Q0 2.8 3 -1',ink,1.9);
  return oval(-10.3,2.3,3.25,1.85,'#ff9682') + oval(10.3,2.3,3.25,1.85,'#ff9682')
    + at(-6.6,0,0,eye) + at(6.6,0,0,eye)
    + (pose === 1
      ? oval(0,2.6,2.4,3.05,ink) + oval(0,3.8,1.45,1.15,'#ff9287')
      : line('M-2.3 2.2Q0 5.6 2.3 2.2',ink,1.75));
}

function quilt(pose, fabric) {
  // The right paw reaches the chin first. The two corners settle level.
  const left = [51,47,40][pose], right = [51,41,40][pose];
  const mid = (left + right) / 2;
  const seam = `M11 ${left}Q32 ${mid+5} 53 ${right}`;
  const moon = 'M33 47A5.6 5.6 0 1 0 38 55Q30 56 33 47Z';
  return path(`${seam}Q59 ${right-1} 59 54Q58 61 49 60H15Q6 60 5 55Q5 ${left-1} 11 ${left}Z`,fabric,2.6)
    + (pose === 0 ? '' :
      line('M10 49L24 58M10 58L24 49M40 49L54 58M40 58L54 49','#216081',1.3)
      + oval(17,53.5,1.45,1.45,honey) + oval(47,53.5,1.45,1.45,honey)
      + (pose === 2 ? path(moon,honey,1.2) + path('M37 47L38 49L40 50L38 51L37 53L36 51L34 50L36 49Z',cream) : ''))
    + line(seam,ink,7.5) + line(seam,'#5ddbcc',4.6)
    + line(seam,'#caffde',1.3)
    + (pose === 0 ? '' : at(18,left+1,20,paw()) + at(46,right+1,-20,paw()));
}

function paw() {
  return oval(0,0,4,3.3,'#ffd187',1.9) + oval(0,-.9,2.9,1.7,cream);
}

function mushroom(pose) {
  const id = `sleepover-${pose}-`;
  const defs = ramp(id+'pillow','#ffdfc7','#a580c3')
    + ramp(id+'cap','#ff9264','#ed3659')
    + ramp(id+'stem','#ffcf8a','#fff4c2')
    + ramp(id+'quilt','#2fc6b3','#24668d');
  const pillow = path('M8 41C1 29 3 23 15 27Q32 19 49 27C61 23 63 29 56 41Q65 57 53 55Q32 60 11 55Q-1 57 8 41Z',
    `url(#${id}pillow)`,2.6)
    + line('M7 30Q7 34 12 36M57 30Q57 34 52 36','#fff4e0',2)
    + line('M8 41L13 39M56 41L51 39M10 50Q32 43 54 50','#996594',1.6);
  const feet = [-1,1].map(side => at(32+side*8,47,side*23,
    oval(0,0,4.5,5.5,'#ffdc98',2) + oval(.3,1,2.5,2.7,'#f69670'))).join('');
  const sleep = 'M48 11L52 10L49 15L53 14M54 5L60 4L56 11L61 10';
  return `<defs>${defs}</defs>` + pillow
    + path('M20 20Q18 28 16 36C13 48 21 49 32 49S51 48 48 36Q46 28 44 20Z',`url(#${id}stem)`,2.5)
    + at(32,[31,32.7,33.5][pose],[-3,-5,6][pose],face(pose))
    + at(32,22+pose*1.7,[-4,-6,6][pose],cap(`url(#${id}cap)`))
    + (pose === 0 ? at(17,40,-54,paw()) + at(47,40,54,paw()) + feet : '')
    + quilt(pose,`url(#${id}quilt)`)
    + (pose === 2 ? line(sleep,ink,3.8) + line(sleep,cream,1.85) : '');
}

function duck(step) {
  const id = `sleepover-duck-${step}`;
  const defs = ramp(id,'#fff78d','#ffb528') + ramp(id+'-wing','#ffe955','#ff952b');
  const gold = `url(#${id})`;
  const web = step ? '#ff9135' : '#e16438';
  const planted = at(step ? 34 : 24,0,0,
    path('M-3 45V53Q-8 54 -6 59H10Q14 56 8 54Q8 51 3 52V45Z',web,2)
    + line('M1 56H6','#ffcf69',1.6));
  const lifted = step
    ? path('M21 44L18 49Q12 46 11 50L15 56Q18 59 21 55L27 47Z','#db5b37',2.1)
    : path('M33 46L41 55Q45 57 50 53L54 48Q55 43 49 45Q48 41 43 48L39 42Z','#ff9135',2.3)
      + line('M44 52L50 47','#ffdd76',1.7);
  const body = path('M23 29C16 16 24 6 34 8Q30 3 37 4Q42 5 43 9Q51 10 51 24Q50 29 46 31C54 41 46 50 31 50C16 50 6 43 4 28Q4 24 8 26Q15 32 23 29Z',gold,2.9)
    + path('M8 33Q17 44 34 44Q43 44 47 38Q46 48 31 48Q13 48 8 33Z','#f59028')
    + line('M25 19Q26 14 32 13M36 12L37 12M9 30L12 32','#fffdd7',2.5)
    + oval(33,26.5,4.1,2.3,'#ff9874')
    + oval(41,21,3.85,4.55,ink) + oval(42,19.4,1.5,1.55,'white')
    + line('M35 13.7Q38 13.7 44 16.6',ink,2.15)
    + path('M47 24Q52 26 58 23Q62 22 60 27Q58 32 50 32Q44 32 45 27Z','#ff7a32',2.4)
    + path('M48 25.5Q54 28 59 24.5Q55 30 47 28Z','#ffc04c')
    + line('M46 27Q51 31 58 27','#903242',1.45);
  const wing = at(27,36,step ? -18 : 15,
    `<g transform="scale(${step ? -1 : 1} 1)">`
    + path('M3 -3Q0 -7 -7 -3Q-11 0 -17 -1Q-19 3 -14 5Q-14 9 -8 9Q4 10 5 2Z',`url(#${id}-wing)`,2.1,'#9a4537')
    + line('M-13 2Q-9 3 -4 -1','#fff7af',1.9) + '</g>');
  return `<defs>${defs}</defs>` + planted + lifted + at(0,step ? 0 : -1,0,body+wing);
}

export function sleepoverTiles() {
  return [mushroom(0), mushroom(1), mushroom(2), duck(0), duck(1)];
}
