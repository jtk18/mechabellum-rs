// Puts the results so far into each set's README, between its results markers.
//   node experiments/duels/tools/summarize.mjs [folder...]     (default: the sets gen.mjs writes)
import fs from 'node:fs';
import { fights, tries, verdict } from './results.mjs';

const folders = process.argv.slice(2);
if (!folders.length) folders.push('medium-killers', 'air', 'missiles');
const [BEGIN, END] = ['<!-- results: summarize.mjs -->', '<!-- end of results -->'];

const count = (text, half) => text.split(`half=${half}`)[1].split('[/side]')[0].match(/^\[unit=/gm).length;

for (const folder of folders) {
  const dir = `experiments/duels/${folder}`;
  const files = fs.readdirSync(dir).filter(f => f.endsWith('.md') && f !== 'README.md');
  const all = [], duels = [];
  let ladders = '';
  for (const f of files) {
    const text = fs.readFileSync(`${dir}/${f}`, 'utf8');
    const rows = fights(`${dir}/${f}`);
    all.push(...rows);
    const [, a, b] = text.match(/^# (.*?) against (.*?)(?:,|s\r?\n)/);
    if (/^\[try /m.test(text)) {
      const asked = tries(text);
      const enemies = asked.some(t => t.enemy);
      ladders += `### [${text.match(/^# (.*)/)[1]}](${f})\n\n${text.split(/\r?\n/)[2].split(' All level 1')[0]} ${count(text, 'south')} ${a}${count(text, 'south') > 1 ? 's' : ''} in each fight.\n\n`
        + `| Techs |${enemies ? ' Enemy techs |' : ''} Beat | Not beaten | Reactor HP lost to those |\n|---|${enemies ? '---|' : ''}---|---|---|\n`;
      for (const t of asked) {
        const { fights: mine, beat, lost } = verdict(t, rows);
        const row = mine.find(r => r.winner !== 'south' && Number(r.packs) === lost);
        ladders += `| ${t.techs.replaceAll(' + ', ', ') || 'none'} |${enemies ? ` ${t.enemy.replaceAll(' + ', ', ') || 'none'} |` : ''} ${mine.length ? beat || 'none' : 'not fought yet'} | ${row ? lost + (row.winner === 'draw' ? ' (draw)' : '') : beat === t.most ? `- (${beat} is the most tried)` : ''} | ${row?.south_hp_lost ?? ''} |\n`;
      }
      ladders += '\n';
      continue;
    }
    // Fights with a unit off its spot, in brackets, count only where there's no clean one.
    // W: the first unit won, l: the second, =: a draw, several fights as W/l, ?: none valid yet.
    const from = Number(text.match(/ from=([\d.]+)/)[1]);
    const cell = rows.length ? [0, 8, 16].map(d => {
      const w = rows.filter(r => Number(r.distance_squares) === from + d).map(r => [({ south: 'W', north: 'l' })[r.winner] ?? '=', r.off])
        .filter(([, off], _, all) => !off || all.every(([, o]) => o)).map(([v, off]) => (off ? `(${v})` : v));
      return w.length ? [...new Set(w)].length === 1 ? w[0] : w.join('/') : '?';
    }).join(' ') : '';
    duels.push({ a: `${a} (${count(text, 'south')})`, name: a, b, n: count(text, 'north'), cell });
  }
  let md = '';
  if (all.length) {
    const days = all.map(r => r.day.replace(/(\d{4})(\d\d)/, '$1-$2-')).sort();
    const clean = all.filter(r => !r.off).length;
    md += `${clean} fight${clean > 1 ? 's' : ''} set up as asked${all.length > clean ? ` and ${all.length - clean} with one unit off` : ''}, game build ${[...new Set(all.map(r => r.game_version))].join(' and ')}, ${days[0]}${days.at(-1) !== days[0] ? ` to ${days.at(-1)}` : ''}.\n\n`;
  }
  if (duels.length) {
    const columns = [...new Set(duels.map(d => d.b))];
    const of = [...new Set(duels.map(d => d.name))];
    md += `| | ${columns.join(' | ')} |\n|---|${columns.map(() => '---|').join('')}\n`;
    for (const a of of) md += `| **${a}** | ${columns.map(b => {
      const d = duels.find(x => x.name === a && x.b === b);
      return d ? `${d.cell} (${d.a.match(/\((\d+)\)/)[1]} v ${d.n})`.trim() : '';
    }).join(' | ')} |\n`;
    md += '\n';
  }
  md += ladders;
  const readme = `${dir}/README.md`;
  const text = fs.readFileSync(readme, 'utf8').replace(/\r\n/g, '\n');
  const [before, rest] = text.split(BEGIN);
  fs.writeFileSync(readme, `${before}${BEGIN}\n${md.trimEnd()}\n${END}${rest.split(END)[1]}`);
  console.log(`${readme}: ${all.length} fights`);
}
