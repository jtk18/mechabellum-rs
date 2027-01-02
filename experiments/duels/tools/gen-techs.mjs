// Writes experiment files that compare techs, and the queues that fight them (see README.md):
//   node experiments/duels/tools/gen-techs.mjs
// anti-air/: what each anti-air tech adds, against air alone and with Crawlers on the ground too.
// all-techs/: every tech of every unit against chaff, a medium mech, a giant and air.
import fs from 'node:fs';
import { UNITS, place, slug } from './gen.mjs';

const DUELS = 'experiments/duels';
Object.assign(UNITS, { Sandworm: [400, 4, 4], 'War Factory': [800, 5, 5], Abyss: [800, 7, 7], Mountain: [800, 7, 7] });

// Each unit's techs, read from the panel list in the tool so there's one copy of them.
const panel = fs.readFileSync('crates/grounds/src/lib.rs', 'utf8');
export const TECHS = Object.fromEntries([...panel.matchAll(/^ {8}"([^"]+)" => \(.*?, &\[(.*)\]\),\r?$/gm)]
  .map(([, u, l]) => [u, [...l.matchAll(/"([^"]+)"/g)].map(m => m[1])]));

// How many of the south's unit: about 400 supply, and two of the dearer ones.
const fielded = u => (UNITS[u][0] === 100 ? 4 : UNITS[u][0] === 800 ? 1 : 2);
const line = (u, [x, y], sign) => `[unit="${u}" at=${x},${sign * y} level=1]`;

// Where packs of Crawlers stand, nearest first: spots that landed exactly in experiments/duels/techs.
const CHAFF = '-7.5,8 -13.5,8 -1.5,8 -19.5,8 4.5,8 -7.5,11 -13.5,11 -1.5,11 -19.5,11 4.5,11 -25.5,8 10.5,8 -25.5,11 10.5,11 -7.5,14 -13.5,14 -19.5,14 -25.5,14 10.5,14 -19.5,17 -25.5,17 -7.5,17'
  .split(' ').map(p => p.split(',').map(Number));
// Where anything else stands: about 16 squares from the south's front, a square between units, then
// a second row behind the towers.
const spotsFor = unit => {
  const [, w, d] = UNITS[unit];
  const [x, y] = [w % 2 ? 0.5 : 0, d % 2 ? 0.5 : 0];
  return [d > 4 ? 22 : 14, d > 4 ? 28 : 22].flatMap(row => [-8, -14, -20, -26].map(c => [c + x, row + y]));
};

// Sets of techs on `unit` against as many of `enemy` as they beat, starting at equal supply.
// `escort` Crawler packs stand in front of the enemy in every fight.
function compare(dir, name, unit, enemy, tries, about, { escort = 0, n = fielded(unit) } = {}) {
  const [price] = UNITS[enemy];
  const even = Math.max(1, Math.round((n * UNITS[unit][0]) / price));
  const most = Math.min(enemy === 'Crawler' ? CHAFF.length : 8, even * 3);
  const front = 1 + UNITS[unit][2] / 2;
  const spots = (enemy === 'Crawler' ? CHAFF : spotsFor(enemy)).slice(0, most);
  const step = even > 6 ? 2 : 1;
  const file = `${DUELS}/${dir}/${name}.md`;
  fs.mkdirSync(`${DUELS}/${dir}`, { recursive: true });
  const keep = escort ? ` keep=${escort}` : '';
  const text = `# ${unit} against ${enemy}s${escort ? ' with Crawlers' : ''}

${about} All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the ${enemy}s until it's known how many it beats. See [README.md](README.md).

\`\`\`text
${tries.map(t => `[try techs="${t.join(', ')}" packs=${even} step=${step}${keep}]`).join('\n')}
[board map="Railway Town" round=2]
[side name="${unit}" half=south]
${place(unit, n, front, true).map(p => line(unit, p, -1)).join('\n')}
[/side]
[side name="${enemy}" half=north]
${[...place('Crawler', escort, 8, true).map(p => line('Crawler', p, 1)), ...spots.map(p => line(enemy, p, 1))].join('\n')}
[/side]
[/board]
\`\`\`
`;
  // A file already there with the same contents keeps its results.
  fs.writeFileSync(file, text);
  return file;
}

const R = 'Range Enhancement', S = 'Aerial Specialization';
// Units that hit air only with a tech, then those a tech makes better at it.
const GRANT = {
  Fortress: [['Anti-Air Barrage'], ['Fang Production'], ['Anti-Air Barrage', 'Fang Production']],
  Sabertooth: [['Anti-Air Missile'], ['Anti-Air Missile', R]],
  Sandworm: [['Anti-Aerial'], ['Anti-Aerial', 'Strike']],
  'Void Eye': [['Aerial Mode'], ['Aerial Mode', R]],
  Arclight: [['Anti-Aircraft Ammunition'], ['Anti-Aircraft Ammunition', R]],
  Tarantula: [['Anti-Aircraft Ammunition'], ['Anti-Aircraft Ammunition', R]],
  Mountain: [['Anti-Aircraft Ammunition'], ['Anti-Aircraft Ammunition', R]],
};
const BOOST = {
  Mustang: [[], [S], [R], [S, R]], Marksman: [[], [S], [R], [S, R]], Farseer: [[], [S], [R], [S, R]],
  Typhoon: [[], ['Air Defense Mark'], [R], ['Air Defense Mark', R]], Wasp: [[], [S], [R], [S, R]],
};
const queue = [];
const sets = { ...GRANT, ...BOOST };
const air = (e, escort) => {
  for (const [u, tries] of Object.entries(sets)) {
    if (u === e) continue;
    const t = escort ? tries.slice(0, 2) : tries;
    queue.push(compare('anti-air', `${slug(u)}-vs-${slug(e)}${escort ? '-with-crawlers' : ''}`, u, e, t,
      escort ? 'The same with two packs of Crawlers on the ground in front: does it still shoot the air?' : 'What do its anti-air techs add?', { escort }));
  }
};
for (const e of ['Wasp', 'Phoenix']) { air(e, 0); air(e, 2); }
for (const e of ['Wraith', 'Overlord']) air(e, 0);
air('Wraith', 2);
for (const e of ['Phantom Ray', 'Raiden']) air(e, 0);
fs.writeFileSync(`${DUELS}/tools/queue-anti-air.txt`, queue.join('\n') + '\n');

const HITS_AIR = ['Mustang', 'Marksman', 'Fang', 'Farseer', 'Melting Point', 'Typhoon', 'Wasp', 'Phoenix', 'Phantom Ray', 'Wraith', 'Overlord', 'Raiden', 'Centurion'];
const all = [];
for (const [e, why] of [['Crawler', 'chaff'], ['Sledgehammer', 'medium mechs'], ['Fortress', 'giants'], ['Phoenix', 'air']])
  for (const u of Object.keys(TECHS)) {
    if (u === e || (e === 'Phoenix' && !HITS_AIR.includes(u))) continue;
    all.push(compare('all-techs', `${slug(u)}-vs-${slug(e)}`, u, e, [[], ...TECHS[u].map(t => [t])], `Which of its techs help against ${why}?`));
  }
fs.writeFileSync(`${DUELS}/tools/queue-all-techs.txt`, all.join('\n') + '\n');
console.log(`${queue.length} anti-air files, ${all.length} all-techs files, ${Object.keys(TECHS).length} units`);
