// All stage meshes share one atlas with the static props and HUD.
// Each tile has a 64 by 64 drawing grid. The game stretches panels on purpose.
import { atlas, propNames } from './layout.mjs';
import { dieIcon, flowerIcon } from './melee.mjs';

const ink = '#241930';
const honey = '#ffce77';
const cream = '#fff4c2';
const path = (d, f, stroke = 'none', w = 1) =>
  `<path d="${d}" fill="${f}" stroke="${stroke}" stroke-width="${w}"/>`;
const rect = (x, y, w, h, f, r = 0, s = 'none', sw = 1) =>
  `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${f}" rx="${r}" stroke="${s}" stroke-width="${sw}"/>`;
const disc = (x, y, r, f) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${f}"/>`;
const linear = (id, a, b) =>
  `<linearGradient id="${id}" x2="0%" y2="100%"><stop stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>`;
const many = (n, f) => Array.from({length:n}, (_,i) => f(i)).join('');
const sparkle = (x,y,r,c) => `<g transform="translate(${x} ${y}) scale(${r/10})">${path('M0 -10 Q1 -1 8 0 Q1 1 0 10 Q-1 1 -8 0 Q-1 -1 0 -10Z',c)}</g>`;
const star = 'M31 5Q33 3 35 7L42 20L57 23Q62 24 58 29L47 40L49 55Q49 59 44 57L32 50L18 57Q14 59 15 53L17 40L6 29Q2 24 8 23L23 20Z';
const heart = 'M32 57C23 51 4 37 4 22C4 7 22 2 32 15C42 2 60 7 60 22C60 37 44 49 32 57Z';

function books() {
  return rect(0,0,64,64,ink) +
    ['#357d85','#c85350','#6b4a82'].map((c,i) => {
      const y = [0,21,40][i], h = [21,19,24][i];
      const left = [0,3,0][i], end = [62,64,60][i];
      return rect(left,y,end-left,h-1,c,2,ink,1.6)
        + rect(left+1,y+1,end-left-2,2,i===0?'#a3f1cc':'#ffbd80',1)
        + rect(left+2,y+h-5,end-left-4,3,'#281738',1)
        + (i===1 ? rect(5,25,55,10,'#e9ab7a',2) +
           path('M6 27H58M12 30H28M31 30H47M8 33H52','none','#bc705c',.8) +
           path('M42 27h7v20l-3.5 -4L42 47Z','#f34765',ink,.8)
        : [6,10,51,55].map(x=>rect(x,y+2,1.7,h-6,'#e7a768')).join('')
          + path(`M13 ${y+9}h12m9 0h14`,'none',honey,1) + sparkle(30,y+9,6,cream));
    }).join('');
}

function timber(light) {
  const slab = rect(0,0,64,64,light?'url(#plank)':'url(#grain)');
  return slab + many(6,i=>path(`M0 ${i*11+5}q7 -4 22 0t18 0t24 0`,'none',light?'#b76764':'#352037',1.3))
    + path('M1 3H63M7 36h11m6 14h30','none',light?'#ffcf94':'#60354a',1.3)
    + rect(0,0,64,2,light?'#744059':'#feb379')
    + rect(0,59,64,5,light?'#ffd494':'#180f2c');
}

// The stage stretches one square crop across each ledge. Draw on an 80 × 16
// grid so the details keep their proportions in play. Carry the lit edge and
// shadow all the way to either end, including between consecutive ledges.
function ledge(rim, face) {
  return '<g transform="scale(.8 4)">' + rect(0,0,80,16,ink)
    + face + rect(0,0,80,1.15,rim) + '</g>';
}

