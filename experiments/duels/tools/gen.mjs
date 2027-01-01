// Writes experiment files for sets of matchups at equal supply, and a queue of them for queue.mjs.
//   node experiments/duels/tools/gen.mjs            the sets below, and experiments/duels/tools/queue.txt
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';

const DUELS = 'experiments/duels';

// Price (list_price) and footprint, width by depth (footprint), as in game_data.rs.
export const UNITS = {
  Marksman: [100, 2, 2], Arclight: [100, 2, 2], Vortex: [100, 2, 2], 'Void Eye': [100, 4, 2],
  Hound: [100, 4, 2], Fang: [100, 5, 2], Crawler: [100, 5, 2],
  Rhino: [200, 3, 3], Sabertooth: [200, 3, 3], Tarantula: [200, 3, 3], Hacker: [200, 3, 3],
  Sledgehammer: [200, 5, 2], 'Fire Badger': [200, 5, 2], 'Steel Ball': [200, 5, 2],
  Stormcaller: [200, 5, 2], Mustang: [200, 5, 2],
  Wasp: [200, 5, 2], Phoenix: [200, 4, 2], 'Phantom Ray': [200, 5, 2],
  Wraith: [300, 3, 3], Scorpion: [300, 3, 3], Farseer: [300, 3, 3], Typhoon: [300, 4, 2], Centurion: [300, 3, 3],
  Fortress: [400, 4, 4], Vulcan: [400, 4, 4], 'Melting Point': [400, 4, 4], Raiden: [400, 4, 4],
  Overlord: [500, 5, 5],
};
export const slug = s => s.toLowerCase().replace(/[^a-z0-9]+/g, '-');

const MOST_SUPPLY = 1200;
// How many of each to field: equal supply if it fits under MOST_SUPPLY, else the closest.
export function counts(a, b) {
  const [p, q] = [UNITS[a][0], UNITS[b][0]];
  let best;
  for (let i = 1; i * p <= MOST_SUPPLY; i++)
    for (let j = 1; j * q <= MOST_SUPPLY; j++) {
      const off = Math.abs(i * p - j * q) / Math.max(i * p, j * q);
      if (!best || off < best.off - 1e-9) best = { off, i, j };
    }
  return [best.i, best.j];
}

// Centers for n of a unit: rows across the left of the board, clear of the side edge (29) and of
// the spawn pads at 0,16 and 0,-16. `apart` leaves a square between 5-wide units too. `front` is the first row's distance from the middle.
export function place(unit, n, front, apart = false) {
  const [, w, d] = UNITS[unit];
  // A long row at the front has room to the right too, and needs a square between units: placed
  // side by side, a slip of a square makes the game refuse the next one.
  const [left, right] = [-29, front < 6 && n > 3 ? 9 : -3];
  const perRow = Math.floor((right - left) / w);
  const out = [];
  for (let row = 0; out.length < n; row++) {
    const k = Math.min(perRow, n - out.length);
    const step = k > 1 ? Math.min(w < 5 || right > 0 || apart ? w + 1 : w, Math.floor((right - left - w) / (k - 1))) : 0;
    // The middle of the row near x=-8 if it fits there, else as far right as it does.
    const half = (step * (k - 1)) / 2;
    const middle = Math.max(left + half + w / 2, Math.min(-8, right - half - w / 2));
    const first = Math.floor(middle - half) + (w % 2 ? 0.5 : 0);
    const x0 = first + step * (k - 1) + w / 2 > right ? first - 1 : first;
    // At the front of a zone the camera sees no further left than about x=-18.5, and the spawn pad is
    // well behind, so a long row slides right.
    const slide = front < 6 ? Math.max(0, Math.ceil(-18.5 - x0)) : 0;
    for (let i = 0; i < k; i++) out.push([x0 + slide + step * i, front + row * d]);
  }
  return out;
}

const some = (n, unit) => (n === 1 ? `one ${unit}` : `${n} ${unit}s`);
const unitLines = (unit, at, sign) =>
  at.map(([x, y]) => `[unit="${unit}" at=${x},${sign * y} level=1]`).join('\n');

