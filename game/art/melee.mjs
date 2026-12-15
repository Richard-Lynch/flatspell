// Body keys share the rig in actors.mjs. Each row gives hip, lean, head tilt,
// hair lag, stance and the two elbow-to-hand chains. Frame 0 already moves.
const ready = [[-5,39,-5,42,0],[5,39,5,42,0]];
const brace = [[-6,39,-8,42,0],[8,38,7,42,0]];
const drive = [[-7,38,-11,40,20],[9,38,8,42,0]];
const pivot = [[-6,37,-9,38,42],[6,38,6,42,0]];
const lift = [[-4,37,-6,40,17],[5,37,5,42,0]];
const tuck = [[-7,34,-10,37,49],[7,33,9,37,-29]];
const kick = [[-6,34,-10,34,64],[9,32,12,34,-40]];
const drop = [[-5,37,-8,40,22],[6,37,8,40,-12]];

const poses = {
  // Richie plants his heel and scoops down. Iulia turns on her toe and lifts.
  swing: {
    richie: [
      [35,-6,3,0,brace,[-8,25,-6,20],[9,31,11,33]],
      [34,10,-13,0,drive,[4,26,11,20],[5,32,2,36]],
      [35,18,-17,0,drive,[7,27,16,27],[5,33,2,37]],
      [37,22,-18,0,brace,[7,33,14,37],[3,33,-3,35]],
      [37,15,-11,0,brace,[3,35,6,39],[7,33,5,36]],
      [35,6,-6,0,ready,[-3,34,1,35],[8,31,10,33]],
      [34,1,-4,0,ready,[-7,31,-5,35],[7,30,9,33]],
    ],
    iulia: [
      [38,11,-2,5,brace,[-5,36,2,38],[8,28,10,24]],
      [36,17,-14,21,drive,[6,34,13,33],[4,34,-2,36]],
      [34,14,-19,41,pivot,[6,28,15,25],[4,32,-2,34]],
      [33,3,-15,52,pivot,[5,24,13,18],[3,32,-3,34]],
      [34,-6,-7,36,lift,[1,28,9,22],[6,32,9,35]],
      [35,-3,4,16,ready,[-3,32,3,30],[8,29,12,30]],
      [35,1,-3,2,ready,[-7,31,-5,35],[8,30,10,34]],
    ],
  },
  'swing-up': {
    richie: [
      [37,-2,-13,0,brace,[-9,33,-10,29],[9,32,14,28]],
      [34,-8,-13,0,brace,[-10,29,-12,33],[11,23,13,16]],
      [32,-12,-17,0,lift,[-10,29,-12,35],[10,19,8,9]],
      [33,-13,-12,0,lift,[-10,31,-10,35],[11,20,11,11]],
      [34,-7,-14,0,ready,[-9,32,-7,36],[11,22,14,16]],
      [36,1,-12,0,ready,[-8,32,-7,35],[11,28,14,26]],
      [35,1,-6,0,ready,[-7,32,-6,36],[8,31,9,34]],
    ],
    iulia: [
      [37,10,-19,8,brace,[-3,35,2,31],[10,29,15,23]],
      [34,6,-17,25,pivot,[-10,24,-12,18],[12,22,12,15]],
      [32,2,-24,35,pivot,[-11,20,-10,10],[13,26,16,21]],
      [32,-4,-17,47,lift,[-14,21,-14,12],[11,27,16,27]],
      [34,-6,-11,31,ready,[-13,25,-15,19],[10,28,14,31]],
      [36,2,-8,13,ready,[-10,29,-13,28],[9,31,13,34]],
      [35,1,-4,5,ready,[-7,32,-7,35],[7,30,9,34]],
    ],
  },
  // Tuck the knees clear of the falling hand, then open out into the bounce.
  'swing-down': {
    richie: [
      [33,7,12,0,drop,[2,27,10,25],[11,24,12,20]],
      [32,15,12,0,tuck,[4,32,10,38],[11,24,14,20]],
      [32,21,8,0,kick,[0,35,2,43],[12,25,17,23]],
      [33,15,9,0,kick,[-6,35,-4,42],[12,26,16,27]],
      [33,5,10,0,tuck,[-10,32,-11,38],[10,26,14,29]],
      [32,-2,12,0,tuck,[-11,27,-14,31],[9,25,13,26]],
      [34,-2,10,0,drop,[-9,26,-13,23],[9,27,12,24]],
    ],
    iulia: [
      [34,-4,19,43,drop,[-11,26,-14,23],[10,27,12,31]],
      [33,2,19,53,tuck,[-10,31,-9,38],[9,24,12,20]],
      [32,10,19,64,kick,[-5,34,-2,41],[12,24,14,19]],
      [32,17,9,69,kick,[3,34,7,39],[12,25,17,23]],
      [33,12,8,60,tuck,[5,32,10,34],[11,27,16,26]],
      [33,5,9,47,tuck,[-4,30,2,34],[9,27,14,28]],
      [34,0,11,38,drop,[-10,27,-12,29],[10,26,13,23]],
    ],
  },
};

export function swingPose(action,i,id) {
  const [hip,lean,tilt,sway,legs,near,far] = poses[action][id][i];
  const open = id === 'iulia' && i > 0 && i < 5;
  const expression = i < 4 ? 'focus' : i === 4 && open ? 'bright' : 'smile';
  return [hip,lean,tilt,expression,...legs,open ? [...near,'cast'] : near,far,sway];
}

const sun = '#ffd659', cream = '#fffed2', mint = '#99ffdb';
const path = (d, fill, stroke='none', w=1) =>
  `<path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${w}"/>`;
