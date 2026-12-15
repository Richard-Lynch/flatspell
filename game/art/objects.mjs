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

// A brass kitchen tap. Keep the spout centred at the bottom so the same
// attachment point works for a warning bead or the leading edge of flow.
function faucet(a) {
  const tube='M58 26H36Q22 26 22 40V51H42V44Q42 41 46 41H58Z';
  const wheel=at(38,13,
    line('M-14 0H14M0 0V9',ink,8) +
    line('M-14 0H14M0 0V9','#e5575e',4.1) +
    oval(-13,0,4,4,'#f86a5e',2)+oval(13,0,4,4,'#f86a5e',2) +
    oval(0,0,5,5,honey,2)+oval(-1,-1,2,1.6,cream),2*sin(a));
  return box(33,17,10,13,2,'#b77a41',2.2) + wheel +
    rim(tube,'#c97939',honey) +
    line('M27 43Q26 32 37 31H54',cream,4) +
    box(53,21,7,25,2,honey,2.5)+line('M56 25V31',cream,2) +
    box(18,48,28,12,4,'#ffb649',3)+line('M22 51H39',cream,2.6) +
    box(22,55,20,5,2,'#674456',1.8)+
    shine(31,30,3.9+2*cos(a),cream);
}

function droplet(a) {
  const d='M32 4Q40 18 48 30C62 50 43 60 32 60C21 60 2 50 16 30Q24 18 32 4Z';
  return rim(d,'#2189df','#aafaff')+
    path('M19 33Q23 24 32 13Q27 34 45 47Q28 64 17 45Z','#59e2fa')+
    oval(23,35+sin(a),4,8,'#f3fffe')+shine(34,46,6+2*sin(a),'white');
}

// One frame is the full length of a stream. Thin water streaks travel
// downward at different rates and disappear behind the next frame's lip.
function cascade(a) {
  const r=1.8*sin(a), s=1.4*cos(a);
  const d=`M7 0Q${5+r} 10 8 21T6 43Q${10+s} 52 6 64H58Q${53-r} 56 58 42T56 21Q${57-r} 8 57 0Z`;
  const streaks=repeat(9,i=>{
    const y=5+54*((i/9+a/tau*(1+i%2))%1);
    const x=15+(i*11)%33 + 2*sin(a+i);
    return fade(.9*sin(PI*(y-5)/54),line(`M${x} ${y}l-.9 4`,i%2?'white':'#65e7ff',2.9));
  });
  return group('translate(3 3) scale(.90625)', fade(.94,path(d,'#117dda',3)) +
    path('M10 0Q20 24 12 45T16 64H34Q23 42 33 23T32 0Z','#4bdaf6')+
    line(`M11 1Q${10+s} 20 13 32T10 63M53 1Q${50+r} 16 54 32T52 63`,'#c0ffff',3) + streaks);
}

function splash(a) {
  const foam=`M5 46Q16 48 10 ${22+6*sin(a)}Q24 30 24 37Q24 ${12+4*cos(a)} 30 11L34 32Q47 13 55 ${18+5*cos(a)}Q48 35 49 41Q55 40 60 38Q56 55 32 54Q10 56 5 46Z`;
  return oval(32,51,26,7,'#2868cc',2.7)+rim(foam,'#35ccf0','#d7ffff')+
    line('M16 45Q23 51 41 47L47 44','white',4)+
    repeat(4,i=>{
      const t=(a/tau+i/4)%1;
      return oval(32+(i%2?-1:1)*(13+13*t),40-31*4*t*(1-t),2.4,3.4,'#a7fcff',1.4);
    });
}