function bookstep() {
  // Raised bands and a gold crescent stamped into the indigo binding.
  return ledge('#a1e9ff',rect(0,1.7,80,12.8,'url(#binding)',1)
    + path('M0 2.2H80M0 12.7H80','none','#826a99',.72)
    + [5,10,68,73].map(x=>rect(x-.7,1.75,3.4,12.7,'#37223e',.7)
      +rect(x,1.7,2,11.7,'url(#braid)',.5)+rect(x,2.2,2,1,cream)).join('')
    + path('M15 5H30L33 8L30 11H15M65 5H50L47 8L50 11H65','none','#e6a968',.82)
    + path('M16 8H25M55 8H64','none','#f6cc88',1)
    + sparkle(28.5,8,2.3,cream) + sparkle(51.5,8,2.3,cream)
    + path('M41 3.1A4.96 4.96 0 1 0 44 11Q36.5 10 41 3.1Z',honey)
    + sparkle(43.3,6.4,2.9,cream));
}

function stitch() {
  return ledge('#ffdda0',rect(0,1.6,80,12.9,'url(#quilt)',1.2)
    + many(5,i=>`<g transform="translate(${i*16} 0)">`
      + path('M0 5L8 9L16 5M0 13L8 9L16 13','none','#96395c',1.15)
      + path('M2 6.8L6 9M10 9L14 6.8','none','#ff9d84',.85)
      + disc(8,9.4,1.85,'#702449') + disc(8,8.9,1.28,honey)
      + disc(7.7,8.5,.6,cream) + '</g>')
    + rect(0,3.2,80,1.9,'#8a314e') + rect(0,2,80,2,'#ff916c')
    + many(10,i=>path(`M${8*i+1} 3.7l3 -1.4`,'none',cream,1.05))
    + rect(0,13,80,1.4,'#792245'));
}

function handle() {
  // A rolled brass pull over painted wood with slotted screws at both ends.
  return ledge('#a1fcd7',rect(0,1.8,80,12.7,'url(#lacquer)')
    + path('M0 3H80M0 13.5H80','none','#409583',1)
    + rect(7,5,66,8.2,ink,4)
    + rect(7,4,66,7.6,'url(#braid)',3.8,ink,1)
    + path('M14 5.9H66','none','#ffce6b',1.6)
    + path('M17 5.8H27M31 5.8H35M56 5.8H62','none',cream,1.35)
    + path('M15 9.8H65','none','#a24f38',1)
    + [8,72].map(x=>disc(x,8.2,6.3,ink)+disc(x,7.8,5.2,'url(#braid)')
      +disc(x,7.8,3.55,'#975036')+disc(x,7.4,2.85,honey)
      +path(`M${x-1.4} 8.7l2.8 -2.6`,'none','#5b2c39',1.45)).join(''));
}

function stake(x) {
  return `<g transform="translate(${x} 0)">`
    + rect(-4.5,8,9,52,ink,2) + rect(-2.1,8,4.2,52,'#bf6249')
    + rect(-2.1,8,1.85,51,honey)
    + path('M-12 62L-10 57L-5 55L-4 51H4L5 55L10 57L12 62Z','#854256',ink,3.5)
    + path('M-8 58Q0 54 8 58','none',honey,2.6) + '</g>';
}

function trail() {
  const board = 'M5 10L11 4H53L59 10V38L53 44H11L5 38Z';
  return stake(32) + path(board,'#173048',ink,6)
    + path(board,'url(#sign)',honey,2.5)
    + path('M15 7H48','none','#65d9bc',1.8)
    + path('M22 35L42 15M23 15H42V34','none','#144257',11)
    + path('M22 34L42 14M23 14H42V33','none',cream,7)
    + disc(11.5,24,2.3,honey)+disc(52.5,24,2.3,honey);
}

// Folded, cool fabric signals an available checkpoint. The check appears
// only on the bright raised flag above the current respawn position.
function furled() {
  return stake(16)
    + path('M18 23C31 14 38 26 45 30L39 38L43 47C33 45 30 36 18 40Z','#525585',ink,4)
    + path('M20 24Q28 18 41 30M20 37Q29 34 39 43','none','#b5b9df',2.3)
    + path('M39 28L32 34L40 42L37 37L43 30Z','#373462')
    + disc(16,7,6.6,ink)+disc(16,7,4.1,honey)+disc(15,5.6,1.8,cream)
    + rect(12,37,8,5,honey,1,ink,2);
}

