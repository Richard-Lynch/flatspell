// Facial animation pivots at the ears. A blink keeps the existing smile.
import { dot, ink, ivory, paint, pen, place, shape } from './ink.mjs';

const peach = '#ffcf9d';
const shade = '#ec8863';

function eyes(him, mood) {
  const focus = mood === 'focus';
  const surprised = ['fall','bright','laugh'].includes(mood);
  const eye = (far) => {
    const lash = him ? '' : pen(far
      ? 'M1.16 -1.34 2.76 -1.97 1.52 -.51M1.41 -1.42 2.07 -2.5'
      : 'M-1.4 -1.35 -3 -2.12 -1.88 -.43M-1.6 -1.46 -2.36 -2.61',ink,.58);
    if (mood === 'ouch') return pen('M-1.55 -1.34 1.27 .13 -1.41 1.13',ink,1.03);
    if (mood === 'blink' || mood === 'laugh' || (!far && mood === 'wink'))
      return pen(mood === 'blink' ? 'M-1.99 .16Q-.17 1.47 1.93 .21' : 'M-2 .53Q-.21 -1.72 1.88 .31',ink,.96)
        + (him ? '' : pen(far?'M1.12 .03 2.46 -.66':'M-1.52 .08 -2.67 -.5',ink,.61));
    const dx = mood === 'side' ? -.58 : mood === 'fall' ? -.09 : .35;
    const dy = mood === 'bright' ? -.25 : mood === 'fall' ? .28 : .05;
    return dot(0,0,2.15,2.17,ivory,.48) + place(dx,dy,0,
      dot(0,0,1.63,1.88,him?'#4896bb':'#7d3c31',.34) +
      dot(.14,-.24,1.21,1.43,ink) +
      (mood === 'bright' ? paint('M0 -1.7 .43 -.71 1.46 -.31 .43 .17 0 1.22 -.43 .17 -1.49 -.31 -.43 -.71Z',ivory)
        : dot(.55,-.98,.56,.56,ivory)) + dot(-.61,1,.29,.24,ivory))
      + pen('M-2.04 -.54C-1.74 -2.55 .92 -3.04 2.03 -.63',ink,him?.55:.9) + lash;
  };
  const brows = focus ? 'M-4.14 -3.71Q-1.96 -3.63 .19 -2.53M4.09 -2.64Q5.74 -3.43 7.32 -3.71'
    : surprised || mood==='ouch' ? 'M-4.04 -3.35Q-2.57 -5.31 .02 -4.09M4.24 -3.94Q6.13 -5 7.07 -3.55'
    : mood === 'side' || mood === 'wink' ? 'M-4.18 -2.58Q-2.16 -3.55 .11 -2.71M4.16 -3.99Q6.02 -5.01 7.41 -3.79'
    : 'M-4.07 -3.38Q-2.37 -4.44 .15 -3.52M4.14 -3.34Q6.17 -4.1 7.45 -3.27';
  return place(-1.81,0,him?0:-5,eye(false),1,focus?.87:1)
    + place(5.54,-.1,0,eye(true),.84,focus?.86:.97)
    + pen(brows,him?'#603131':'#782d30',him?.94:.72);
}

function mouth(him, mood) {
  const lipstick = him ? '#b4513e' : '#cf394c';
  const rim = him ? '#602c2b' : '#8d273c';
  if (mood === 'fall') return dot(0,.21,1,1.19,'#592135',.41) + pen('M-.37 .81Q0 .6 .43 .83','#ff8984',.47);
  if (mood === 'ouch') return shape('M-2.48 .66Q-.1 -1.94 2.31 -.28L2.28 .48Q.24 .21 -1.8 1.12Z',ivory,.54);
  if (mood === 'focus') return pen('M-1.38 .16Q-.12 -.05 1.64 .24',rim,.75);
  if (mood === 'side') return pen('M-2.28 -.56Q-1.94 .93 1.64 .14',rim,.72) + dot(-2.63,-.17,.23,.36,lipstick);
  if (mood === 'laugh' || mood === 'bright' || mood === 'talk') {
    const open = shape('M-3.32 -1.03Q-.57 -.2 3.25 -1.26C2.59 3.87 -2.15 3.63 -3.32 -1.03Z','#61172e',.56)
      + paint('M-1.97 1.16Q-.43 -.18 1.76 1.26Q.11 3.24 -1.97 1.16Z','#ff7781')
      + paint('M-2.78 -.69Q-.32 -.01 2.83 -.83L2.51 .04Q.09 .92 -2.38 .11Z',ivory);
    return place(0,-.19,-2,open,mood==='talk'?.68:1,mood==='laugh'?1:.8);
  }
  if (him) return shape('M-3.08 -.59Q-.25 .16 2.98 -.83Q.64 2.79 -2.3 .48Z',ivory,.55,rim)
    + pen('M-3.07 -.69Q-3.18 -.34 -3.4 -.27',rim,.45);
  return paint('M-2.94 -.38C-1.62 -.22 -.72 -.66 .15 -.18C.76 -.78 1.88 -.11 2.76 -.89 .94 2.12 -.95 1.58 -2.94 -.38Z',lipstick)
    + pen('M-2.95 -.52Q.02 .88 2.76 -.86',rim,.51) + pen('M-.61 .74 .17 .79','#ffaba0',.34);
}

