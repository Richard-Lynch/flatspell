import { ink, ivory, pen, dot, shape, paint, place, move } from './ink.mjs';
import { head, locks } from './faces.mjs';
import { selected } from './builds.mjs';
import { sample } from './motion.mjs';
import { swingPose } from './melee.mjs';

const radians = Math.PI/180;
const nearSkin = '#ffc28d';
const farSkin = '#df805d';
const socks = '#30304a';
const orange = '#ff7923';
const mint = '#7fffd1';

function trainer(him,near) {
  return him
    ? shape('M-2.98 -1.8Q-1.18 -.56 .14 -1.47L1.31 -2 2.89 -.06Q5.81 -.15 5.52 2.55L5.07 3.51H-3Z',near?'#fffcf5':'#dfd6de',1)
      + paint('M-2.67 -.88 -1.58 -.18 -1.08 1.29 -2.72 1.23Z','#958fae')
      + shape('M-3.14 1.55Q2.76 1.98 5.61 1.12L5.6 2.87Q5.37 3.61 3.89 3.61H-3.15Z',near?orange:'#e15021',.55)
      + pen('M-2.26 2.36H2.63','#ffca62',.42)
      + pen('M-.08 -.53 1.29 -.94M.75 .56 2.19 .11','#86748f',.43)
    : shape('M-2.35 -1.66Q-.23 -1.06 1.69 -1.85L2.13 -.19Q5.14 -.22 5.1 1.74L4.94 3.48H-2.53Z',socks,1)
      + shape('M-2.63 2.05Q3.72 2.38 5.1 1.51L5.16 2.89 4.76 3.57H-2.7Z',near?mint:'#3ab4aa',.61)
      + pen('M-.45 -.51 .99 -.9M.52 .64 1.94 .26',ivory,.54)
      + paint('M-2.1 -.91 -1.32 -.52 -1.22 .89 -2.1 .89Z','#9a74a2');
}

// Draw one tapered link in coordinates along the bone. Fall back to a
// rounded joint at a tightly folded knee instead of dividing by its length.
function bone(start,end,proximal,distal,colour,edge=.92) {
  const [x,y]=start, dx=end[0]-x,dy=end[1]-y;
  const length = Math.hypot(dx,dy);
  if (length<.22) return dot(x,y,proximal,proximal,colour,edge);
  return place(x,y,Math.atan2(dy,dx)/radians,
    shape(`M0 ${-proximal} Q${length*.55} ${-proximal} ${length} ${-distal} A${distal} ${distal} 0 0 1 ${length} ${distal} L0 ${proximal} A${proximal} ${proximal} 0 0 1 0 ${-proximal}`,colour,edge));
}

function leg(rig,near,[kx,ky,x,y,angle]) {
  const {him,b,hip,shift,change,rest} = rig;
  const side = near?-1:1;
  const root = [shift + side*b.waist*.57, hip-.62];
  const knee = [kx + rest*(side*3.5*(b.stance-1)+(!him&&near?2:0)), ky+change*.51];
  // Rotate about the ankle, then stop the outermost part of the sole
  // at the floor even on the rim of a rolling heel.
  const drop = 3.65*Math.cos(angle*radians)
    + (angle<0 ? -3.15 : 5.58)*Math.sin(angle*radians);
  const ankle = [x+rest*side*4*(b.stance-1),Math.min(y,45.65-drop)];
  const thigh = (him?2.51:2.4)*b.muscle;
  const calf = (him?2.06:1.76)*b.muscle;
  const trouser = near?'#49415c':'#312b48';
  const skin = near?nearSkin:farSkin;
  const cuff = [knee[0]*.63+ankle[0]*.37,knee[1]*.63+ankle[1]*.37];
  const thighFill = him?trouser:skin;
  return bone(root,knee,thigh,calf,thighFill)
    + bone(knee,ankle,calf,calf*.81,thighFill)
    + dot(...knee,calf+.08,calf+.06,thighFill)
    + (him
      ? pen(`M${knee[0]-calf*.67} ${knee[1]-.6}l1.59 .95`,near?'#7e729b':'#655077',.69)
      : bone(cuff,ankle,calf+.14,calf,socks,.76) + dot(...cuff,calf+.15,.64,near?mint:'#149684',.36))
    + place(...ankle,angle,trainer(him,near));
}