// One unit against another at about 8, 16 and 24 squares.
export function duel(dir, a, b, about) {
  const [i, j] = counts(a, b);
  const [sa, sb] = [i * UNITS[a][0], j * UNITS[b][0]];
  const front = 1 + UNITS[a][2] / 2;
  const from = 8 + ((front + UNITS[b][2] / 2) % 1); // whole squares apart from the grid's
  const file = `${DUELS}/${dir}/${slug(a)}-vs-${slug(b)}.md`;
  fs.mkdirSync(`${DUELS}/${dir}`, { recursive: true });
  fs.writeFileSync(file, `# ${a} against ${b}, ${sa === sb ? 'equal supply' : 'closest supply'}

${some(i, a)} (${sa} supply) against ${some(j, b)} (${sb} supply), all level 1, with no techs, items,
research or specialists. The ${a} side stands at the front of its zone; the ${b} side starts
further back each fight. ${about} See [README.md](README.md).

\`\`\`text
[sweep move=north from=${from} to=${from + 16} step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="${a}" half=south]
${unitLines(a, place(a, i, front), -1)}
[/side]
[side name="${b}" half=north]
${unitLines(b, place(b, j, from - front, j > 2), 1)}
[/side]
[/board]
\`\`\`
`);
  return file;
}

// Sets of techs on `n` of the south's unit against one, two, ... of the north's.
export function ladder(dir, name, unit, n, enemy, most, tries, about, devices = '') {
  const file = `${DUELS}/${dir}/${name}.md`;
  const front = 1 + UNITS[unit][2] / 2;
  // About 16 squares apart; the 5-deep Overlords stand behind the Research Center.
  const back = (UNITS[enemy][2] > 4 ? 22 : 14) + (UNITS[enemy][2] % 2 ? 0.5 : 0);
  // Nearest across first, so the first few sent stand opposite.
  const spots = place(enemy, most, back).sort((a, b) => Math.abs(a[0] + 8) - Math.abs(b[0] + 8));
  fs.mkdirSync(`${DUELS}/${dir}`, { recursive: true });
  fs.writeFileSync(file, `# ${unit} against ${enemy}s

${about} All level 1. Each [try] line turns its techs on and
faces one more ${enemy} after each win, up to ${most}. See [README.md](README.md).

\`\`\`text
${tries.map(t => `[try techs="${t.join(', ')}" packs=1 step=1]`).join('\n')}
[board map="Railway Town" round=2]
[side name="${unit}" half=south]
${unitLines(unit, place(unit, n, front), -1)}
${devices}[/side]
[side name="${enemy}" half=north]
${unitLines(enemy, spots, 1)}
[/side]
[/board]
\`\`\`
`);
  return file;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const medium = ['Sabertooth', 'Rhino', 'Tarantula', 'Sledgehammer', 'Fire Badger'];
  const killers = ['Marksman', 'Void Eye', 'Steel Ball', 'Melting Point', 'Phantom Ray', 'Phoenix', 'Scorpion', 'Vortex', 'Hacker', 'Fortress'];
  const air = ['Wasp', 'Phoenix', 'Phantom Ray', 'Wraith', 'Overlord', 'Raiden'];
  const antiAir = ['Mustang', 'Marksman', 'Fang', 'Farseer', 'Melting Point', 'Void Eye', 'Typhoon'];
  // Fought in the first set of matchups (experiments/duels/units).
  const fought = new Set(['Mustang/Phoenix', 'Mustang/Wasp', 'Marksman/Phoenix', 'Marksman/Wasp']);

  const kills = killers.flatMap(k => medium.map(m => duel('medium-killers', k, m, 'Does it kill medium mechs?')));
  const skies = antiAir.flatMap(g => air.filter(a => !fought.has(`${g}/${a}`))
    .map(a => duel('air', g, a, 'Does it shoot down air?')));

  const I = 'Missile Interceptor', R = 'Range Enhancement';
  const missiles = ['Stormcaller', 'Farseer', 'Overlord', 'Scorpion'].map(e =>
    ladder('missiles', `mustang-vs-${slug(e)}`, 'Mustang', e === 'Overlord' ? 3 : 2, e, 5,
      [[], [I], [R], [I, R]], `Does ${I} pay against ${e}s?`));
  missiles.push(ladder('missiles', 'sledgehammer-vs-stormcaller', 'Sledgehammer', 1, 'Stormcaller', 5, [[]],
    'The control for the interceptor device: none here.'));
  missiles.push(ladder('missiles', 'sledgehammer-device-vs-stormcaller', 'Sledgehammer', 1, 'Stormcaller', 5, [[]],
    'With a Missile Interceptor device beside it.', '[device="Missile Interceptor" at=-14,-4]\n'));

  // Take from each set in turn, so every question has answers early on.
  const queue = [];
  for (let i = 0; i < Math.max(kills.length, skies.length); i++) {
    if (kills[i]) queue.push(kills[i]);
    if (skies[i]) queue.push(skies[i]);
    if (i % 2 === 0 && missiles[i / 2]) queue.push(missiles[i / 2]);
  }
  fs.writeFileSync(`${DUELS}/tools/queue.txt`, queue.join('\n') + '\n');
  console.log(`${kills.length} medium-killer, ${skies.length} air, ${missiles.length} missile files; ${queue.length} queued`);
}
