// Buddy is drawn in white ink on a 48-unit square, with x centred on zero.
// The tip, hips and paws have different rhythms. The crown stays round.
const white='#fff', ink='#392d3a', warm='#eee2d3', hair='#a89792';
const rad=Math.PI/180;
const {cos,sin,hypot,abs}=Math;
const path=(d,f=white,w=.66,c=ink)=>
  `<path d="${d}" fill="${f}" stroke="${w?c:'none'}" stroke-width="${w}"/>`;
const patch=(d,f)=>path(d,f,0);
const line=(d,w=.46,c=ink)=>path(d,'none',w,c);
const at=(x,y,a,art,sx=1,sy=1)=>
  `<g transform="translate(${x} ${y}) rotate(${a}) scale(${sx} ${sy})">${art}</g>`;
const oval=(x,y,rx,ry,f,w=0)=>
  `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${f}" stroke="${ink}" stroke-width="${w}"/>`;
const pair=draw=>draw(-1)+draw(1);

// The edge turns back very briefly at the flanks and haunches. Inflating
// changes just the cheeks. The skull, shoulders and belly stay put.
function coat(p) {
  const w=8.1+3.85*p, cheek=8+2.45*p;
  return path(`M0 -29.4
    C4.65 -29.4 7.28 -26 7.72 -21.3
    Q7.82 -20.45 7.9 -19.85L7.7 -20.17
    C${cheek} -19.1 ${w} -18.3 ${w} -16
    C${w} -13.3 ${cheek} -12.35 8.21 -11.29
    L8.47 -11.48Q8.56 -10.22 8.45 -9.12
    Q8.87 -7.02 8.3 -5.55L8.24 -6.11Q8.1 -4.81 7.21 -3.52L7.29 -4.11
    C4.7 1.53 -4.7 1.6 -7.29 -4.11L-7.21 -3.52
    Q-8.1 -4.81 -8.24 -6.11L-8.3 -5.55Q-8.87 -7.02 -8.45 -9.12
    Q-8.56 -10.22 -8.47 -11.48L-8.21 -11.29
    C-${cheek} -12.35 -${w} -13.3 -${w} -16
    C-${w} -18.3 -${cheek} -19.1 -7.7 -20.17
    L-7.9 -19.85Q-7.82 -20.45 -7.72 -21.3
    C-7.28 -26 -4.65 -29.4 0 -29.4Z`)
    + patch('M-7.73 -6.34Q-6.5 -3.61 -3.24 -2.74L-3.95 -3.48Q-1 -1.87 2.82 -2.83L2.22 -2.32Q6.35 -2.81 7.87 -6.23C6.28 1.81 -5.87 1.9 -7.73 -6.34',warm)
    + line('M-6.84 -24.5L-6.47 -25.28M-6.07 -25.84L-5.62 -26.3M6.28 -25.4l.52 1.23M7.27 -7.01l-.22 1.23M-6.03 -5l.96 .94M-1.4 -2.03l1 .28',.26,hair)
    + (p>.3?pair(s=>at(s*8,-11.1,0,line('M-1 .05Q.08 .29 1 -.32M1.41 -.54l.53 -.38',.3),s*p)):'');
}

function eye(mood,gaze,look,p) {
  if(mood==='nap') return line('M-2.03 -.18Q-.12 .99 2.03 -.18',.78);
  if(mood==='joy') return line('M-1.93 .53Q0 -1.66 1.93 .53',.86);
  return oval(0,0,2.46+.17*p,2.5+.17*p,white,.45)
    + oval(gaze,look,1.61+.18*p,1.63+.18*p,'#302431');
}