function complexion(him,mood) {
  return shape('M-8.16 -3Q-7.03 -9 1 -8.84 8.52 -8.33 8.78 -1L8.77 1.36C9.82 4.85 7.53 7.18 4.55 8.03Q-1.7 9.21 -6.58 4.45Z','#ffdbb5',.97)
    + paint('M-7.68 -3.57 -4.14 -4.46Q-6.35 4.7 -.48 7.32L-6.03 4.69Z',peach)
    + dot(-4.15,2.52,1.78,.89,'#ff9b85') + dot(7.57,2.23,.98,.67,'#ffa183')
    + dot(2.73,2.16,.81,.45,shade) + eyes(him,mood);
}

const ear = shape('M-6.45 .27C-9.64 -2.28 -11.18 2.74 -7.88 4.01L-6.46 4.03',peach,.77)
  + pen('M-8.49 1.34Q-7.59 .82 -7.31 2.11','#bf6255',.57);

const specs = pen('M-7.22 -.69 -5.06 -.41M1.34 -.39Q2.27 -.96 2.99 -.43','#4a232b',.67)
  + dot(-1.79,.04,3.22,2.91,'none',.52,'#562832') + dot(5.57,-.02,2.67,2.75,'none',.5,'#562832')
  + pen('M-4.78 -.97Q-4.24 -2.51 -2.49 -2.71M3.48 -1.69Q4.14 -2.4 4.99 -2.5','#ffecac',.52);

function quiff(lift) {
  return shape('M-7.93 .04Q-10.23 -3.12 -8.42 -6.53Q-7.33 -8.49 -4.17 -8.95L-4.99 -10.19Q-2.25 -9.34 1.74 -10.7Q6.54 -12.35 9.63 -10.38L7.79 -9.64Q11.64 -7.99 9.21 -4.99Q8.67 -7.25 5.3 -6.34Q7.39 -4.44 4.79 -3.65Q5.38 -4.67 3.65 -5.32Q1.16 -6.18 -2.38 -5.33Q-4.42 -4.74 -5.31 -4.92L-6.33 .8Z','#512831')
    + paint('M-8.32 -4.26Q-7.59 -4.95 -5.62 -4.3L-6.39 -.36 -7.4 -.11Z','#814031')
    + place(0,0,lift,
      paint('M-7.83 -6.17C-6 -8.22 -2.12 -7.84 .77 -9.6Q3.87 -11.17 7.35 -10.44Q4 -9.79 2.45 -8.58 5.73 -9.76 8.96 -8.53Q5.13 -8.72 2.64 -7.65L3.81 -8.48Q.94 -6.18 -3.81 -6.58L-2.37 -7.46Z','#9a5335')
      + pen('M-4.24 -8.09Q-2.29 -8.18 -.18 -9.01M2.19 -9.98Q3.69 -10.54 4.93 -10.45','#f9ab5d',.65))
    + pen('M-8.7 -3.32 -8.69 -2.7M-3.88 -4.91Q-2.41 -5.13 -.96 -5.07','#ad6040',.54);
}

// The two swept halves move with the upper lip, independently of the jaw.
function moustache(mood) {
  const raised = ['laugh','bright','talk'].includes(mood);
  // Overlap the sideburns at both ends of the arc, including the high pose.
  const half = shape('M.14 .19C-2.26 -1.12 -3.28 1.26 -5.84 .68Q-5.54 1.87 -4.72 2.19L-5.26 2.28Q-4.48 3.29 -3.27 2.71L-3.51 3.08Q-2.58 3.12 -1.41 2.01Q-.95 2.28 .09 1.36Z','#71372c',.47,'#3d202b')
    + pen('M-.98 .61Q-2.08 .42 -3.39 1.49M-3.9 1.64 -4.28 1.63','#bb693d',.48);
  return place(2.42,raised ? 2.43 : 2.74,-2,
    place(.04,0,raised ? 3 : 0,half) + place(-.04,0,raised ? -3 : 0,half,-.9,1));
}

export function features(mood) {
  // Leave the cheeks open and let the beard follow the jaw, even when he laughs.
  const beard = shape('M-7.05 -1.47 -6.14 -.67Q-5.38 3.53 -2.69 3.94L-2.93 3.35Q-1.32 4.61 -1.27 6.28C-.29 8.27 4.65 8.65 5.96 6.22Q6.13 4.89 6.5 3.47L6.85 4.12Q8.25 3.76 8.91 2.16Q9.24 6.39 7.24 8.13L7.55 8.52Q4.65 10.93 .18 10.1L.33 10.66Q-2.9 9.8 -4.56 7.92L-4.46 8.64Q-7.59 6.71 -7.05 -1.47Z','#834537',.76)
    + paint('M-6.47 3.85Q-5.24 6.66 -1.5 8.09L-1.93 7.33Q1.63 9.19 5.98 8.03L4.29 9.5Q-5.06 10.19 -6.47 3.85Z','#542635')
    + pen('M-5.49 3.92 -4.66 5.14M-3.97 5.57 -3.38 6.24M-2.49 6.61 -2.11 7.05M6.17 7.27 6.84 6.54','#d8864e',.56);
  const lips = place(2.48,5.82,-2,mouth(true,mood),.99,.91);
  return {beard,lips,hair:moustache(mood)};
}

