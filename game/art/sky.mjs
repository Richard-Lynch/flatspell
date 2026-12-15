// Six 64 × 64 props for the opening. Keep the disc and the snooze button
// on their marks so that a glance, a fingertip and a blink can line up.
const ink = '#241930';
const light = '#fffbdb';
const gold = '#ffca66';
const path = (d, fill, s='none', w=1) =>
  `<path d="${d}" fill="${fill}" stroke="${s}" stroke-width="${w}"/>`;
const line = (d, s=ink, w=1.8) => path(d,'none',s,w);
const oval = (x,y,rx,ry,c) =>
  `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${c}"/>`;
const dot = (x,y,r,c) => oval(x,y,r,r,c);
const fade = (id,a,b) =>
  `<defs><linearGradient id="${id}" x2="0%" y2="100%"><stop stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient></defs>`;
const both = f => [-1,1].map(f).join('');

function cap(i) {
  // A high folded cuff leaves room for the eyebrows. The tassel nods
  // one beat behind the eyelids.
  const y = [23,23.5,25][i];
  return path('M10 24C11 11 21 3 34 3C47 2 55 11 56 23L51 24Q47 15 41 18Z','#7662c6',ink,2.4)
    + path('M12 22Q16 7 32 5Q21 9 20 19Z','#bca7ff')
    + path('M29 18Q40 12 37 8Q48 11 50 18L54 18L55 22L51 23Q47 16 39 18Z','#49367e')
    + path('M24 8L27 10L30 9L29 12L31 14L27 14L25 17L24 14L21 13L24 11Z',gold)
    + path('M42 6Q42 9 45 10Q42 10 42 13Q41 10 38 10Q41 9 42 6Z',light)
    + dot(33,7.5,1.05,light)
    + path('M7 24C16 15 35 10 46 13C51 14 51 21 46 21C35 19 20 23 12 30C8 34 3 28 7 24Z','#e5d8fb',ink,2.2)
    + path('M8 25C18 16 36 12 46 14C48 14 49 17 46 17C32 16 19 20 10 28Q7 28 8 25Z',light)
    + line('M14 22l1 1.7M22 18.5l.9 2M31 16l.4 2M41 15.5v2','#d2bce5',1.2)
    + dot(55.5,y,6.3,ink)+dot(55.5,y,4.5,'#e5d8fb')
    + oval(54.6,y-1.2,3.6,3.1,light);
}

function moon(i) {
  const id = 'skyMoon'+i;
  const face = both(side => {
    const x = 28 + 8.8*side;
    const eye = [
      oval(0,0,3.1,4.35,ink)+dot(-.9,-1.55,1.22,light)+dot(.85,1.75,.65,'#c69ee3'),
      path('M-3.3 0Q0 -1.2 3.3 0C3.3 5 -3.3 5 -3.3 0Z',ink)
        +line('M-4 0Q0 -1.3 4 0')+dot(-.85,.65,.82,light),
      line('M-3.8 0Q0 4.3 3.8 0',ink,2.3),
    ][i];
    return `<g transform="translate(${x} 36)">`
      + line(`M-2.3 ${-6.8+i}q2.5 -1.7 4.7 -.4`,'#a75c4c',1.45)
      + eye + oval(side*4.45,5.7,4.15,2.25,'#ff9573')
      + oval(side*4.45-.9,5.2,1.65,.67,'#ffccb1')+'</g>';
  });
  return fade(id,'#fffbc5','#ffd45e')
    + dot(29,36.5,25.7,ink)+dot(29,36.5,23.4,'#ee9145')
    + dot(27.6,34.8,21.8,`url(#${id})`)
    + line('M10 32Q9 34 9 36M10 42Q11 46 14 48',light,1.45)
    + [[44,27,2.8],[47.6,31,1.2],[42.5,48.5,2.2],[22,52.6,3],[17.6,50,1.35]]
      .map(([x,y,r])=>oval(x,y+.9,r,r*.78,'#fff4a7')+oval(x,y,r,r*.78,'#f4ba56')).join('')
    + path('M7 31Q23 15 48 19L49 25Q34 19 9 33Z','#efb35d')
    + cap(i) + face
    + [line('M25 42Q28 45.3 31 42',ink,1.9),
       oval(28,43.2,2.4,2.8,ink)+oval(28,44.4,1.4,.86,'#f37878'),
       line('M25 42.6Q28 46.6 31 42.6',ink,1.9)][i];
}

function bell(x,y,angle) {
  return `<g transform="translate(${x} ${y}) rotate(${angle})">`
    + dot(0,-7,2.9,ink)+dot(0,-7,1.4,gold)
    + path('M-9 3C-9 -10 9 -10 9 3Z','#ea4e62',ink,2.1)
    + path('M-7 2Q-6 -6 2 -5Q-1 -3 0 2Z','#ff946a')
    + line('M-5.6 -.3Q-5 -2 -3 -2.7',light,1.65)
    + path('M-9 1H9Q12 3 9 5H-9Q-12 3 -9 1Z',gold,ink,1.9)
    + line('M-8 2.7H2',light,1.25)+'</g>';
}

