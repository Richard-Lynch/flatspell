import { readFileSync } from 'node:fs';
// Timing in fixed 60 Hz ticks per drawing. Each character can use its own
// grid. Only the exported rectangles and clip names reach the game.
const regular = (n, ticks) => Array(n).fill(ticks);
const swipe = [1,1,2,2,2,2,2];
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
  crouch: [10,10,12,9,5,12],
  slide: [3,4,4,4,4,4,4,4],
  special: [2,2,2,2,3,3,3,2,2,3],
  swing:swipe, 'swing-up':swipe, 'swing-down':swipe,
  sneak:regular(16,2), speak:[4,6,5,4,4,5,7,8],
};

export const characters = [
  { id:'richie', name:'Richie', role:'player', actions },
  { id:'iulia', name:'Iulia', role:'player', actions },
  { id:'bunny', name:'Dust bunny', role:'enemy', actions:{hop:[8,10,10,8,5,9,6,4]} },
  { id:'moth', name:'Moth', role:'enemy', actions:{fly:[4,5,4,5,4,5,4,5]} },
  { id:'wisp', name:'Candle wisp', role:'enemy', actions:{flicker:regular(10,5)} },
  { id:'brush-buddy', name:'Brush Buddy', role:'friend', actions:{
    sleep:regular(8,18), peek:[6,5,4,5,5,10,5,6],
    hop:[4,3,3,4,5,5,4,3,3,4], float:[10,10,10,10,10,10,5,10],
    cheer:[6,7,8,10,10,8,7,7], sweep:[6,7,7,7,7,6],
    circle:regular(16,3), zoom:regular(12,2), puff:[3,3,4,7,5,3,3,3],
  } },
  { id:'magic', name:'Spells', role:'effect', actions:{
    roll:regular(16,3), missile:regular(12,3), dive:regular(10,3),
    ember:regular(12,2), bloom:regular(12,2), slam:regular(12,2), shimmer:regular(12,2),
  } },
  { id:'melee', name:'Melee', role:'effect', actions:{ember:swipe, petal:swipe, hit:swipe} },
  { id:'loot', name:'Treasure', role:'effect', actions:{
    nug:regular(12,6), star:regular(12,7), heart:[10,4,5,4,5,4,8,29],
    magnet:regular(10,6), chest:regular(10,9), opening:[3,3,3,2,2,3,3,4,4,6],
  } },
  { id:'fixtures', name:'Doors & hazards', role:'effect', actions:{
    sealed:regular(12,9), unlock:regular(10,4), portal:regular(12,6),
    spill:regular(12,6), steam:regular(12,4), arc:regular(10,4),
    cap:regular(8,9), spring:regular(8,3),
    faucet:regular(8,8), droplet:regular(8,3), cascade:regular(12,2),
    splash:regular(12,3), conduit:regular(8,6), 'rail-spark':regular(12,3),
  } },
  { id:'ambient', name:'Little visitors', role:'effect', actions:{
    firefly:regular(8,5), leaf:regular(10,7), duck:regular(10,8), page:regular(10,6),
    sprout:regular(8,8), sprig:regular(8,7),
  } },
  { id:'bedtime', name:'Five more minutes', role:'effect', actions:{
    moon:[20,8,28], melt:[14,14,26], quilt:[14,16,24], waddle:[9,9],
  } },
];
export const propNames = [
  'floor','books','box','cushion','table','shelf','top','side',
  'star','heart','spark','spell','locked','open','spill','steam',
  'glow','shadow','marker','portrait','leaf','bubble','empty-star','empty-heart',
  'pill','badge','key','panel','arrow','shade','disc','gem',
  'die','flower',
  'bookstep','stitch','handle','trail','checkpoint','furled',
  'dish','towel','terracotta','bamboo','planter','mosaic','deck','vine',
  'clock-disc','jelly-bell','saucer',
];
// Layout and display size are independent of the brushes' logical drawing grid.
const quality = JSON.parse(readFileSync(new URL('./quality.json',import.meta.url)));
const {drawing,target,profiles,portrait,panel_columns,padding} = quality;
export const panelSize = [2*target[0], target[1]];
export const propGrid = drawing.props;
export const { stages } = JSON.parse(readFileSync(new URL('../stages.json',import.meta.url)));
export const scenes = stages.flatMap(stage => stage.rooms);
export const panels = scenes.map(room =>
  [room, ...[2,3,4,5].map(number=>room+'-'+number)]);
export const groups = [
  ...['richie','iulia'].map(name => ({name,actors:[name],...drawing.players})),
  {name:'pests',actors:['bunny','moth'],...drawing.pests},
  ...['wisp','brush-buddy','magic','melee','loot','fixtures','ambient','bedtime'].map(name =>
    ({name,actors:[name],...drawing[name]})),
];

// One-shots hold their last pose in game. The viewer gives them a short
// rest before repeating so rapid moves can be watched individually.
const loops = new Set(['idle','run','circle','zoom','cling','fly','sleep','float','crouch','sneak','flicker',
  'roll','missile','dive','nug','star','heart','magnet','chest',
  'sealed','portal','spill','steam','arc','faucet','droplet','cascade','splash','conduit','rail-spark','cap','firefly','leaf','duck','page','sprout','sprig','waddle']);
const sequence = (id, action, ticks) => ({
  looping:loops.has(action) || (id==='bunny' && action==='hop'),
  name:action, ticks, frames:ticks.map((_,i) => `${id}-${action}-${i+1}`),
});
const actors = characters.map(({id,name,role,actions}) => ({
  id,name,role, clips:Object.entries(actions).map(([action,ticks]) => sequence(id,action,ticks)),
}));
function sheet(name, names, {columns,cell,anchor}) {
  const side = name==='props' ? 64 : 48;
  const stride = cell+2*padding;
  return {
    file:name+'.png', size:[columns*stride,Math.ceil(names.length/columns)*stride],
    logical:[side,side], anchor:anchor ?? [side/2,side/2], cell, padding,
    frames:names.map((key,i) => ({
      name:key, rect:[(i%columns)*stride+padding, Math.floor(i/columns)*stride+padding,cell,cell],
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
  version:2, tick_hz:60, viewport:[480,270], target, profiles, portrait,
  panel_logical:[960,270], panel_size:panelSize, panel_columns,
  sheets:[...pages.map(p => p.meta),sheet('props',propNames,propGrid)],
  actors, props:propNames, scenes, panels,
};

// Keep each region on one line for useful diffs.
export function manifestText() {
  return JSON.stringify(atlas,null,2)
    .replace(/\{\s*"name": "([a-z0-9-]+)",\s*"rect": \[\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+)\s*\]\s*\}/g,
      '{"name": "$1", "rect": [$2, $3, $4, $5]}')
    .replace(/\[(?:\s*\d+,?)+\s*\]/g, value => '['+JSON.parse(value).join(', ')+']') + '\n';
}
