// Distances in the actor grid, angles in degrees. These are drawing proportions.
// Body contact with scenery is defined separately by the simulation.
function build(name, summary, sizes, posture, chosen = false) {
  const [head, torso, shoulder, waist, leg, muscle] = sizes;
  const [lean, tilt, stance, elbow, wrist, hip] = posture;
  return {name, summary, head, torso, shoulder, waist, leg, muscle,
    lean, tilt, stance, elbow, wrist, hip, chosen};
}

export const builds = {
  richie: [
    build('Lucky charm','Big head, little legs. Feet tucked close.',
      [1.03,8.4,6,5,9,.89],[1,-4,.8,.8,1,0]),
    build('Long stride','Upright with long shins and narrow shoulders.',
      [.69,12.1,5.6,4.5,17,.82],[-3,3,1.05,1,0,0]),
    build('Power roll','Deep stance, big forearms, square shoulders.',
      [.79,10.3,8.6,6.8,11,1.26],[11,-10,1.9,2.9,5,0]),
    build('Natural twenty','Broad chest and a relaxed, planted stance.',
      [.83,11.7,7.1,5.6,14.7,1.1],[3,-4,1.28,1.1,1.1,0],true),
    build('Low rider','Long reach with his weight on the front foot.',
      [.76,12.8,6,5.2,12.3,.98],[18,-11,1.68,-.8,2.6,-2]),
  ],
  iulia: [
    build('Button mushroom','A big cloud of curls over a tiny skirt.',
      [1.04,7.8,4.8,4.1,9.4,.86],[-4,6,.81,.33,1,0]),
    build('High kick','Very long legs and a straight dancer’s back.',
      [.7,10.9,4.2,3.3,18.3,.74],[-3,2,.92,.4,1,0]),
    build('Spring loaded','Wide feet and a low centre of gravity.',
      [.81,9.1,5.6,4.7,12.5,1.03],[12,-9,1.91,1.7,3.3,-1.3]),
    build('Kick turn','A tilted hip, long legs and a lifted chin.',
      [.83,9.8,4.6,3.85,15.6,.84],[-3,3,1.19,1.45,3.2,1.05],true),
    build('On the beat','Narrow stance and a forward lean, arms trailing.',
      [.89,10.3,4.6,3.6,12.3,.83],[17,-13,.84,-1.68,.5,-1.8]),
  ],
};

export function selected(id) {
  return builds[id].find(candidate => candidate.chosen);
}