function face(pose) {
  const {yaw,mood,gaze,look,puff}=pose;
  // Put eyes on the curved head. An eye narrows to a sliver, disappears
  // around the side and stays hidden for the back view.
  const eyes=pair(side=>{
    const a=(yaw+side*31)*rad, near=cos(a);
    if(near<.13) return '';
    return at(6.65*sin(a),0,0,eye(mood,gaze,look,puff),Math.min(1,near*1.2));
  });
  const hatching=cos(yaw*rad)>.58 ?
    at(6.35*sin(yaw*rad),2.78,0,line('M-.78 -.21l.6 -.15M-.4 .16l.8 -.2M.23 .41l.54 -.11',.24,hair)) : '';
  return at(0,-21.18+look,0,eyes+hatching
    +(puff>.25?pair(s=>at(s*5.44,3.12,0,line('M0 0q.95 -.55 1.78 -.43M2.15 -.41l.68 .17',.31),s)):''));
}

// A single dark three-toed end peeks out of each soft, unjointed paw.
function paw(x,y,turn,side,length) {
  const toes='M-1 4.95L-1.17 6.99Q-.6 6.64 -.3 5.94L.12 7.48L.48 5.95L1.62 6.92L1.01 4.93Z';
  return at(x,y,turn,
    patch(toes,ink)
    + path('M-1.43 .18C-2.08 2.36 -1.65 5.76 -.08 5.82C1.69 5.9 2.04 2.25 1.66 -.26',white,.55)
    + patch('M-.05 5.53Q1.13 4.88 1.45 2.3Q1.41 5.38 -.05 5.53',warm),
    side,length);
}

function figure(p) {
  const c=cos(p.yaw*rad), s=sin(p.yaw*rad);
  let near='', far='';
  for(const side of [-1,1]) {
    const a=side<0?0:1;
    const hip=side*4.87*c-.75*s;
    if(!p.nest) far+=paw(hip,-3.99,-side*p.feet[a],side,.99);
    const arm=paw(5.88*side*c+3.9*s,-10.78,-side*p.arms[a],side,.94);
    if(3.9*c-5.88*side*s>0) near+=arm;
    else far+=arm;
  }
  return at(p.x,p.y,p.roll,far+coat(p.puff)+face(p)+near,p.width,p.height);
}

// Perched on the sofa. The tip tucks back towards the chin while the
// wide underside keeps a fixed point of contact at y=43.5.
function nest(lift) {
  return path(`M6.7 25.14Q7.92 24.5 9.77 24.66L9.38 24.49
    C13.85 22.7 18.63 25.14 20.26 28.52L20.24 28.06
    Q21.07 29.11 21.05 30.56L21.22 30.09Q21.89 34.72 18 37.86
    C10.1 44.92 -9.76 45.08 -17.35 37.98
    Q-21.55 34.32 -20.95 28.74
    C-20.43 ${23-lift} -15.97 ${21.26-lift} -13.36 ${21.13-lift}
    L-13.72 ${21.44-lift}Q-12.59 ${20.94-lift} -11.62 ${21.29-lift}
    L-12.01 ${21.48-lift}C-7.85 ${21.37-lift} -6.36 ${25.46-lift} -9.72 ${27.31-lift}
    Q-12.31 ${28.78-lift} -10.68 30.63
    C-7.06 34.91 9.94 34.93 11.11 29.02`)
    + patch('M-20.23 31.11C-17.51 42.32 10.11 44.65 18.42 35.03L18.04 35.97Q20 34.37 20.76 31.73C19.55 46.46 -19.5 47.17 -20.23 31.11',warm)
    + patch(`M-11.12 29.96Q-11.68 ${28.42-lift} -9.82 ${27.05-lift}Q-8.79 ${26.27-lift} -8.62 ${25.4-lift}Q-12.11 ${25.5-lift} -11.12 29.96`,warm)
    + line('M10.84 29.02l.42 -.93M11.47 27.66l.19 -.44M16.8 26.08l.75 .54M18.09 27.05l.4 .59M-17.77 34.3l.43 .65M-16.94 35.52l.89 .72M11.83 39.26l1.16 -.52',.29,hair);
}

