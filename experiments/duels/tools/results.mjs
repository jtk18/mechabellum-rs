// Reads the fights recorded for an experiment file, for queue.mjs and summarize.mjs.
import fs from 'node:fs';
import path from 'node:path';

// A file without what may differ between runs of it: line ends, and which distances it asks for.
const bare = s => s.replace(/\r/g, '').replace(/^\[sweep .*$/m, '');

function parseCsv(text) {
  const rows = [[]];
  for (const [, quoted, plain, end] of text.matchAll(/(?:"((?:[^"]|"")*)"|([^,\r\n]*))(,|\r?\n|$)/g)) {
    rows.at(-1).push(quoted?.replace(/""/g, '"') ?? plain);
    if (end !== ',') rows.push([]);
  }
  const [head, ...lines] = rows.filter(r => r.length > 1);
  return lines.map(l => Object.fromEntries(head.map((h, i) => [h, l[i]])));
}

// Whether all that differs is one unit standing up to 2 squares off its spot, which the game does
// to tight rows. Such a fight says something, but isn't the one asked for.
export function slight(differences) {
  const m = differences.match(/^(?:North|South): (.*) at (\S+),(\S+) landed at (.*) at (\S+),(\S+)$/);
  // Names differ in spacing and case (Fire Badger, Firebadger).
  const name = s => s.toLowerCase().replace(/[^a-z0-9]/g, '');
  return !!m && name(m[1]) === name(m[4]) && Math.hypot(m[2] - m[5], m[3] - m[6]) <= 2;
}

// Every fight of the file as it is now that was set up as asked, or close: `off` marks the close
// ones, which only a sweep has (`grounds techs` allows for them itself).
export function fights(file) {
  const dir = path.join(path.dirname(file), 'results', path.basename(file, '.md'));
  if (!fs.existsSync(dir)) return [];
  const text = bare(fs.readFileSync(file, 'utf8'));
  return fs.readdirSync(dir).sort().flatMap(d => {
    const [csv, asked] = ['results.csv', 'experiment.txt'].map(n => path.join(dir, d, n));
    if (!fs.existsSync(csv) || !fs.existsSync(asked) || bare(fs.readFileSync(asked, 'utf8')) !== text) return [];
    return parseCsv(fs.readFileSync(csv, 'utf8')).map(r => ({ day: d.slice(0, 8), ...r, off: r.set_up_as_asked !== 'true' }));
  }).filter(r => r.winner !== 'unknown' && (!r.off || ('distance_squares' in r && slight(r.differences))));
}

// A file's [try ...] lines: techs as the results name them, and how its numbers of packs go.
export function tries(text) {
  const listed = text.split('half=north')[1].match(/^\[unit=/gm).length;
  return [...text.matchAll(/^\[try (.*)\]/gm)].map(([, t]) => {
    const names = k => (t.match(new RegExp(`(?:^| )${k}="(.*?)"`))?.[1] ?? '').split(',').map(x => x.trim()).filter(Boolean).join(' + ');
    const number = k => Number(t.match(new RegExp(` ${k}=(\\d+)`))?.[1] ?? 0);
    return { techs: names('techs'), enemy: names('enemy'), step: number('step'), most: listed - number('keep') };
  });
}

// What the fights say about one try: the most packs beaten, the fewest not beaten, and whether
// that settles it. With a step, a try that lost its first fight goes down until it wins.
export function verdict(t, rows) {
  const mine = rows.filter(r => r.techs === t.techs && (r.enemy_techs ?? '') === t.enemy);
  const packs = won => mine.filter(r => (r.winner === 'south') === won).map(r => Number(r.packs));
  const beat = Math.max(0, ...packs(true)), lost = Math.min(Infinity, ...packs(false));
  const done = beat === t.most || (lost < Infinity && (!t.step || lost === 1 || beat > 0));
  return { fights: mine, beat, lost, done };
}
