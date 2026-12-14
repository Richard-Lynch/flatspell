// Object drawings use a 64-unit square. The client stretches the hazard
// and mushroom cells into their level rectangles, including their sparkles.
const ink = '#241930', cream = '#fff5c6', honey = '#ffc762', mint = '#87ffe3';
const { sin, cos, PI } = Math;
const tau = 2 * PI;
const repeat = (n, f) => Array.from({length:n}, (_,i) => f(i)).join('');
const group = (transform, art) => `<g transform="${transform}">${art}</g>`;
const at = (x, y, art, angle = 0, sx = 1, sy = sx) =>
  group(`translate(${x} ${y}) rotate(${angle}) scale(${sx} ${sy})`, art);
const fade = (opacity, art) => `<g opacity="${opacity}">${art}</g>`;
const path = (d, fill, sw = 0, stroke = ink) =>
  `<path d="${d}" fill="${fill}" stroke="${sw ? stroke : 'none'}" stroke-width="${sw}"/>`;
const line = (d, colour, sw) => path(d, 'none', sw, colour);
const oval = (x,y,rx,ry,fill,sw = 0) =>
  `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${fill}" stroke="${sw ? ink : 'none'}" stroke-width="${sw}"/>`;
const box = (x,y,w,h,r,fill,sw = 0) =>
  `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${fill}" stroke="${sw ? ink : 'none'}" stroke-width="${sw}"/>`;
const shine = (x,y,r,colour = cream) =>
  at(x,y,path('M0 -1Q.09 -.12 .78 0Q.09 .12 0 1Q-.09 .12 -.78 0Q-.09 -.12 0 -1Z',colour),0,r);
const rim = (d, fill, edge) => path(d,fill,5) + line(d,edge,1.8);

// Treasure
function nug(a) {
  const bud = 'M-5 23Q-15 22 -14 15Q-23 15 -20 6L-24 -3Q-18 -4 -16 -2Q-19 -10 -12 -11Q-13 -19 -6 -18Q-3 -26 2 -24Q10 -23 9 -15Q17 -15 16 -6Q24 -3 20 4Q25 11 17 14Q16 21 8 20L4 24Z';
  return at(32,32 + sin(a),
    rim(bud,'#4ec85d','#ccff72') +
    path('M-18 6Q-9 7 -9 1Q-2 4 -1 10Q12 9 12 -6Q18 -4 16 3L11 9L18 7Q16 16 7 15Q-1 25 -8 15Q-15 16 -18 6','#198353') +
    path('M-13 -5Q-13 -10 -6 -9Q-9 -16 -3 -15Q-1 -23 4 -19L5 -9Q-1 -2 -4 -7Q-6 2 -13 -5M-17 3L-10 5 -10 9Z','#b7f84e') +
    path('M2 18Q4 7 19 4L15 12L10 12L12 14Z','#77ec47',1.7,'#12504c') +
    line('M-10 12Q-16 9 -13 3M-1 8C-8 -2 4 2 3 -7M8 2Q12 -5 9 -8','#ff8731',3.6) +
    line('M-13 4L-13 8M-2 4Q-3 1 1 -2','#ffdf66',1.6) +
    shine(-7,-11,5+2*sin(a)) + shine(11,10,3+2*cos(a)), 7*sin(a),.97);
}

function star(a) {
  // Half a turn per loop. The narrow gold edge stays visible edge-on.
  const d = 'M-3 -23Q0 -29 3 -23L10 -11L24 -8Q29 -7 25 -3L15 7L17 22Q17 26 12 24L0 17L-12 24Q-17 26 -17 22L-15 7L-25 -3Q-29 -7 -24 -8L-10 -11Z';
  const width = .18 + .8*Math.abs(cos(a/2));
  const edge = 2.2*sin(a/2);
  // Sweep the rim through the thickness of the star to keep the tips
  // connected even when the front face is almost edge-on.
  const slices = Math.ceil(2*edge/width);
  const rimDepth = repeat(slices,j =>
    at(32+edge*(1-2*j/slices),32,path(d,'#ec6b27',4.5),0,width,1));
  return rimDepth +
    at(32 - edge,32,
      rim(d,'#ffce35','#fffbb7') +
      path('M0 0L25 -6L15 7L16 22ZM0 0L0 17L-15 23Z','#ff9329') +
      path('M-22 -5L-8 -8L0 -23V0Z','#fff89a') +
      line('M-13 10L-14 18L-8 15',cream,2.4),0,width,1) +
    shine(32+14*sin(a),26-9*cos(a),6+3*cos(a),'white');
}