// In flight the tail is a curved, tapering brush. Follow both edges of
// one cubic, then round the free end in its own tangent frame. This lets
// the tip lag through a turn without breaking the contour into segments.
function tail(p) {
  const {x,y,side,rise,hook,drag}=p;
  const reach=abs(side);
  const root=[x+side*1.6,y-6.7];
  const a=[x*(1-reach)+20.9*side,root[1]-4.8+(10.7+drag)*reach];
  const tip=[x*(1-reach)+hook*side,Math.max(6.75,y-rise)];
  const b=[x*(1-reach)+20.3*side,tip[1]+5.2-2.1*reach];
  const edge=[];
  const count=24;
  for(let i=0;i<=count;i++) {
    const t=i/count,u=1-t;
    const middle=k=>u*u*u*root[k]+3*u*t*(u*a[k]+t*b[k])+t*t*t*tip[k];
    const delta=k=>u*u*(a[k]-root[k])+2*u*t*(b[k]-a[k])+t*t*(tip[k]-b[k]);
    const dx=delta(0),dy=delta(1),len=hypot(dx,dy);
    const r=4.55+.48*sin(t*Math.PI)-1.16*t*t;
    edge.push({x:middle(0),y:middle(1),nx:-dy/len,ny:dx/len,r});
  }
  const end=edge[count], cap=[];
  for(let j=1;j<12;j++) {
    const a=j*Math.PI/12;
    cap.push({...end,nx:end.nx*cos(a)+end.ny*sin(a),ny:end.ny*cos(a)-end.nx*sin(a)});
  }
  const sweep=[...edge,...cap,...edge.reverse().map(e=>({...e,nx:-e.nx,ny:-e.ny}))];
  const xy=(e,r)=>`${(e.x+e.nx*r).toFixed(2)} ${(e.y+e.ny*r).toFixed(2)}`;
  const rim=[], inside=[];
  for(const [n,e] of sweep.entries()) {
    // Fine low fibres travel with the curve, never shimmer between frames.
    const tooth=[14,16,25,29,41,46].includes(n);
    const colourDepth=Math.max(0,e.ny)*.35;
    if(tooth) {
      const prev=sweep[n-1];
      rim.push(xy({...e,x:e.x*.75+prev.x*.25,y:e.y*.75+prev.y*.25},e.r+.17));
    }
    rim.push(xy(e,e.r));
    inside.push(xy(e,e.r*(1-colourDepth)));
  }
  const contour='M'+rim.join(' ');
  return patch(contour,white)+patch(contour+' L'+inside.reverse().join(' '),warm)
    +line(contour,.64)
    +[10,18,31,42,49].map(n=>line('M'+xy(sweep[n],sweep[n].r-.76)
      +' L'+xy(sweep[n+1],sweep[n+1].r-1.06),.28,hair)).join('');
}