const place = (x,y,turn,scale,drawing) =>
  `<g transform="translate(${x} ${y}) rotate(${turn}) scale(${scale})">${drawing}</g>`;
const many = (n,draw) => Array.from({length:n},(_,k)=>draw(k)).join('');
const glint = colour => path('M0 -1Q.12 -.12 .78 0Q.12 .12 0 1Q-.12 .12 -.78 0Q-.12 -.12 0 -1Z',colour);

// Strong silhouettes for the spell meter. The same shapes spin off the arc.
const hex = 'M0 -27L24 -13V13L0 27L-24 13V-13Z';
const die = path(hex,'#ed4a28','#541f3b',9) +
  path('M-24 -13L0 -27L16 -9H-16Z','#ffbc31') +
  path('M-16 -9H16L0 17Z','#ff9f2e') +
  path('M24 -13V13L0 27V17L16 -9Z','#b62b41') +
  path('M0 -27L-16 -9L0 17L16 -9L0 -27M-24 -13L-16 -9H16L24 -13M-24 13L-16 -9M24 13L16 -9M0 17V27',
    'none','#7e2440',3.5) + path(hex,'none',cream,4);
const petal = path('M0 1C-12 -5 -12 -23 -4 -26Q0 -28 4 -26C12 -23 12 -5 0 1Z','#2becad','#24537b',3)
  + path('M1 -7Q-4 -16 -1 -23Q9 -20 1 -7Z',mint);
const flower = many(6,k => place(0,0,k*60,1,petal))
  + '<circle r="11" fill="#ffb62f" stroke="#21526e" stroke-width="3"/>'
  + place(0,0,0,10,glint(cream));
export const dieIcon = place(32,32,0,1,die);
export const flowerIcon = place(32,32,0,1,flower);

// Arc in the 64-unit overlay. The hand lies on the left, the outer edge on
// the right. The head and trailing edge move independently around the sweep.
const sweep = [
  [-72,-4,.78], [-80,34,1], [-78,70,1], [-57,82,.91],
  [-18,85,.65], [17,86,.44], [49,86,.24],
];
function trail(i, cool) {
  const [start,end,power] = sweep[i];
  const point = (u,offset=0) => {
    const theta = (start + u*(end-start))*Math.PI/180;
    return [11+(42+offset)*Math.cos(theta), 32+(20+offset*.8)*Math.sin(theta)*(cool?-1:1)];
  };
  const mark = (u,r) => point(u,r*power).join(' ');
  const scatter = many(4,k => {
    const [x,y] = point(.07+k*.25, k%2 ? -15 : 6);
    const turn = 54*i + 137*k;
    const scale = .44+.56*power;
    return place(x,y,turn,scale*(k%2 ? .115 : .095),cool ? petal : die)
      + place(x-3,y+1,-turn,scale*3,glint(cream));
  });
  const [x,y] = point(.89,-1);
  const tip = place(x,y,47*i,.2*power,cool ? flower : die);
  if (cool) {
    // A softly folded ribbon with one narrow strand curling across it.
    const ribbon = `M${mark(0,0)}Q${mark(.25,9)} ${mark(.46,4)}
      T${mark(1,1)} Q${mark(.87,-10)} ${mark(.61,-7)}
      C${mark(.37,-4)} ${mark(.24,-13)} ${mark(0,0)}Z`;
    return path(ribbon,'#10cca4','#135979',2.8*power)
      + path(ribbon,'none',mint,1.35*power)
      + path(`M${mark(.05,-2)}Q${mark(.26,6)} ${mark(.44,2)}
          T${mark(.98,0)} Q${mark(.77,-6)} ${mark(.52,-2)}
          Q${mark(.27,0)} ${mark(.05,-2)}`,cream)
      + path(`M${mark(.04,-12)}C${mark(.42,-16)} ${mark(.72,12)} ${mark(.96,7)}`,'none','#b9ff87',1.9*power)
      + scatter + tip;
  }
  // Angular bristles and broken facets follow the orange brush.
  const brush = (...points) => 'M'+points.map(([u,r])=>mark(u,r)).join('L')+'Z';
  const edge = brush([0,0],[.28,3],[.21,6],[.56,4],[.82,6],[.75,2],[1,1],
    [.89,-7],[.91,-11],[.72,-8],[.43,-11],[.52,-6],[.17,-7],[.28,-3]);
  return path(edge,'#f35123','#8a2741',3*power) + path(edge,'none',sun,1.4*power)
    + path(brush([.06,0],[.45,2],[.68,0],[.8,2],[.97,0],[.74,-6],[.64,-4],[.42,-8],[.52,-3]),sun)
    + path(brush([.26,0],[.47,1],[.67,-1],[.9,0],[.76,-4],[.65,-2],[.43,-3]),cream)
    + path(brush([.13,-10],[.46,-13],[.55,-11],[.73,-13],[.57,-9]),'#ff9741')
    + scatter + tip;
}

// A sharp contact flash breaks into alternating warm and cool flecks.
function hit(i) {
  const radius = [6,12,16,20,23,25,26][i];
  const scale = [1,1,.86,.69,.48,.28,.16][i];
  const flare = path('M0 -19L4 -6L15 -13L8 -2L20 2L6 5L10 16L0 8L-13 17L-7 5L-19 1L-6 -4L-12 -15L-3 -7Z',
    cream,'#e86537',3);
  return many(8,k => place(32,32,45*k+i*3,1,
    place(0,-radius,0,scale,path('M0 -8L3 0L0 7L-3 0Z',k%2 ? mint : sun,cream,1.2))))
    + place(32,32,i*6,scale,flare + place(0,0,0,15,glint('white')));
}

export function melee(action,i) {
  return action === 'hit' ? hit(i) : trail(i,action === 'petal');
}