function checkpoint() {
  const flag = 'M18 12C35 1 43 17 61 10L52 24L61 36C43 43 35 27 18 39Z';
  return stake(16) + path(flag,'url(#pennant)',ink,4)
    + path('M44 13Q49 16 57 14L50 24L57 34Q49 37 42 34L47 24Z','#b02951')
    + path('M22 14C35 7 44 20 54 15M22 34C35 27 44 39 54 34','none',honey,2.3)
    + path('M25 22L31 28L41 17','none','#b02951',7.5)
    + path('M25 21L31 27L41 16','none',cream,5.2)
    + disc(16,7,6.6,ink)+disc(16,7,4.1,honey)+disc(15,5.6,1.8,cream)
    + rect(12,37,8,5,honey,1,ink,2);
}

function door(open) {
  const portal = 'M9 62V26A23 23 0 1 1 55 26V62Z';
  return path(portal,'#83506a',ink,5)
    + path(portal,'#5e3959',open?'#80f8e0':'#edaf74',2.5)
    + path('M15 61V26A17 17 0 1 1 49 26V61Z',open?'url(#portal)':'url(#shut)',ink,2)
    + (open ? sparkle(28,25,10,cream)+sparkle(38,45,7,'white')+sparkle(40,19,3,cream)
      : path('M22 54V18M42 54V18M32 10V53','none','#7b5373',1)
        + disc(32,34,11,ink)+disc(32,34,9,honey)+disc(32,32,3,ink)
        + path('M32 32L29 40H35Z',ink))
    + rect(3,59,58,5,'#cb8270',1,ink,2)+rect(7,59,50,1.5,cream)
    + sparkle(32,5,5,cream)
    + [0,1].map(i=>`<g transform="translate(${i*64} 0) scale(${i?-1:1} 1)">`
      +path('M10 56Q-2 48 8 41Q15 48 10 56 M9 42Q16 34 19 36Q19 43 9 42 M9 34Q0 34 1 24Q9 25 9 34','#469785',ink,1.3)
      +disc(9,29,2,honey)+'</g>').join('');
}

function controls(radius) {
  // Stretch only the centre strip in the HUD. Preserve the curved end caps.
  return rect(2,3,60,60,'#100f27',radius+2)+rect(2,2,60,56,'url(#panel)',radius,'#f0b077',2)
    +path('M28 6H36','none','#895371',1.7);
}

// Bathroom shelves have porcelain lips, stitched towels and ceramic tile.
// Balcony landings share a gilt walking edge with the hanging planters.
function dish() {
  return rect(1,1,62,61,'url(#porcelain)',8,ink,2)
    +rect(1,4,62,10,'#cbfffb',5)+rect(3,13,58,10,'#52c6c8',3)
    +rect(4,26,56,23,'#4378a1',7)
    +many(6,i=>rect(8+i*9,29,3,15,'#82dbc9',1.5))
    +path('M4 53H60','none','#ffa86c',4)
    +path('M6 6H20M32 6H54','none','#fffbea',4);
}

function towels() {
  return rect(1,1,62,62,ink,5,ink,2)
    +['#88e7cc','#ffa58b','#d382a2'].map((c,i)=>{
      const y=i*20+2;
      return rect(1,y,62,19,c,5,ink,1.5)
        +rect(4,y+11,56,6,['#388b92','#b55769','#7d436d'][i],3)
        +path(`M5 ${y+5}h48`,'none','#fff7cf',1.6)
        +many(2,k=>rect(12+3*k+20*(i%2),y+2,1.6,15,'#ffe7bc',1));
    }).join('');
}

function clay(pot) {
  const foot = pot ? 'M5 7H59L53 55Q52 62 46 62H18Q12 62 11 55Z' : 'M1 4H63V61H1Z';
  return path(foot,'url(#clay)',ink,2)
    +path(pot?'M10 29H54L52 43H12Z':'M2 29H62V43H2Z','#954461')
    +many(5,i=>path(`M${16+i*8} 31l3 5-3 5-3-5Z`,i%2 ? '#ff9669':honey))
    +rect(0,1,64,15,'#dd735b',3,ink,2)
    +rect(1,2,62,4,cream,2)
    +path('M4 10H54M16 54H48','none','#ffa76d',3)
    + (pot ? many(2,i=>disc(6+i*52,10,3,ink)+disc(6+i*52,10,1.6,honey)) : '');
}