function tee(b) {
  const h=b.torso,s=b.shoulder,w=b.waist;
  return shape(`M${-s} ${-h+2.6}Q0 ${-h-3.94} ${s} ${-h+2.3}L${w+.18} -.7 ${w+.84} .34Q1.03 2.72 ${-w-.8} .06L${-w} -.77Z`,'#171520',1)
    + paint(`M${-s+.41} ${-h+2.73} L${-w+.02} -1.03 ${-w+2.38} -2.09 ${-w+1.16} -2.82 ${-s+2.84} ${-h+3.74} Q-1.61 ${-h+5.58} ${s-.47} ${-h+3.42}Q.52 ${-h-2.68} ${-s+.41} ${-h+2.73}Z`,'#302c40')
    + pen(`M${-w+.45} -1.07 Q-.06 .03 ${w-.72} -.88M-1.78 -1.59 -3.58 -2.5`,'#494055',.52)
    + place(s*.51,-h*.47,9,shape('M0 -1.27 1.26 -.32 .86 1.08 -.62 1.28 -1.21 -.34Z',orange,.4)
      + paint('M-.66 .34 .02 -.75 .81 .35Z','#693848'))
    + pen(`M-3.21 ${-h+.12} Q.63 ${-h+4.87} 4.31 ${-h+.21}`,'#4d4959',.79);
}

function top(b) {
  const h=b.torso,s=b.shoulder,w=b.waist;
  return shape(`M${-s*.97} ${-h+1.69} Q-.19 ${-h-2.09} ${s*.91} ${-h+1.09} Q${s+2.63} ${-h*.43} ${w} -2.79 L${w+.59} .5 H${-w-.4} Z`,nearSkin,.93)
    + shape(`M${-s-.26} ${-h+1.37}L-2.11 ${-h+.23}Q.94 ${-h+4.7} 3.03 ${-h+.28}L${s+.07} ${-h+1.27} Q${s+2.97} ${-h*.56} ${w} -2.77 Q-.24 -1.26 ${-w-.4} -2.34Z`,'#ffda63',.85)
    + pen(`M${-w+.27} -3.5 Q-2.05 -3.04 -.35 -3.39`,'#e57225',.73)
    + place(.66,-h*.54,-9,paint('M-.02 1.49Q-2.88 -.57 -1.28 -1.21Q-.69 -1.55 -.03 -.74Q1.37 -2.15 1.75 -.81Q2.07 -.14 -.02 1.49Z','#fc603f'));
}

function skirt(b,flare) {
  const w=b.waist,s=w+2.53;
  // The bias of the pleats follows the moving hem. Keep the waistband anchored.
  return move(`skewX(${flare})`,
    shape(`M${-w} -.8Q0 .07 ${w} -1.01L${s} 3.37 Q.5 5.08 ${-s} 3.18Z`,'#137067',1.01)
    + paint(`M${-w+.11} -.34L${-s+.75} 2.94L${-w+.52} 3.32L${-w+1.7} .21ZM-.9 .12L-1.49 3.72 .94 3.88 .67 .29ZM${w-1.33} -.05L${s-2.18} 3.44 ${s-.68} 3Z`,'#1f383f')
    + pen(`M${-s+1.53} 1.29 Q.11 2.95 ${s-1.66} 1.12M-2.46 .16 -3.43 3.17M1.92 .16 2.7 3.62`,'#72ecaf',.58)
    + pen(`M${-s+1.19} 2.18 Q-.19 3.74 ${s-1.01} 2.07M-1.64 .01 -2.29 3.63M2.76 -.11 3.79 3.43`,'#ffcb6c',.31))
    + shape(`M${-w-.52} -1.51Q.11 -.42 ${w+.41} -1.76L${w+.41} -.19Q.01 1.03 ${-w-.62} -.01Z`,ink,.58)
    + dot(1.43,-.46,.85,.78,'#ffb82b',.35);
}

function hand(him,open,skin) {
  if (!open) return shape('M-1.81 -1.63Q-.34 -2.87 .75 -1.91Q2.45 -1.85 2.23 .16Q1.97 2.52 -.02 2.22L-1.89 1.4Z',skin,.81)
    + pen('M1.67 -.77 .72 -.87 .47 -.41','#b46351',.49)
    + (him?'':pen('M1.28 .23 1.72 .36M.93 1.19 1.37 1.34','#1ab990',.73));
  const nails = dot(3.15,-2,.87,.49,mint,.24) + dot(3.49,.06,.89,.49,'#53f49a',.24)
    + dot(2.58,1.91,.76,.43,'#fcda5c',.22) + dot(.94,-3.31,.39,.52,mint,.26);
  return shape('M-1.6 -1.41Q.18 -5.31 1.22 -3.57L1 -1.82Q4.1 -3.56 4 -2.16L2.22 -.81Q5.53 -.84 4.01 .36L2 .72Q4.05 2.73 2.28 2.56L.22 1.78 -1.77 1.57Z',skin,.81)
    + (him?'':nails);
}

