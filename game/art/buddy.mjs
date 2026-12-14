// Brush Buddy. A continuous round crown, two tiny paws, and a long tail.
// Coiled poses wrap the tail in front. Standing poses uncurl it behind the feet.
const ink='#35283e', milk='#fffdf1', down='#cec3b7';
const path=(d,fill,w=.94,stroke=ink) =>
  `<path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${w}"/>`;
const shade=(d,fill)=>path(d,fill,0);
const line=(d,c,w)=>path(d,'none',w,c);
const dot=(x,y,rx,ry,c,w=0)=>
  `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${c}" stroke="${ink}" stroke-width="${w}"/>`;
const at=(x,y,a,art,sx=1,sy=1)=>
  `<g transform="translate(${x} ${y}) rotate(${a}) scale(${sx} ${sy})">${art}</g>`;

// Break a few short lengths of outline with hairline strokes. Each cluster
// belongs to the local curve so it rides the animation without random noise.
function fur(x,y,angle,size=1,colour='#fffdf8',reverse=false) {
  // Keep the tips low and parallel to the contour, like the ends of a brush.
  // The narrower inner strokes follow the same grain as the broken edge.
  return at(x,y,angle,
    shade('M-2.4 .94L-2.44 -.17L-.93 -.52L-1.12 -.18L.26 -.58L-.01 -.15L1.63 -.37L2.26 .03L2.35 .92Z',colour) +
    line('M-2.61 -.12Q-1.86 -.42 -1.01 -.51L-1.32 -.17Q-.77 -.45 .28 -.52L-.05 -.13Q.51 -.35 1.35 -.31M1.73 -.27L2.25 -.13','#483649',.39) +
    line('M.66 .27L1.33 .14M1.56 .32L1.94 .28',down,.25),
    reverse ? -size : size,1);
}

function sparkle(x,y,r) {
  return at(x,y,8,path('M0 -4Q.5 -.8 3.3 0Q.55 .65 0 4Q-.5 .65 -3.3 0Q-.5 -.8 0 -4Z','#ffdc62',.84)
    + dot(0,0,.98,1.25,milk),r,r);
}

function eye(mood,dx,dy) {
  if (mood==='sleep') return line('M-1.95 0Q0 .62 1.95 0',ink,.79);
  if (mood==='happy') return line('M-1.99 .49Q0 -1.06 1.99 .49',ink,.87);
  return dot(0,0,2.52,2.58,'#fff',.43)
    + dot(dx,dy,1.62,1.63,'#342535');
}

function face(mood,dx,dy) {
  return at(-3.89,0,0,eye(mood,dx,dy)) + at(3.89,0,0,eye(mood,dx,dy))
    + line('M-7.26 2.08L-6.87 2.15M-6.5 2.17Q-5.92 2.31 -5.6 2.57M5.4 2.53Q5.9 2.19 6.32 2.15M6.74 2.1L7.15 2.06','#705867',.25)
    + line('M-.92 2.46L-.23 2.29M-.55 2.84L.42 2.56M.09 3.04L.75 2.86',down,.23);
}

function toes(x,y,angle) {
  return at(x,y,angle,shade('M-1.19 -.56L-1.52 1.88L-.52 .47L-.11 2.15L.43 .38L1.52 1.56L.98 -.68Z',ink));
}

function paw(angle,side) {
  return at(5.63*side,-9.21,angle*side,
    toes(.28,4.23,-8)
    + path('M-1.93 -1.49Q-2.69 1.49 -.87 4.02Q.56 5.18 1.82 3.14Q3.08 .96 2.48 -2.13','url(#fur)',.66),side,.91);
}

function foot(side,lift) {
  return at(5.81*side,-1.7-lift,side*(lift*12),
    toes(1.7,2.47,-13)
    + path('M-2.9 -1.7Q.87 3.29 2.21 2.49Q3.39 1.06 2.57 -3.67','url(#tuft)',.79),side,1);
}