function richie(mood,sway,glasses) {
  const {beard,lips,hair} = features(mood);
  return complexion(true,mood) + beard + ear + quiff(-sway*.03)
    + lips + hair
    + (glasses?specs:'');
}

const clip = shape('M-1.47 .53Q-1.24 -.49 .04 -.63 1.25 -.56 1.49 .41L1.05 1.27Q-.14 2.05 -1.08 1.31Z',ivory,.5)
  + shape('M-2.44 -.31Q-1.76 -2.64 -.11 -2.7 1.83 -2.82 2.47 -.55C2.88 .96 -3.04 1.13 -2.44 -.31Z','#59e2b6',.61)
  + dot(-.7,-1.69,.63,.63,ivory) + dot(1.16,-.79,.39,.43,ivory);

export function locks(sway) {
  const drift = Math.min(6,sway*.07);
  return shape(`M-8 -5Q-11.54 -.61 -10.37 4.39C-9.1 8.72 ${-15-drift} 9 ${-11-drift} 13.6C${-9-drift} 15 ${-8-drift} 16 ${-11-drift} 17.72Q${-8-drift} 19.26 ${-6-drift} 16.33Q${-2-drift} 20.65 ${2-drift} 16.21Q6 17.74 6.74 14.45Q10.41 14.92 11.1 10.96C8.18 13.26 10.97 7.8 9.42 5.74Q12.52 -.38 6.17 -7.86Z`,'#a33129',1.1)
    + place(-drift,0,0,paint('M-9.78 5.12C-9.1 8.92 -13.79 10.28 -10.15 13.79Q-8.05 15.56 -9.09 17.02Q-6.27 15.67 -8.36 12.22Q-9.58 10.51 -6.9 7.94L-6.49 5.57ZM-3.1 9.58Q-2.68 11.56 -4.53 12.86C-5.86 14.33 -5.47 16.13 -3.45 16.76Q-4.65 14.98 -2.56 13.64Q-.19 11.58 -3.1 9.58Z','#ee5826')
      + pen('M-11.1 10.69Q-11.62 11.9 -10.19 13.22M-8.64 14.66 -8.25 15.14','#ffb044',.7))
    + paint('M7.32 4.43Q10.17 7.94 8.38 10.03Q6.91 11.83 8.37 13.65Q4.61 13.07 6.62 9.45Z','#f05a29');
}

function iulia(mood,sway) {
  const fringe = shape('M-9.37 .23C-12.26 -5.44 -6.15 -11.28 -.05 -10.49Q8.14 -12.02 10.01 -3.38Q10.72 -2.22 11.56 -2.32Q9.64 -.23 6.86 -2.37C4.96 -3.77 3.77 -5.15 3.43 -7.19Q1.21 -4.12 -2.98 -3.96L-1.35 -5.13Q-4.53 -4.47 -5.33 -1.64Q-5.91 .32 -6.83 1.83Z','#ea5423',.92)
    + paint('M-9 -2.07Q-9.09 -6.48 -4.6 -8.52Q-2 -9.71 .98 -9.33Q-2.41 -8.21 -5.3 -6.11L-4.34 -7.72Q-7.11 -6.11 -9 -2.07ZM4.41 -8.64Q8.03 -8.12 9.07 -4.35L7.64 -5.74Q8.03 -4.54 9.2 -3.45Q5.2 -4.74 4.41 -8.64Z','#ff9236')
    + pen('M-7.95 -5.75Q-6.4 -7.83 -3.9 -8.52M-2.28 -8.99 -.98 -9.13M5.72 -7.79Q6.81 -7.24 7.17 -6.53','#ffdb76',.68);
  const curl = place(-7,-.45,sway*.075,
    shape('M-1.82 -2.49Q.32 -.91 -.76 1.11C-3.7 5.14 2.71 6.36 -.03 10.44Q-1.27 12.38 -3.18 11.41C.17 10.12 -3.24 7.06 -3.43 5.67Q-4.73 .34 -1.82 -2.49Z','#e04a25',.8)
    + pen('M-2.87 2.18Q-3.27 4.33 -1.95 6.1M-1.45 7.11Q-.32 9.19 -1.51 10.22','#ffab43',.78));
  return complexion(false,mood) + place(2.49,4.69,-4,mouth(false,mood))
    + ear + fringe + curl + place(-7.29,-1.07,-22,clip,.87)
    + dot(-6.24,4.51,1.1,1.43,'#f3a12d',.53) + pen('M-6.86 4.58Q-6.89 3.84 -6.4 3.76',ivory,.55);
}

export function head(id,mood,sway=0,glasses=true) {
  return id==='richie' ? richie(mood,sway,glasses) : iulia(mood,sway);
}