function bamboo() {
  return rect(0,0,64,64,'#27233f',6)
    +rect(1,2,62,56,'url(#reed)',6)
    +path('M3 10H61M3 43H61','none','#5ea677',6)
    +path('M3 5H61','none','#e5ffc1',6)
    +path('M14 20H34M29 33H53M15 40H20','none','#4b967b',3)
    +many(2,i=>rect(6+46*i,0,6,64,'#ffd389',2,ink,1)
      +many(3,j=>rect(6+46*i,13+j*16,6,5,'#bb6659',2)));
}

function mosaic() {
  return rect(0,0,64,64,ink)
    +many(8,i=>{
      const x=i%4*16,y=i<4?0:30;
      return rect(x+0.5,y+1,15,29,'url(#tile)',1.5)
        +path(`M${x+2} ${y+5}h12`,'none','#6fbbbd',2)
        +path(`M${x+8} ${y+9}l4 7-4 7-4-7Z`,i%3?'#305c71':'#598ca0');
    })+rect(0,0,64,3,'#fed9a1');
}

function slats() {
  return rect(0,0,64,64,ink)
    +many(3,i=>{
      const y=21*i;
      return rect(0,y,64,18,'url(#deck)',1)+path(`M0 ${y+4}h37m6 0h19M12 ${y+12}h35`,'none','#8f5363',1.5)
        +disc(5+48*(i%2),y+9,2,ink)+disc(5+48*(i%2),y+7,1.2,honey);
    })+rect(0,0,64,3,'#ffbe76');
}

function vine() {
  return path('M34 0Q22 16 30 32T22 58','none',ink,6)
    +path('M34 0Q22 16 30 32T22 58','none','#80b865',3)
    +path('M29 24Q2 26 5 3Q28 3 29 24M31 34Q28 12 56 10Q57 32 31 34M25 54Q26 36 51 39Q45 61 25 54','#429371',ink,2)
    +path('M28 23 11 8M32 32 51 15M26 53 44 44','none','#bde97c',3)
    +disc(21,56,6,'#dd5f65')+disc(19,54,2,'#ffd378');
}

// Match gameplay proportions. All three have a continuous walkable top,
// with the dark underside and yellow lip shared by regular furniture.
function ride(colour,body) {
  return '<g transform="scale(.66666667 2.66666667)">' + body
    + rect(.65,.65,94.7,6.6,colour,2.5,ink,1.3)
    + rect(1.5,1.15,93,1.55,cream,.75)
    + path('M6 5h14M24 5h7M73 5h16','none',honey,1.2) + '</g>';
}

function escapement() {
  return ride('#dc734d',
    many(8,i=>rect(9+i*10,11,7,7,'#cb6a55',1,ink,1.4)
      +rect(10+i*10,14,5,2,honey,1))
    +rect(5,4,86,10,'#774259',5,ink,1.6)
    +many(8,i=>path(`M${13+i*10} 9l2 2 -2 2 -2 -2Z`,honey))
    +disc(48,13,10.3,ink)+disc(48,13,8.8,honey)+disc(48,13,6.8,'#49284f')
    +path('M48 8v5l4 2','none',cream,1.65)+disc(48,13,1.3,'#ff9561'));
}
function bell() {
  return ride('#387f90',
    many(6,i=>{
      const x=13+i*14, dy=i%2?6:8;
      const d=`M${x} 9q-5 4 0 7t-1 ${dy-3}`;
      return path(d,'none',ink,3.5)+path(d,'none',i%2?'#ff9cdb':'#8bfff3',1.65);
    })
    +path('M5 4H91Q90 17 76 12Q62 20 48 13Q34 20 20 12Q6 17 5 4Z','#604296',ink,1.5)
    +many(6,i=>path(`M${7+i*14} 7q6 7 12 0`,'none','#8bfff3',1.7))
    +many(2,i=>disc(41+i*14,10,1.5,cream)));
}
function saucer() {
  return ride('#ab5fa9',
    path('M4 6H92Q85 17 61 17Q58 23 48 23Q38 23 35 17Q11 17 4 6Z','#473c79',ink,1.6)
    +path('M36 14H60Q57 21 48 21Q39 21 36 14Z','#41cebf',ink,1.2)
    +path('M41 17q5 4 12 1','none','#c0fffa',1.7)
    +many(7,i=>disc(18+i*10,i===0||i===6?10:11,2.9,ink)
      +disc(18+i*10,i===0||i===6?10:11,1.9,i%2?'#ffbe74':'#c7f9ff')));
}

