import assert from 'node:assert/strict';
import { sample } from './motion.mjs';

export function checkSneak(name, {width:w,height:h,data}) {
  const frame = /^(richie|iulia)-sneak-(\d+)$/.exec(name);
  if (!frame) return;
  const i = Number(frame[2])-1;
  assert(i>=0 && i<16, name);
  const [,,,,near,far] = sample('sneak',i,16,frame[1]);
  const [plant,swing] = i<8 ? [near,far] : [far,near];
  const step = i%8;
  assert.deepEqual(plant.slice(2),[7-1.75*step,42,0],name);
  if (step===0) assert.deepEqual(swing.slice(2),[-7,42,0],name);
  else assert(swing[3]<42,name+' drags its foot');

  // Check both ends of each planted sole, then the outlined footprint at
  // the ankle anchor. Only the handoff poses may leave two footprints.
  const feet = step===0 ? [7,-7] : [plant[2]];
  const alpha = (x,y) => data[(Math.floor(y*h/48)*w+x)*4+3];
  for (const foot of feet) for (const dx of [-1.5,3.5]) {
    const x = Math.floor((24+foot+dx)*w/48);
    assert(alpha(x,45.5)>=192,name+' lifts a planted shoe');
  }
  for (let x=0;x<w;x++) {
    const dx = (x+.5)*48/w-24;
    if (alpha(x,46.25)>=128)
      assert(feet.some(foot=>dx>=foot-4 && dx<=foot+7),name+' scuffs the floor');
    assert(!alpha(x,9) && !alpha(x,47.5),name+' exceeds crouch clearance');
  }
}
