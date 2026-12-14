// Magic cells use a 64-unit canvas and share the players' warm/cool palettes.
const black = '#38162e', amber = '#ffd569', white = '#fffbc1', teal = '#80ffe8';
const TAU = 2*Math.PI;
const many=(n,fn)=>Array.from({length:n},(_,k)=>fn(k)).join('');
const g=(x,y,angle,inside,sx=1,sy=sx)=>`<g transform="translate(${x} ${y}) rotate(${angle}) scale(${sx} ${sy})">${inside}</g>`;
const line=(d,fill,stroke='none',w=1)=>`<path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${w}"/>`;
const disc=(x,y,r,c)=>`<circle cx="${x}" cy="${y}" r="${r}" fill="${c}"/>`;
const spark=(x,y,size,c,angle=0)=>g(x,y,angle,line('M0 -1Q.09 -.13 .89 0Q.11 .08 0 1Q-.1 .12 -.89 0Q-.09 -.15 0 -1Z',c),size);

// Project a regular icosahedron. Two pentagonal rings share ten side faces.
// The numeral sits on the most front-facing triangle as the die tumbles.
function d20(t) {
  const axis = t * TAU;
  const points = [[0,1,0],[0,-1,0]];
  for (let row=0;row<2;row++) {
    for (let k=0;k<5;k++) {
      const a=(k+row/2)*TAU/5;
      points.push([2*Math.sin(a)/Math.sqrt(5),(row?-1:1)/Math.sqrt(5),2*Math.cos(a)/Math.sqrt(5)]);
    }
  }
  const verts = points.map(([x,y,z])=>{
    const c=Math.cos(axis+.08), s=Math.sin(axis+.08);
    const a=x*c+z*s, b=z*c-x*s;
    const tilt=.23+.62*Math.sin(axis);
    return [32+28*a,32+28*(y*Math.cos(tilt)-b*Math.sin(tilt)),y*Math.sin(tilt)+b*Math.cos(tilt)];
  });
  const faces=[];
  for(let k=0;k<5;k++){
    const a=k+2, b=2+(k+1)%5;
    faces.push([0,a,b],[a,a+5,b],[b,a+5,b+5],[1,a+5,b+5]);
  }
  const sorted=faces.map(ids=>ids.map(i=>verts[i])).map(face=>{
    const centre=[0,1,2].map(i=>face.reduce((sum,v)=>sum+v[i],0)/3);
    return {centre,d:'M'+face.map(([x,y])=>x+' '+y).join('L')+'Z'};
  }).sort((a,b)=>a.centre[2]-b.centre[2]);
  const {centre:[x,y]}=sorted.at(-1);
  return g(32,32,t*360-12,g(-32,-32,0,
    sorted.map(({d})=>line(d,black,white,4.8)).join('')+
    sorted.map(({d,centre:[cx,cy,z]})=>{
      const palette=['#7b193c','#b82144','#e63536','#ff6332','#ff8f38','#ffb445'];
      const shade=Math.max(0,Math.min(5,Math.floor(2.25+z*3-(cx+1.3*cy-62)/13)));
      return line(d,palette[shade],black,2.35)+line(d,'none',amber,.94);
    }).join('')+
    g(x,y,10-t*35,line('M-5 -1.6Q-5 -4 -.9 -3.5L-.9 -.7 -5 2.8H-.5M1 -3H5V3H1Z','none',black,3.2)+
       line('M-5 -1.6Q-5 -4 -.9 -3.5L-.9 -.7 -5 2.8H-.5M1 -3H5V3H1Z','none',white,1.4),1.12)
  ));
}

function comet(t) {
  const bend=5*Math.sin(t*TAU);
  const shape=`M4 ${30+bend}Q20 ${21-bend} 30 22Q47 8 58 32Q48 55 30 42Q21 ${40-bend} 4 ${30+bend}Z`;
  return line(shape,'#1cb8ac','#83ffdf',2.2)
    +line(`M6 ${31+bend}Q22 ${29-bend} 40 30L45 39Q25 ${34-bend} 6 ${31+bend}`,'#efff9c')
    +many(6,k=>g(41,32,t*360+60*k,line('M0 -2C-9 -11 -3 -18 0 -15C4 -19 9 -10 0 -2Z',k%2?'#38ebcc':teal,'#28568d',1.5)))
    +disc(41,32,10,white)+spark(41,32,15,'white',t*180)
    +spark(16,15+bend,4,white)+spark(25,47-bend,3,teal);
}
function fire(t) {
  const a=TAU*t;
  const flick=5*Math.sin(a);
  return line(`M27 61C4 60 2 39 11 19Q10 34 20 33Q32 30 21 3Q42 16 39 33Q48 ${31+flick} 50 17Q67 57 33 61Z`,'#f34427','#ffe07d',2)
  +line(`M32 59C13 59 11 47 17 34Q19 44 25 40Q36 32 ${27+flick} 16Q46 36 39 46Q48 43 48 34Q57 56 32 59`,'#ffae27')
  +line(`M31 59C17 57 24 49 ${35+flick} 37Q32 49 41 49Q42 58 31 59`,white)
  +disc(12,13+flick,2,amber)+spark(42,10-flick,3,white);
}

function burst(id,t) {
  const cold=id==='bloom', flat=id==='slam', glitter=id==='shimmer';
  const outer=cold?'#04d4c6':glitter?'#6affa8':'#ff502d';
  const inner=cold?'#ccfff1':glitter?'#fff685':'#ffcd51';
  const r=4+22*(1-(1-t)**3);
  const left=1-t*(glitter ? .86 : .94);
  const circle=`M ${-r} 0a${r} ${r} 0 1 0 ${r*2} 0a${r} ${r} 0 1 0 ${-r*2} 0`;
  const wave=line(circle,'none',outer,4*left)+line(circle,'none',inner,2*left);
  const rays=many(8,k=>{
    const a=k*TAU/8+.1*t, x=r*Math.cos(a), y=r*Math.sin(a);
    return spark(x,y,left*(k%2?4:6.3)+.54,k%2?inner:'white',t*60+k*30);
  });
  if(flat) {
    return g(32,48,0,wave+rays,1,.37)
      +many(7,k=>g(32+(k-3)*t*6.8,47-Math.sin(Math.PI*t)*(11-Math.abs(k)*.35),11*(k-3),g(-32,-57,0,fire(t)),.09+.22*left,.12+.37*left));
  }
  return g(32,32,0,
    (!glitter ? wave : '')+
    (cold?many(6,k=>g(0,0,60*k+t*30,line('M0 0C-12 -9 -5 -22 0 -21Q11 -26 0 0',outer,inner,1.4),left)):'')+
    rays+spark(0,0,left*22,white,45+t*48)+spark(0,0,left*18,'white'));
}

export function magic(action,i,count) {
  const t=i/count;
  if(action==='roll') return d20(t);
  if(action==='missile') return comet(t);
  if(action==='dive') return fire(t);
  return burst(action,i/(count-1));
}