export function brushBuddy(action,i,count) {
  const phase=i*2*Math.PI/count, w=sin(phase), c=cos(phase);
  const arc=sin(Math.PI*i/(count-1));
  const p={
    x:2.9,y:37.5,roll:4,width:1,height:1,yaw:9,gaze:.16,look:0,
    mood:'open',arms:[-7,-9],feet:[6,13],puff:0,nest:false,
    side:-1,rise:24,hook:10.9,drag:0,front:false,
  };
  switch(action) {
    case 'sleep':
      Object.assign(p,{
        x:.6,y:35.7,roll:-4+w*1.5,width:.92,height:.625+w*.023,
        yaw:-3,mood:'nap',look:.66,arms:[-11,-17],nest:true,lift:.35*w-.32*c,
      });
      break;
    case 'peek':
      Object.assign(p,{
        x:.55,y:35.7,roll:[-4,-5,-2,2,-2,6,5,3][i],
        height:[.625,.61,.76,.91,.88,.9,.85,.82][i],width:.92,
        yaw:[-3,-3,-9,-15,-14,15,17,9][i],gaze:i<5?-.27:.3,
        look:[.66,.28,-.12,-.38,.08,-.24,.16,.22][i],mood:i<2?'nap':'open',
        arms:[-11+17*arc,-17+38*arc],nest:true,lift:.86*w-.32*c,
      });
      break;
    case 'hop':
      Object.assign(p,{
        y:40-6.4*arc,roll:[3,6,9,12,9,3,-4,-5,0,5][i],
        height:[.78,.91,1.01,1.03,.99,.98,.98,.99,.91,.86][i],width:1+.07*c,
        yaw:11+9*arc,look:-.46*c,mood:i===0||i===9?'joy':'open',
        arms:[-9+78*arc,-13+108*arc],feet:[4+63*arc,7+19*arc],
        rise:19+5*arc-3*w,hook:10+3*w,drag:2*w,
      });
      break;
    case 'float':
      Object.assign(p,{
        y:37.5-1.58*w,roll:5+4*c,yaw:13+5*c,look:.36+.11*w,
        arms:[5-13*w,17-11*w],feet:[11+9*w,16-11*w],mood:i===6?'nap':'open',
        rise:24-3.35*w,hook:11.4-2.4*c,drag:1.8*c,
      });
      break;
    case 'cheer':
      Object.assign(p,{
        y:38.65-4.55*arc,roll:6*w,height:.91+.117*arc,
        yaw:7*c,gaze:.1*c,look:-.42*arc,mood:i===0||i===count-1?'open':'joy',
        arms:[-14+157*arc,-12+145*arc],feet:[3+36*arc,8+41*arc],
        rise:21+4*arc-2*w,hook:11-2*c,drag:2*w,
      });
      break;
    case 'sweep':
      Object.assign(p,{
        x:1.3,y:38+1.1*c,height:.91-.07*arc,
        roll:[-6,-11,4,19,13,6][i],yaw:[-4,-12,9,39,31,13][i],
        look:.54,arms:[-8+17*w,4+111*arc],feet:[17+26*arc,12],
        rise:[24,26,23,19,22,24][i],hook:11.5-2.4*c,drag:-2.2*w,
      });
      break;
    case 'circle': {
      // The paws pass behind the trunk on the far side. At half a turn
      // the root of the tail is in front and the face is entirely hidden.
      const lag=phase-.27, stride=sin(phase*2);
      Object.assign(p,{
        x:2.6*w,y:37.15-1.24*cos(phase*2),yaw:phase/rad,roll:8*w,
        height:.96+.03*cos(phase*2),width:1-.045*abs(w),gaze:.26*c,look:.22,
        arms:[5+37*stride,5-37*stride],feet:[12+32*stride,12-32*stride],
        side:-sin(lag),front:cos(lag)<0,rise:17+7*abs(sin(lag)),hook:11+2*c,
      });
      break;
    }
    case 'zoom': {
      // Two bounds make a stride. The forepaws trade places in the air.
      const bound=.5-.5*cos(2*phase);
      Object.assign(p,{
        x:-2.25,y:38.1-5.34*bound,roll:27+8*bound+3*w,yaw:39+12*bound,
        width:1.015-.12*bound,height:.78+.245*bound,gaze:.34,look:-.15,
        mood:i===3||i===4?'joy':'open',arms:[17+81*w,16-85*w],feet:[27-53*w,26+54*w],
        rise:21.1-2.45*bound+1.65*w,hook:12.9-1.65*c,drag:-1.7*c,
      });
      break;
    }
    case 'puff': {
      const amount=[0,.12,.68,1,1,.73,.29,0][i];
      Object.assign(p,{
        x:2.55,y:37.84+.8*c,roll:4+3*w,yaw:8*(1-amount),puff:amount,
        gaze:.19*(1-amount),look:.27*c,mood:i===1?'nap':'open',
        height:1-.055*w,arms:[-6+31*amount,-9+35*amount],feet:[8+15*amount,14+21*amount],
        rise:23.3+2.6*w,hook:11.8+3*amount,drag:1.7*c,
      });
      break;
    }
    default: throw Error('Unknown Brush Buddy action '+action);
  }
  const body=figure(p);
  if(p.nest) return body+nest(p.lift);
  const brush=tail(p);
  return p.front ? body+brush : brush+body;
}