function heart(a,i) {
  const beat = [.92,.87,1,.92,.88,.98,.90,.93][i];
  const d = 'M0 25C-11 17 -26 6 -26 -8C-26 -24 -10 -28 0 -16C10 -28 26 -24 26 -8C26 6 11 17 0 25Z';
  return at(32,32,
    rim(d,'#ff5066','#ffdfad') +
    path('M-20 4Q12 18 23 -11Q26 1 0 22Z','#cc235e') +
    line('M-18 -8Q-17 -16 -10 -15','#fff6df',5.5) +
    shine(12,-9,5+2*sin(a),'#ffa4a5'),0,beat,beat+.03*sin(a));
}

function magnet(a) {
  const d = 'M-21 -19H-8V2C-8 13 8 13 8 2V-19H21V2C21 32 -21 32 -21 2Z';
  const tips = repeat(2,i => at(i ? 14.5 : -14.5,-18,
    box(-7,-3,14,13,1.8,'#94e2e4',2.7) + box(-5,-1,9,4,1,'#eaffff')));
  return at(32,32,
    path(d,'#f54a56',3.6) +
    line('M-17 -7V1Q-17 12 -9 15','#ffb879',3) +
    line('M-5 19Q16 23 18 2','#b72c5b',3) + tips +
    at(0,-14,path('M2 -11L-6 1H-1L-3 9L6 -4H1Z','#ffee61',1.9),-8,1+.09*cos(2*a)),
    14*sin(a),.98);
}

const keyhole = oval(0,-1.8,2.75,2.75,ink) + path('M0 -2L-3.15 4.2H3.15Z',ink);
function chest(a, open = 0) {
  const lift = open * 12;
  // The lid pivots up from its back hinge. The interior becomes visible
  // before the treasure clears the rim.
  const lid = path('M8 34V24Q8 16 17 16H47Q56 16 56 24V34Z','#bc5750',3) +
    line('M12 23Q13 20 18 20H46','#ffae67',3) +
    line('M11 28H53','#77384a',2) +
    repeat(2,k => box(14+k*30,16,6,18,1,honey,1.6));
  const interior = box(11,18,42,16,6,'#6d3354',2) +
    line('M15 29V26Q15 22 20 22H44Q49 22 49 26V29','#ed8351',1.7);
  const hinge = box(8,32-lift,48,lift+3,1,'#402039',2.7) +
    repeat(2,k => box(10+k*40,32-lift,4,lift+2,1,'#cb7b48',1.3));
  const magic = path('M17 36L10 12L25 25L31 5L38 24L53 10L47 36Z','#ffe998') +
    oval(32,33,20,6,'#ffbe44',2) + oval(32,31,17,4,cream) +
    shine(24,20,7,'white') + shine(40,15,5,'white');
  return box(9,35,46,23,3,'#77424b',3) +
    hinge +
    at(0,-lift,lid + fade(open,interior)) +
    (open ? at(32,34,at(-32,-34,magic),0,open) : '') +
    box(8,34,48,20,2,'#b75846',3) +
    line('M11 45H53M12 51H52','#77384a',2.2) +
    repeat(2,k => box(13+k*31,35,7,19,1,honey,1.8) + oval(16.5+k*31,49,1.35,1.35,ink)) +
    box(6,32,52,6,1.5,'#ffb450',2.2) + line('M8 34H54',cream,1.2) +
    at(32,35+5*open,box(-7,-7,14,15,4,'#ffe778',2.4)+keyhole) +
    shine(17+4*sin(a),18-lift+4*open,4+2*cos(a));
}