function arm(rig,near,[ex,ey,x,y,gesture]) {
  const {b,him,hip,lean,shift,change,rest} = rig;
  const side = near?-1:1;
  const skin = near?nearSkin:farSkin;
  const w = b.muscle;
  const sx=side*b.shoulder*.82,sy=2.77-b.torso;
  const shoulder=[shift+sx*Math.cos(lean*radians)-sy*Math.sin(lean*radians),
    hip+sy*Math.cos(lean*radians)+sx*Math.sin(lean*radians)];
  const elbow = [ex + side*((b.shoulder-4.5)*.46+rest*b.elbow),
    ey+change*.56-(b.torso-9)*.32-rest*b.wrist*.12];
  const wrist = [x+side*(Math.max(0,b.shoulder-5)*.49+rest*(him?b.elbow*.52:-.15)),
    y+change*.33-rest*b.wrist*.8];
  const angle=Math.atan2(wrist[1]-elbow[1],wrist[0]-elbow[0])/radians;
  const short = him ? .19 : .1;
  const hem=shoulder.map((c,j)=>c+(elbow[j]-c)*short);
  const shirt=near?'#181521':'#110f1b';
  return bone(shoulder,elbow,2.48*w,1.77*w,skin,.93)
    + bone(elbow,wrist,2.04*w,1.51*w,skin,.88)
    + dot(...elbow,1.9*w,1.95*w,skin)
    + (him
      ? bone(shoulder,hem,2.79*w,2.67*w,shirt,.88)
        + pen(`M${shoulder[0]-1.32} ${shoulder[1]-.92}L${hem[0]-1.74} ${hem[1]+.16}`,near?'#49405a':'#302d3e',1.06)
        + pen(`M${elbow[0]+.6} ${elbow[1]-1.71}l.74 1.33`,'#ba5951',.49)
      : bone(shoulder,hem,1.83*w,1.8*w,'#ffd058',.83))
    + (him && rig.action.startsWith('swing') && near===(rig.action!=='swing-up')
      && rig.i>0 && rig.i<5 ? ribbon(rig.action,rig.i,wrist) : '')
    + place(...wrist,angle,hand(him,gesture==='cast',skin)
      + shape('M-3.21 -1.81H-1.75V1.81H-3.21Z',him?ink:mint,.6)
      + (him?dot(-2.3,.22,.86,.93,orange,.45):pen('M-3.78 -1.36V1.41','#ffc648',.62)), w);
}

// A little loop of leather leads the ember. Draw it from the actual wrist
// instead of the unscaled key, so the buckle stays attached in all builds.
function ribbon(action,i,[x,y]) {
  const trail = {
    'swing-up': [[19,22,20,15],[16,12,16,5],[18,8,12,4],[21,11,18,9]],
    'swing-down': [[20,38,14,42],[10,43,6,43],[-2,44,-10,43],[-17,42,-20,36]],
    swing: [[14,13,18,17],[21,19,20,30],[21,32,19,39],[17,43,19,37]],
  };
  const [u,v,tx,ty] = trail[action][i-1];
  const d = `M${x} ${y}Q${u} ${v} ${tx} ${ty}`;
  return pen(d,ink,2.51) + pen(d,'#904026',1.33)
    + place(tx,ty,Math.atan2(ty-v,tx-u)/radians,
      shape('M-1.09 -1.3H1.03V1.31H-1.09Z','#ffbd39',.62) +
      pen('M-.54 -.64V.62','#914430',.55));
}

export function figure(id,action,i,count,b=selected(id),glasses=true) {
  const him=id==='richie';
  const swing=action.startsWith('swing');
  const [hipKey,leanKey,tilt,expr,near,far,handA,handB,sway]=swing
    ? swingPose(action,i,id) : sample(action,i,count,id);
  const low=['sneak','crouch','slide'].includes(action);
  const rest=['idle','speak','wave','look'].includes(action)?1:0;
  const lean = leanKey + b.lean*(rest || (action==='run'?.41:.06));
  const shift = b.hip*rest;
  const length = b.torso + 7.38*b.head;
  // At full extension the quiff arcs higher than the middle of the crown.
  const nod = Math.sin((lean+tilt+b.tilt*rest)*radians);
  const clearance = 11.9+Math.max(0,-nod*3.85);
  const minimum = clearance*b.head + 2.09 + length*Math.cos(lean*radians);
  const hip = Math.max(minimum,hipKey + (11-b.leg)*(low?.15:1));
  const change = hip-hipKey;
  const rig = {him,b,hip,lean,shift,change,rest,action,i};
  const face = (art)=>place(0,-length,tilt+b.tilt*rest,art,b.head);
  const torso = art=>place(shift,hip,lean,art);
  const hair = him?'':torso(face(locks(sway)));
  const hem = him?'':skirt(b,Math.sin(i*Math.PI*2/count)*Math.min(23,sway*.44));
  const pose = hair + leg(rig,false,far) + arm(rig,false,handB)
    + leg(rig,true,near) + torso((him?tee(b):top(b))+hem+face(head(id,expr,sway,glasses)))
    + arm(rig,true,handA);
  return action==='slide' ? move('translate(1.1 0) scale(.84 1)',pose) : pose;
}
