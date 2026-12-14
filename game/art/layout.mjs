// Timing in fixed 60 Hz ticks per drawing. Each character can use its own
// grid. Only the exported rectangles and clip names reach the game.
const regular = (n, ticks) => Array(n).fill(ticks);
const actions = {
  idle: [16,12,12,14,14,12,12,12,10,4,6,14],
  run: regular(16,3),
  rise: [3,3,4,5,5,6],
  fall: [3,4,4,5,5,5],
  cling: [10,9,9,10,10,4,7,9],
  hurt: [3,4,5,4,4,4],
  cast: [2,2,2,2,3,3,3,2,2,3],
  land: [3,4,4,4],
  cheer: [6,6,6,8,9,9,7,6,6,9],
  wave: [7,7,8,9,8,9,8,9,7,9],
  look: [11,5,9,15,16,10,5,13],
};

export const characters = [
  { id:'richie', name:'Richie', role:'player', actions },
  { id:'iulia', name:'Iulia', role:'player', actions },
  { id:'bunny', name:'Dust bunny', role:'enemy', actions:{hop:[8,10,10,8,5,9,6,4]} },
  { id:'moth', name:'Moth', role:'enemy', actions:{fly:[4,5,4,5,4,5,4,5]} },
  { id:'brush-buddy', name:'Brush Buddy', role:'friend', actions:{
    sleep:regular(8,18), peek:[6,5,4,5,5,10,5,6],
    hop:[4,3,3,4,5,5,4,3,3,4], float:[10,10,10,10,10,10,5,10],
    cheer:[6,7,8,10,10,8,7,7], sweep:[6,7,7,7,7,6],
  } },
];
export const propNames = [
  'floor','books','box','cushion','table','shelf','top','side',
  'star','heart','spark','spell','locked','open','spill','steam',
  'glow','shadow','marker','portrait','leaf','bubble','empty-star','empty-heart',
  'pill','badge','key','panel','arrow','shade','disc','gem',
];
export const propGrid = { columns:8, cell:192 };
export const scenes = ['bedroom','lounge','kitchen'];
export const groups = [
  { name:'richie', actors:['richie'], columns:6, rows:4, cell:192 },
  { name:'iulia', actors:['iulia'], columns:6, rows:4, cell:192 },
  { name:'pests', actors:['bunny','moth'], columns:4, rows:4, cell:192 },
  { name:'brush-buddy', actors:['brush-buddy'], columns:8, rows:6, cell:152 },
];

// One-shots hold their last pose in game. The viewer gives them a short
// rest before repeating so rapid moves can be watched individually.
const loops = new Set(['idle','run','cling','fly','sleep','float']);
const sequence = (id, action, ticks) => ({
  looping:loops.has(action) || (id==='bunny' && action==='hop'),
  name:action, ticks, frames:ticks.map((_,i) => `${id}-${action}-${i+1}`),
});
const actors = characters.map(({id,name,role,actions}) => ({
  id,name,role, clips:Object.entries(actions).map(([action,ticks]) => sequence(id,action,ticks)),
}));
function sheet(name, names, {columns,cell}) {
  return {
    file:name + '.png', size:[columns*cell,Math.ceil(names.length/columns)*cell],
    frames:names.map((key,i) => ({
      name:key, rect:[(i%columns)*cell, Math.floor(i/columns)*cell,cell,cell],
    })),
  };
}
export const pages = groups.flatMap(grid => {
  const frames = actors.filter(a => grid.actors.includes(a.id)).flatMap(a => a.clips.flatMap(c => c.frames));
  const capacity = grid.columns * grid.rows;
  return Array.from({length:Math.ceil(frames.length/capacity)}, (_,i) => {
    const name = frames.length > capacity ? grid.name + '-' + (i+1) : grid.name;
    const names = frames.slice(i*capacity,(i+1)*capacity);
    return {name,grid,meta:sheet(name,names,grid)};
  });
});

export const atlas = {
  version:1, tick_hz:60,
  sheets:[...pages.map(p => p.meta),sheet('props',propNames,propGrid)],
  actors, props:propNames, scenes,
};

// Keep each region on one line for useful diffs.
export function manifestText() {
  return JSON.stringify(atlas,null,2)
    .replace(/\{\s*"name": "([a-z0-9-]+)",\s*"rect": \[\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+)\s*\]\s*\}/g,
      '{"name": "$1", "rect": [$2, $3, $4, $5]}')
    .replace(/\[(?:\s*\d+,?)+\s*\]/g, value => '['+JSON.parse(value).join(', ')+']') + '\n';
}