// Fixtures
function arch(a, power) {
  const door = 'M9 58V27A23 22 0 0 1 55 27V58Z';
  const entrance = 'M15 57V27A17 16 0 0 1 49 27V57Z';
  const trim = power > .4 ? mint : honey;
  const seal = at(32,34,oval(0,0,10,10,honey,2.3) + oval(0,0,7.4,7.4,'#ffde81') +
    keyhole + shine(-4.5,-5.6,2.9+1.8*cos(a)), 4*sin(a)+power*95,1-power);
  const doors = repeat(2,i => at(i ? 49 : 15,0,
    path('M0 56V27Q0 12 17 11V56Z','#603752',1.8) +
    line('M6 20V54M12 16V54','#906076',1.3) +
    line('M0 28H7M0 49H7',ink,3) + oval(6,28,1,1,honey) + oval(6,49,1,1,honey),
    0,(i ? -1 : 1)*(1-power),1));
  const vortex = path(entrance,'#2bbac5',2.4) +
    path('M16 55V35Q32 12 48 35V55Z','#77fae1') +
    path('M16 55Q19 38 30 38Q44 38 48 55Z','#fff1a8') +
    repeat(7,i => {
      const angle = a+tau*i/7;
      return shine(32+12*cos(angle),34+18*sin(angle),2.7+1.4*cos(2*angle),'white');
    }) +
    at(32,32,path('M0 -10Q1 -1 7 0Q1 1 0 10Q-1 1 -7 0Q-1 -1 0 -10Z',cream),0,1+.15*sin(a));
  const vines = repeat(2,i => at(i*64,0,
    path('M12 57C6 50 18 45 11 37Q2 31 6 24Q14 26 11 37Q12 42 18 39Q20 46 12 48Q9 52 12 57','#3c986d',1.5) +
    path('M10 56Q2 53 4 43Q11 44 10 56','#80e99c',1.4) +
    oval(10,41,2.2,2.2,honey,1),0,i ? -1 : 1,1));
  return path(door,'#85475d',3.7) + line(door,trim,1.6) +
    line('M13 32V27Q13 12 27 10M51 33V27Q51 12 37 10','#f5a26a',1.6) +
    (power ? vortex : '') + (power < 1 ? doors+seal : '') + vines +
    box(5,56,54,4.5,1.5,'#b66b62',2.4) + line('M8 57H56',trim,1.8) +
    path('M26 4H38L36 13H28Z',trim,1.7) +
    shine(32,8.2,3.35+sin(a),power ? 'white' : '#a75054');
}

function spill(a) {
  const y = 4*sin(a);
  const foam = `M4 39Q4 ${20+y} 12 ${26+y}Q16 ${11-y} 24 ${21-y}Q32 37 38 ${21+y}Q45 ${6+y} 52 26Q60 27 60 41Q40 54 4 39Z`;
  return path('M4 38Q5 27 14 27L52 30Q66 38 56 50L47 53Q43 61 35 55Q32 48 25 55Q17 61 13 50Q4 52 4 38Z','#439944',2.9) +
    path(foam,'#baff3f',2.2) + line(`M9 33Q13 25 22 ${27-y}M38 33L47 ${26+y}`,'#f6ffbe',4) +
    repeat(4,i => {
      const t = (a/tau + .25*i) % 1;
      const scale = 1-t*.55;
      return at(13+12*i+sin(a+i),35-25*t,
        oval(0,0,2.3,7,'#c6ff49',1.1)+oval(-.55,-2.1,.9,2.8,cream),0,scale);
    });
}

function steam(a) {
  const jets = repeat(3,i => {
    const b = a + i*2;
    const x = 16 + i*16, height = (i === 1 ? 9 : 14) + 3*(1+sin(b));
    const low = x+14*cos(b), high = x-14*cos(b), tip = x+3*sin(b);
    const plume = (r,y) => `M${x-r} 55C${low-r} 41 ${high-r} 32 ${tip} ${y}
      C${high+r} 32 ${low+r} 41 ${x+r} 55Z`;
    return fade(.68,path(plume(8,height+2),'#fc7753')) +
      path(plume(5,height+4),'#ffcf8d') + path(plume(2.6,height+7),cream) +
      oval(x+4*sin(b-.7),height-3,2+.65*cos(b),3,'#ffcb8b');
  });
  return jets + box(5,51,54,9,2,'#c43947',3.2) +
    repeat(7,i => box(9+7*i,53.5,4,4,1.6,'#ffeb88')) + line('M7 52H57','#ffae5c',1.7);
}