// Three silhouettes for a short cheek puff while waking. The resting face
// continues straight down into the body in every other animation.
const cheeks = [
  'C8.1 -14.8 8.41 -12.36 8.9 -9.12Q9.72 -5.53 8.19 -3.21',
  'C9.22 -17.92 9.19 -14.42 8.13 -11.92Q10.08 -6.17 8.19 -3.21',
  'C10.68 -18.28 10.79 -13.76 8.4 -12.22Q7.97 -11.91 7.46 -11.75C9.57 -9.85 10.08 -6.17 8.19 -3.21',
];
const chin = [
  'C-10.12 -7.54 -8.09 -10.71 -8.06 -19.64Z',
  'Q-10.17 -7.82 -8.02 -11.66C-9.23 -14.08 -9.2 -17.37 -8.06 -19.64Z',
  'Q-10.17 -7.82 -7.45 -11.66C-10.48 -12.54 -11.33 -17.47 -8.06 -19.64Z',
];
function body(mood,dx,dy,arms,steps,curled,puff) {
  const outline = 'M-8.06 -19.64C-8.01 -24.93 -6.86 -29.21 -.16 -29.37C6.08 -29.55 8.02 -25.12 8.14 -19.72'
    + cheeks[puff] + 'Q5.62 .99 -.01 .24Q-6.2 .94 -8.48 -3.67' + chin[puff];
  const trunk=path(outline,'url(#fur)',.86)
    + shade('M-8.55 -8.52Q-8.26 -4.18 -3.62 -3.54L-4.61 -4.68Q-.33 -1.49 5.16 -3.72L4.52 -2.63Q7.1 -3.08 8.58 -7.74Q8.13 -.12 1.12 -.26Q-8.99 .56 -8.55 -8.52Z','#e6dfd2')
    + line('M-8.83 -7.8L-8.18 -6.33M-8.48 -5.92L-7.6 -4.65M6.84 -5.34L7.36 -6.38M1.66 -2.79L2.65 -3.2M-4.42 -2.48L-3.14 -1.94',down,.44)
    + fur(-2.92,-29.01,-13,.81) + fur(4.75,-28.18,34,.62,'#fffdf8',true)
    + (puff===2 ? fur(8.45,-19.46,43,.43,'#fdfbf5') + fur(-8.68,-19.12,-45,.42,'#fdfbf5',true)
    + fur(-8.43,-12.18,-143,.58,'#fcfaf3') + fur(8.11,-12.05,147,.57,'#fcfaf3',true)
    + line('M-7.72 -11.74L-7.09 -11.59M-6.73 -11.56L-6.5 -11.49M6.28 -11.38L6.83 -11.53M7.04 -11.47L7.54 -11.73',ink,.29)
      : fur(8.18+puff*.66,-16.8,89,.56,'#fdfbf5') + fur(-8.39-puff*.4,-14.2,-84,.62,'#fcfaf3',true))
    + fur(-8.5,-3.7,-118,.73,'#e6dfd2') + fur(8.06,-3.1,124,.78,'#e6dfd2',true)
    + at(dx*1.08,-21.47+dy,0,face(mood,dx,dy*.39));
  return (curled?'':foot(-1,steps[0])+foot(1,steps[1])) + trunk
    + paw(arms[0],-1) + paw(arms[1],1);
}

// A brush-shaped end trails the body, with a delayed lift on the bounding poses.
function uncurledTail(wave, lift, stretch) {
  const tip=-15.3-lift;
  const body=path(`M8.44 -1.86 C18.25 .84 23.08 -6.01 20.23 -12.34 Q17.23 -18.25 8.79 -15.05 Q-.59 -12.66 -4.94 -6.85 Q-15.61 -3.19 -12.41 ${tip+1.25} C-9.28 ${tip-2.15} -9.13 ${tip-6.5} -13.54 ${tip-6.56} C-21.79 ${tip-6.51} -23.4 -6.97 -17.14 -3.04 Q-12.36 .47 -2.34 -1.95Z`,'url(#tuft)')
    + line('M-19.09 -7.06Q-17.57 -1.97 -8.06 -2.47M11.78 -2.02Q17.45 -2.25 19.24 -6.65','#e0d7cc',1.36)
    + line('M-16.58 -8.6L-16.06 -7.14M-15.92 -6.51L-15.16 -5.78M13.11 -9.51L13.05 -8.54M12.78 -7.58L11.78 -6.86',down,.47);
  return at(0,-1.1,3*wave,body+fur(-13.67,tip-6.56,0,.78)+fur(-10.7,tip-5.51,42,.65)
    + fur(16.71,-15.1,27,.86,'#fffcf7',true)+fur(20.94,-8.66,93,.8,'#f7f2eb')
    + fur(-17.28,-3.17,-141,.7,'#ece6dc'),stretch,1);
}