// The bells, feet, enamel case and paper dial all yield at different
// rates. Draw the creases and hour marks into the sagging face by hand.
const clocks = [
  {
    button:7, bells:[[14.5,13,-34],[49.5,13,34]],
    feet:'M20 51L15 59H21L24 53M44 51L49 59H43L40 53',
    shell:'M32 12.5A22.5 22.5 0 1 1 32 57.5A22.5 22.5 0 1 1 32 12.5Z',
    gleam:'M13 29Q16 20 25 17M46 49L48 47',
    face:'M32 17.5A17.5 17.5 0 1 1 32 52.5A17.5 17.5 0 1 1 32 17.5Z',
    marks:[[32,21],[39,23],[44,28],[46,35],[44,42],[39,47],[32,49],[25,47],[20,42],[18,35],[20,28],[25,23]],
    pin:[32,35], hands:'M25 30L32 35L40 26', second:'M32 35L35 46',
  },
  {
    button:11, bells:[[14,15,-30],[51,17,46]],
    feet:'M19 49L13 58Q17 60 21 58L24 52M42 53L44 59Q50 60 51 57L49 52',
    shell:'M29 15C41 14 55 20 56 34C57 44 55 58 48 58C42 58 45 52 38 54C25 58 10 53 9 39C8 27 16 16 29 15Z',
    gleam:'M12.5 33Q14 24 23 20M49 54Q51 53 51 50',
    face:'M29 20C40 19 51 24 51 34C52 46 49 51 43 49Q37 48 32 50C22 52 14 45 14 37C14 28 20 21 29 20Z',
    marks:[[31,23.5],[38,24.7],[44,28],[47.5,34],[47,41],[43,45.5],[34,46],[26,47],[20,43],[17.5,37],[19.5,30],[24,25.6]],
    pin:[31,35.5], hands:'M24 31Q27 35 31 35.5Q36 31 41 30', second:'M31 35.5Q31 41 36 44',
  },
  {
    button:13, bells:[[13.5,16,-22],[52,24,62]],
    feet:'M14 44Q3 52 12 52H22L24 44M40 45L44 52H57L53 44',
    shell:'M24 18C36 15 41 24 52 26C63 28 60 40 59 46C58 53 59 61 53 61C46 61 51 49 45 49C40 49 43 56 36 56C31 56 34 46 28 47C19 48 21 54 13 51C-1 46 5 23 24 18Z',
    gleam:'M8.5 36Q11 26 21 22M54 56Q55 54 55 51M36 52V50',
    face:'M24 23C35 20 40 29 49 31C57 32 54 42 53 47C52 52 50 47 48 44C44 38 42 45 33 43C26 41 20 41 15 44C9 47 8 38 11 33C14 28 18 24 24 23Z',
    marks:[[27,26],[34,28],[41,31.8],[48,34.5],[51,39.5],[43,38.8],[35,40],[26,38],[18.5,39],[13,37],[16.8,31],[21,27.8]],
    pin:[29,33], hands:'M22 30Q23 34 29 33C34 32 37 32 42 36', second:'M29 33Q29 38 34 38',
  },
];

function clock(c,i) {
  const id = 'skyClock'+i;
  const [x,y] = c.pin;
  const posts = c.bells.map(([a,b])=>`M${a} ${b}L${x} ${y}`).join('');
  const button = `M26 ${c.button-3}h12a3 3 0 0 1 0 6H26a3 3 0 0 1 0 -6Z`;
  return fade(id,'#ff8568','#cc345d')
    + path(c.feet,gold,ink,2.5)
    + line(posts,ink,5.5)+line(posts,gold,2.6)
    + c.bells.map(b=>bell(...b)).join('')
    + line(`M32 ${c.button}V24`,ink,7)+line(`M32 ${c.button}V24`,gold,3.2)
    + path(button,i?'#31b8ac':'#69f9d6',ink,2.3)
    + line(`M26 ${c.button-1}h9`,light,1.45)
    + path(c.shell,`url(#${id})`,ink,2.5)
    + line(c.gleam,'#ffcb94',1.85)
    + path(c.face,'#fff1bf',ink,4.2)
    + line(c.face,gold,2.1)
    + c.marks.map(([a,b],n)=>dot(a,b,n%3 ? .88 : 1.45,n%3 ? '#774462' : ink)).join('')
    + line(c.second,'#e94659',1.6)
    + line(c.hands,ink,2.9)
    + dot(x,y,3.1,ink)+dot(x,y,1.65,'#ff805f')+dot(x-.5,y-.55,.72,light);
}

export function skyTiles() {
  return [...[0,1,2].map(moon), ...clocks.map(clock)];
}