export function props() {
  const tiles = [
    timber(false), books(),
    rect(0,0,64,64,'url(#crate)',1,ink,3)+rect(26,1,12,61,'#ffcd84')
      +rect(0,2,64,10,'#e3955c',1,ink,1.5)+rect(25,1,14,13,'#ffdf94')
      +rect(4,20,19,21,'#ffe9ac',1)+path('M6 22h14M6 25h9M6 27h13M6 32h8M6 34h12','none','#ac6559',1)
      +path('M47 49V34l-4 5m4 -5 4 5m6 10V34l-4 5m4 -5 4 5M43 53H61','none','#703b54',2),
    rect(0,0,64,64,'url(#velvet)',6,ink,2)
      +many(6,i=>path(`M${i*13-24} 0l28 64M${i*13+12} 0l-28 64`,'none','#893959',1))
      +rect(0,27,64,4,'#ffb377')+rect(0,31,64,3,'#94334e')
      +many(5,i=>disc(6+i*13,30,2,honey)),
    timber(false)+rect(2,14,60,35,'#965064',4,ink,3)+rect(27,23,10,16,honey,6),
    timber(true)+rect(0,22,64,42,'#85445a')+rect(0,25,64,5,'#ce6763')+rect(0,49,64,15,ink),
    timber(true), rect(0,0,64,64,'url(#side)',1,ink,3)+rect(1,1,62,5,'#c4827e'),
    // Pickups and effects.
    path(star,'url(#gold)',ink,5)+path(star,'none',cream,2.5)
      +path('M13 28l13 -3 6 -12v19Z','#fffacf')+sparkle(38,31,7,'#fffcd2'),
    path(heart,'url(#berry)',ink,5)+path(heart,'none','#ffcca8',2.4)
      +path('M13 22Q14 14 22 16','none','#fff6d8',5),
    sparkle(32,32,31,'white'),
    path('M3 25C39 33 50 16 36 1Q82 32 34 62C57 27 26 52 3 25Z','#91f9df','#533880',2)
      +path('M5 32Q58 47 43 10Q72 38 5 32Z','white')+sparkle(33,17,11,cream)+sparkle(15,47,6,honey),
    door(false), door(true),
    path('M2 39Q3 19 12 28Q20 7 31 14Q35 28 44 19Q52 8 54 28Q64 31 62 42Q63 54 51 50Q46 65 35 52Q31 44 24 54Q13 65 9 46Q0 49 2 39','url(#toxic)','#412253',3)
      +path('M4 32Q8 18 13 26Q19 2 29 14Q36 29 43 18Q51 5 55 26Q62 23 62 37Q37 48 4 32','#adff69','#e9ff9f',2)
      +rect(13,23,12,4,'#ffffd0',2)+rect(38,27,10,3,'#ffffd0',2),
    many(3,i=>path(`M${13+i*18} 55C${28+i*18} 30 ${i*18-2} 29 ${14+i*18} 5Q${9+i*18} 13 ${20+i*18} 29Q${32+i*18} 49 ${13+i*18} 55`,'url(#steam)'))
      +rect(1,54,62,8,'#fa6546',2,ink,2)+many(8,i=>rect(5+7*i,55,4,5,cream,2)),
    // Light, shadows and the HUD.
    disc(32,32,32,'url(#halo)'),
    `<ellipse cx="32" cy="32" rx="32" ry="30" fill="#140d2d" opacity=".60"/>`,
    path('M4 12L32 50L60 12L32 20Z','#ffce61',ink,4)+path('M10 15L32 40L54 15L32 20Z',cream),
    disc(32,32,31,ink)+disc(32,32,29,'#ffca7d')+disc(32,32,26,'url(#panel)'),
    path('M1 62Q4 35 30 43Q12 8 36 1Q47 18 41 31Q53 16 63 25Q65 47 35 54L30 63Z','#51ad8c','#302344',2)
      +path('M28 62L34 15M34 49L55 32M28 56L10 48','none','#8de3a8',2),
    disc(32,32,28,'#98de51')+disc(26,28,22,'#c6ff69')+disc(20,18,8,'#faffab'),
    path(star,'#150f2b','#c49c99',4), path(heart,'#160e2f','#a27b95',4),
    controls(28), controls(22),
    rect(2,5,60,58,'#744664',13)+rect(2,2,60,53,'#ffdda0',12,ink,2),
    rect(1,2,62,61,'#160f2a',5.5)+rect(1,1,62,60,'url(#panel)',5,'#fdb978',.7)
      +rect(2.2,2.6,59.6,56.6,'none',4,'#905978',.35),
    path('M6 30H55M36 11L56 30L36 49','none',ink,13)+path('M6 30H55M36 11L56 30L36 49','none',cream,7),
    rect(0,0,64,64,'url(#shade)'),
    disc(32,32,28,'#ffffff'),
    path('M32 1L63 31L32 63L1 31Z',honey)+path('M32 9L55 31L32 55L9 31Z','#c16c67')+sparkle(32,31,19,cream),
    dieIcon, flowerIcon,
    bookstep(), stitch(), handle(), trail(), checkpoint(), furled(),
    dish(), towels(), clay(false), bamboo(), clay(true), mosaic(), slats(), vine(),
    escapement(), bell(), saucer(),
  ];
  if (tiles.length !== propNames.length) throw Error('Name each prop in layout.mjs');
  const sheet = atlas.sheets.find(s => s.file==='props.png');
  const [width,height] = sheet.size;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" stroke-linecap="round" stroke-linejoin="round">
  <defs>${[
    ['plank','#aa6159','#f3a35f'],['grain','#553047','#251733'],['side','#713848','#361d42'],
    ['velvet','#ff8b7c','#ab3864'],['crate','#d28254','#9b4b53'],['portal','#37bdbc','#fdf7ac'],
    ['shut','#523157','#291d42'],['berry','#ff706c','#e6285a'],['gold','#fff88c','#f69627'],
    ['panel','#41294a','#201732'],['toxic','#c7ff6d','#3c974c'],['steam','#fff2c1','#ff7953'],
    ['binding','#456aab','#39214c'],['quilt','#f77269','#ad305f'],['braid','#fff3a8','#c86236'],
    ['lacquer','#2f675f','#1b3247'],['sign','#219683','#156064'],['pennant','#ff873f','#e83646'],
    ['porcelain','#96f0ea','#425980'],['clay','#ec955d','#9d4056'],['reed','#4eb89b','#18435b'],
    ['tile','#377d91','#18304e'],['deck','#854858','#441d39']
  ].map(a=>linear(...a)).join('')}
    <radialGradient id="halo"><stop stop-color="white" stop-opacity=".92"/><stop offset=".5" stop-color="white" stop-opacity=".28"/><stop offset="1" stop-color="white" stop-opacity="0"/></radialGradient>
    <linearGradient id="shade" x2="0%" y2="100%"><stop stop-color="#140e28" stop-opacity=".8"/><stop offset="1" stop-color="#140e28" stop-opacity="0"/></linearGradient>
  </defs>
  ${tiles.map((t,i)=>{
    const [x,y,w]=sheet.frames[i].rect;
    return `<g transform="translate(${x} ${y}) scale(${w/64})"><svg x="0" y="0" width="64" height="64">${t}</svg></g>`;
  }).join('')}</svg>`;
}