function coil(wave,extend) {
  // A single swept contour. The inside edge stays clear of the eyes.
  const tip=-12.7-extend;
  return path(`M-18.05 -1.92 C-22.19 -5.75 -22.36 ${tip+.75} -16.06 ${tip-2.45} Q-11.5 ${tip-5.53} -8.08 ${tip-2.57} Q-5.35 ${tip-.24} -8.71 ${tip+2.85} C-14.23 -6.18 -4.58 ${-4.87+wave} 3.53 -6.05 Q9.38 -6.93 10.89 -10.82 C12.55 -16.4 21.82 -14.98 21.09 -6.84 Q19.9 .04 9.68 2.56 C1.42 4.92 -12.09 3.68 -18.05 -1.92Z`,'url(#fur)')
    + shade('M-19.98 -6.31C-17.45 1.35 3.92 3.08 13.55 -.93Q18.15 -2.37 20.32 -8.02Q18.53 3.01 2.55 3.03Q-15.32 3.31 -19.98 -6.31Z','#e7decf')
    + line('M-17.84 -3.78L-16.98 -2.6M-16.11 -2.07L-14.99 -1.43M-4.89 -3.69L-3.91 -3.23M9.67 -.74L11.04 -1.27M13.06 -2.67L14.43 -3.42',down,.43)
    + fur(-15.77,tip-2.56,-31,.77)+fur(-10.96,tip-3.81,4,.83,'#fffdf8',true)
    + fur(-7.52,tip+1.39,113,.68,'#fcf9f3')+fur(14.64,-13.89,-12,.75)
    + fur(19.63,-11.67,52,.74,'#fffdf8',true)+fur(21,-6.63,104,.6,'#faf6ec');
}

export function brushBuddy(action,i,count) {
  const phase=i/count*Math.PI*2, wave=Math.sin(phase), sway=Math.cos(phase);
  const arc=Math.sin(Math.PI*i/(count-1));
  let y=41, x=.15, lean=0, tall=1, wide=1, dx=.08, dy=0;
  let mood='open', stars='', curled=false, arms=[9,9], steps=[0,0];
  let puff=0, extension=0, lift=2+2*wave, stretch=.99;
  switch(action) {
    case 'sleep':
      curled=true; mood='sleep'; lean=-7+wave*2; tall=.71+.031*wave; wide=1.08;
      arms=[22,18]; extension=.65*wave; dy=.56;
      stars=at(-12-wave*1.3,17-1.8*i,0,dot(0,0,1.85,2.01,'#a6e7de',.48)
        + dot(-.59,-.71,.63,.61,milk),.55+i*.056,.55+i*.056);
      break;
    case 'peek':
      curled=true; tall=[.71,.76,.91,1.07,1.05,1,.98,1][i];
      lean=[-7,-8,-6,-9,-6,15,12,2][i]; extension=2.7*arc;
      mood=i<2?'sleep':'open'; dx=i<5?-.42:.42; dy=i===4?-.74:.14;
      arms=[4,-28*arc+4]; puff=[0,0,0,0,1,2,1,0][i];
      if(i>=3 && i<=5) stars=sparkle(15,10+wave,.82);
      break;
    case 'hop':
      y-=7.6*arc; tall=[.8,.95,1.03,1.01,.98,.98,1.02,1.02,.92,.8][i];
      wide=1+(1-tall)*.36; lean=[6,9,12,11,5,-2,-8,-5,3,5][i]; dy=-.51*sway;
      mood=(i===0 || i===9)?'happy':'open'; lift=1+6*arc;
      arms=[22-98*arc,13-109*arc]; steps=[3*arc,1.46*arc];
      break;
    case 'float':
      y=37-1.95*wave; lean=8+5*sway; dx=.3; dy=.48; lift=3.4-2.6*wave;
      arms=[-16+wave*12,-48+wave*17]; steps=[.6+wave*.5,1.2+wave*.78];
      mood=i===6?'sleep':'open';
      break;
    case 'cheer':
      mood=i===0 || i===count-1?'open':'happy'; y-=4*arc;
      lean=7*wave; tall=.97-.08*sway; arms=[19-164*arc,13-160*arc]; lift=5*arc;
      stars=sparkle(15+2*wave,11-4*arc,.68+.34*arc)+sparkle(-14,12-6*arc,.75);
      break;
    case 'sweep':
      lean=wave*19; tall=.87-.13*arc; dx=-.36; dy=.74; lift=8*arc;
      arms=[25+wave*38,30-wave*70]; stretch=.96+.055*wave;
      stars=sparkle(-17,12+7*sway,.61)+sparkle(-9,15+8*sway,.57);
      break;
    default: throw Error('Unknown Brush Buddy action '+action);
  }
  const torso=at(x,0,lean,body(mood,dx,dy,arms,steps,curled,puff),wide,tall);
  const figure=curled ? torso+coil(wave,extension) : uncurledTail(wave,lift,stretch)+torso;
  return at(0,y,0,figure)+stars;
}