function arc(a) {
  const y = 6*sin(a), z = 4*sin(2*a)+2*cos(a);
  const bolt = `M8 33L21 ${14+y}L19 ${40+z}L35 ${21+y}L31 ${50-z}L45 ${23+z}L56 32`;
  const sparks = `M24 ${34+z}L26 51L29 58M35 ${21+y}L41 8L44 15`;
  const ends = repeat(2,i => at(8+i*48,32,
    oval(0,0,4.5,16,'#b968ff',1.75) + oval(0,0,2.5,10,'#ffedff')));
  return fade(.45,line(bolt,'#ad4dff',10)) + line(sparks,'#ec8bff',2.5) +
    line(bolt,'#732ba4',7) + line(bolt,'#e581ff',5) + line(bolt,'#fff1ff',2.9) + ends;
}

function cap(a, offset = 0) {
  // The top stays at y=7 throughout idle. During launch, compress the
  // stalk between its planted base and the moving underside of the cap.
  const h = 32+offset, pulse = 1.7*sin(a);
  const stem = path(`M22 ${h}Q28 50 19 55Q18 60 32 60Q47 60 45 55Q36 50 42 ${h}Z`,'#ffdda0',2.6) +
    line(`M29 ${h+4}L27 54`,cream,2.5);
  const top = path('M5 27Q7 8 23 7H41Q57 8 59 27Q61 37 32 37Q3 37 5 27Z','#ef3a4e',3.3) +
    path('M6 27Q17 13 57 25Q59 35 32 35Q8 35 6 27Z','#b3264b') +
    oval(32,29,25,7,'#ffae6d',2) +
    repeat(7,i => line(`M${13+i*6.3} 27L${23+i*3} 34`,'#ca665e',1.8)) +
    line('M9 26Q30 17 55 26',cream,2.5) +
    oval(17+pulse,15,4.5,5,cream) + oval(35+pulse,13,6,5,cream) +
    oval(49+pulse,17,2.7,3,cream) + line('M22 8H42','#ffb276',2) +
    shine(24+2*sin(a),14,3+1.7*cos(a));
  return stem + at(0,offset,top);
}

// Small inhabitants and drifting details
function firefly(a) {
  const wing = path('M0 0Q-22 -5 -14 -14Q-7 -19 0 0Z','#9ef8fa',2.3) +
    line('M-12 -11L-9 -9','#ffffff',1.9);
  const glow = 16+3*cos(a);
  return at(32,32+2*sin(a),
    fade(.18,oval(-5,5,glow+3,glow+3,'#b1ff68')) +
    fade(.35,oval(-5,5,glow-2,glow-2,'#edff66')) +
    at(0,-3,wing,18+31*cos(a)) + at(2,-4,wing,-17-35*cos(a)) +
    oval(-5,6,10,9,'#bdff65',2.3) + oval(-6,7,6,5,cream) +
    oval(6,-1,8,7,'#4d3162',2.2) + oval(9,-2,2.75,3.2,cream) +
    line('M8 -6Q10 -14 15 -11M4 -7Q2 -15 -1 -16',ink,1.8) +
    shine(18,9,4+2*sin(a)),7*sin(a));
}

function leaf(a) {
  const d = 'M-18 14Q-21 -3 -11 -12L-10 -7Q-4 -18 17 -18Q10 -9 14 -2Q11 9 3 9L5 6Q-1 17 -18 14Z';
  return at(32,32,
    path(d,'#e48432',3) + path('M-17 13Q-2 -6 16 -17Q10 -12 13 -3Q8 7 1 5Q-5 14 -17 13Z','#ffcb4c') +
    line('M-21 20Q-4 -4 11 -12M-7 5L-9 -4M-2 0L7 0','#95424a',2.2) +
    line('M-2 -9L3 -12',cream,2),26*sin(a),.82+.17*cos(a),.87);
}