function conduit(a) {
  return box(4,25,56,14,5,'#492756',3.5)+
    line('M6 32H58','#ab75e8',3) +
    repeat(4,i=>fade(.5+.4*cos(a-i*PI/2),line(`M${19+i*8} 28V36`,'#ffdcff',2)))+
    repeat(2,i=>at(8+48*i,32,
      box(-4,-19,8,38,3,'#703d91',2)+box(-3,-12,6,24,2,'#fd9cff')));
}
function railSpark(a) {
  const jag=`M32 4L40 16L55 ${10+4*sin(a)}L51 26L60 36L49 40L52 54L37 50L29 60L22 49L7 53L13 38L4 28L16 24L13 ${9-4*sin(a)}L25 16Z`;
  return rim(jag,'#aa38e9','#ffa4ff')+
    oval(32,32,17+2*sin(a),16+cos(a),'#ef7bff',2.2)+
    line('M37 14L22 35L36 31L28 49',ink,10)+line('M37 14L22 35L36 31L28 49','#ffffbd',5);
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

// A four-unit outline on the flat edge at y=58 puts all four bases at y=60.
// Only the parts above the contact edge move.
function duck(a) {
  const turn = 1.25*sin(a);
  const eye = cos(a) < -.95
    ? line('M-3 1Q0 -2 3 1',ink,2.4)
    : oval(0,0,3.6,4.25,ink) + oval(1,-1.4,1.25,1.35,'white');
  const bill = path('M0 -3Q5 -1 11 -3Q12 6 2 7Q-6 6 0 -3Z','#ff762b',2.8) +
    path('M0 -1Q5 1 9 -1Q8 3 0 3Z','#ffb538') + line('M0 3Q6 4 9 1','#a63b31',1.6);
  const wing = path('M0 -2C-6 -6 -9 2 -19 -4C-18 7 -9 12 -1 8Q5 4 0 -2Z','#ffae25',2.4,'#bd582d') +
    path('M0 0C-7 -4 -9 3 -16 -1Q-10 7 -1 4Q2 2 0 0Z','#ffdc39') +
    line('M-11 2L-6 1',cream,2);
  return path('M22 58Q5 57 6 30Q13 36 24 32C12 15 31 1 44 10Q56 18 46 34C57 42 52 58 39 58Z','#ffda32',4) +
    path('M9 39Q14 54 34 52Q46 51 49 43Q49 56 38 56H22Q12 55 9 39Z','#f99420') +
    line('M26 20Q27 13 35 13M39 13L40 14','#fffbc0',3.5) +
    oval(34+turn,29,4,2.5,'#ff9755') + at(40+turn,21,eye) +
    at(47+.6*turn,28,bill,4*cos(a)) + at(31,41,wing,11*sin(a-.7));
}

function page(a) {
  // A loose corner flexes above a crease. The folded foot and wax seal stay put.
  const y = 12+3*sin(a), x = 54+2*cos(a);
  const tip = `${x} ${y+10}`;
  return path(`M18 58Q10 58 6 47Q15 33 12 15Q26 17 40 ${y}L${tip}
    Q51 34 50 44Q52 52 58 55Q54 58 43 58Z`,cream,4) +
    path('M10 46Q26 47 48 42Q50 49 55 54Q41 57 18 56Q12 55 10 46Z','#ffc477') +
    line('M8 47Q27 50 50 44','#864459',2.5) + line('M15 51L27 52',cream,2) +
    path(`M40 ${y}Q42 ${y+6} 37 ${y+13}Q48 ${y+9} ${tip}Z`,'#f4ab66',2.4) +
    line(`M18 22Q23 24 32 ${20+sin(a)}M18 30Q23 26 25 30T34 29L42 28
      M17 38L22 35Q25 41 32 35`,'#82435c',2.8) +
    oval(41,44,8.8,8.6,'#b72e48',2.5) + oval(41,42,7,6.1,'#fa4d4e') +
    path('M37 42L41 38L45 42L41 46Z',honey);
}

function sprout(a) {
  const sway = 2.5*sin(a);
  const cap = path('M-23 1C-21 -12 -12 -22 1 -22C13 -22 22 -8 23 1Q24 7 16 7Q0 2 -16 7Q-24 7 -23 1Z','#fa6250',4) +
    path('M-20 1Q5 -5 19 -1Q14 -14 6 -18Q17 -14 21 1Q21 6 15 5Q1 0 -15 5Q-21 6 -20 1Z','#bf334e') +
    line('M-18 2Q0 -3 18 2','#ffbc6e',2.6) +
    oval(-9,-10,5,4.6,cream) + oval(5,-14,3.4,3,cream) + oval(13,-6,2.6,2.4,cream);
  const face = oval(-9,2,3,2,'#ff997e') + oval(9,2,3,2,'#ff997e') +
    repeat(2,k => oval(k*11-5.5,-1,2.1,cos(a)<-.95 ? .8 : 3.1,ink)) +
    line('M-2 3Q0 6 2 3',ink,1.8);
  return path(`M24 58Q14 58 19 47L${23+sway} 30H${41+sway}L45 47Q50 58 40 58Z`,'#ffe4a6',4) +
    path('M20 46Q28 52 42 43Q46 54 40 56H24Q17 55 20 46Z','#ffc67d') +
    at(32+sway,31+cos(a),cap,5*sin(a+.6)) +
    at(32+sway*.54,45+.6*cos(a),face,2*sin(a));
}

function sprig(a) {
  const blade = (angle,size,green,light) =>
    at(32,40,path('M0 0C-12 -9 -11 -22 0 -33C12 -25 12 -8 0 0Z',green,3.6) +
      path('M-2 -6Q-13 -18 0 -30Q-4 -20 -2 -6Z',light) +
      line('M0 -3Q-2 -11 1 -23M-1 -12L5 -17',light,2.1),angle,size);
  return blade(5+7*sin(a),1,'#259479','#86ed96') +
    blade(-51+6*sin(a-.8),.9,'#32b993','#b9f27c') +
    blade(53+5*sin(a+.7),.9,'#62cf73','#dcfc8d') +
    blade(-16+8*sin(a+.2),.59,'#83d65f','#e0ff89') +
    path('M16 41H48L44 55Q43 58 40 58H24Q21 58 20 55Z','#ca5d45',4) +
    path('M20 44H38L35 56H24Q22 56 22 53Z','#ff955b') +
    line('M24 48L25 52','#ffda82',2.7) +
    box(13,36,38,9,3,'#f67d4d',3.2) + line('M18 39H39','#ffce77',2.8);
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
    spill, steam, arc, faucet, droplet, cascade, splash, conduit, 'rail-spark':railSpark,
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