function duck(a) {
  const bird = path('M-21 1Q-17 7 -8 4Q-17 -12 -3 -19Q10 -25 16 -12Q19 -5 13 2Q24 9 12 17Q4 21 -10 18Q-24 15 -21 1Z','#ffce41',3.1) +
    path('M-18 3C-9 13 7 0 7 9C5 17 -18 18 -18 3Z','#eca239',1.9,'#bd5b39') +
    line('M-6 -11Q-5 -16 2 -16',cream,3.8) +
    path(`M13 -7Q19 ${-5+sin(a)} 24 -7Q23 1 14 0Q10 -1 13 -7Z`,'#ff6f30',2.3) +
    oval(7,-10,2.6,cos(a)<-.95 ? .7 : 3.5,ink) +
    oval(2,-4,3.8,1.95,'#ff9364');
  return at(32,32+2*sin(a),bird,6*sin(a)) +
    line(`M${8+3*cos(a)} 52Q17 55 24 53T43 53T${56-3*cos(a)} 51`,mint,2.8) +
    line(`M${19+4*sin(a)} 58H${40+5*sin(a)}`,'#5aacc8',2);
}

function page(a) {
  // The creases and writing follow the bend of the airborne sheet.
  const fold = 5*cos(a);
  const script = repeat(3,i => {
    const y = -6+i*6;
    return line(`M-12 ${y}Q-3 ${y+fold} ${i === 2 ? 4 : 10} ${y-1}`,'#a9666a',1.65);
  });
  return at(32,32,
    path(`M-19 -15Q-5 ${-15+fold} 11 -17L19 -10Q16 2 18 15Q0 ${14+fold} -20 17Q-16 4 -19 -15Z`,'#fff3bf',2.65) +
    path('M11 -17L11 -9L19 -10Z','#ffc67b',1.6) + script +
    path('M8 6L13 8L9 12L5 9Z','#f05955'),
    18*sin(a),1,.77+.18*cos(a));
}

function sprout(a) {
  const nod = 2*sin(a);
  const top = path('M-20 2Q-16 -18 -3 -19Q14 -21 20 2Q17 11 0 11Q-18 10 -20 2Z','#fc6954',3.3) +
    oval(0,3,18,6,'#9e3754',1.8) + line('M-15 0Q1 -6 16 0','#ffcf99',2.6) +
    oval(-7,-10,4.3,3.9,cream) + oval(6,-7,3,2.2,cream);
  return at(32,27+nod,top,-5*cos(a)) +
    path(`M23 ${29+nod}Q28 39 19 52Q18 58 32 58Q47 58 45 52Q36 41 41 ${29+nod}Q32 ${25+nod} 23 ${29+nod}Z`,'#ffc780',3) +
    oval(29,44+nod,1.5,cos(a)<-.95 ? .5 : 2.5,ink) +
    oval(37,44+nod,1.5,cos(a)<-.95 ? .5 : 2.5,ink) +
    line('M32 48Q33 50 35 48',ink,1.5);
}

function sprig(a) {
  const blade = (x,y,angle,length,colour) =>
    at(x,y,path('M-2 0Q-15 -23 1 -45Q11 -25 2 0Z',colour,2.8) +
      line('M0 -4L-2 -25','#beee80',1.9),angle,length);
  return blade(31,57,5+7*sin(a),1.11,'#4fc190') +
    blade(31,57,-45+6*cos(a),.71,'#348d80') +
    blade(34,57,35+6*sin(a+.9),.8,'#6fd983') +
    blade(31,58,-15+5*sin(a+.3),.57,'#93e581');
}

// a traverses a cycle without repeating its first frame. t includes both
// endpoints for one-shots, so the final drawing can be held indefinitely.
const drawings = {
  loot:{
    nug, star, heart, magnet,
    chest:a => chest(a),
    opening:(a,i,t) => chest(a,(1-cos(PI*t))/2),
  },
  fixtures:{
    sealed:a => arch(a,0),
    unlock:(a,i,t) => arch(a,(1-cos(PI*t))/2),
    portal:a => arch(a,1),
    spill, steam, arc,
    cap:a => cap(a),
    spring:(a,i) => cap(a,[0,8,13,4,-2.6,2,-1,0][i]),
  },
  ambient:{ firefly, leaf, duck, page, sprout, sprig },
};

export function objectArt(id,action,i,count) {
  const draw = drawings[id]?.[action];
  if (!draw) throw new Error(`Missing object drawing for ${id}/${action}`);
  const art = draw(tau*i/count,i,i/Math.max(1,count-1));
  return `<g stroke-linecap="round" stroke-linejoin="round">${art}</g>`;
}
