// Puts the results so far into each set's README, between its results markers.
//   node experiments/duels/tools/summarize.mjs [folder...]     (default: the sets gen.mjs writes)
import fs from 'node:fs';
import path from 'node:path';

const folders = process.argv.slice(2);
if (!folders.length) folders.push('medium-killers', 'air', 'missiles');
const [BEGIN, END] = ['<!-- results: summarize.mjs -->', '<!-- end of results -->'];

// Every fight of a file as it is now that was set up as asked.
function fights(file) {
  const dir = path.join(path.dirname(file), 'results', path.basename(file, '.md'));
  if (!fs.existsSync(dir)) return [];
  const text = fs.readFileSync(file, 'utf8');
  return fs.readdirSync(dir).sort().flatMap(d => {
    const [csv, asked] = ['results.csv', 'experiment.txt'].map(n => path.join(dir, d, n));
    if (!fs.existsSync(csv) || !fs.existsSync(asked) || fs.readFileSync(asked, 'utf8').replace(/\r/g, '') !== text.replace(/\r/g, '')) return [];
    const [head, ...lines] = fs.readFileSync(csv, 'utf8').trim().split(/\r?\n/).map(l => l.split(','));
    return lines.map(l => ({ day: d.slice(0, 8), ...Object.fromEntries(head.map((h, i) => [h, l[i]])) }));
  }).filter(r => r.set_up_as_asked === 'true' && r.winner !== 'unknown');
}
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
      const most = count(text, 'north');
      ladders += `### [${text.match(/^# (.*)/)[1]}](${f})\n\n${text.split(/\r?\n/)[2].split(' All level 1')[0]} ${count(text, 'south')} ${a}${count(text, 'south') > 1 ? 's' : ''} in each fight.\n\n`
        + '| Techs | Beat | Not beaten | Reactor HP lost to those |\n|---|---|---|---|\n';
      for (const [, t] of text.matchAll(/^\[try techs="(.*?)"/gm)) {
        const mine = rows.filter(r => r.techs === t.split(', ').filter(Boolean).join(' + '));
        const beat = Math.max(0, ...mine.filter(r => r.winner === 'south').map(r => Number(r.packs)));
        const lost = mine.filter(r => r.winner !== 'south').sort((x, y) => x.packs - y.packs)[0];
        ladders += `| ${t || 'none'} | ${mine.length ? beat || 'none' : 'not fought yet'} | ${lost ? lost.packs + (lost.winner === 'draw' ? ' (draw)' : '') : beat === most ? `- (${most} is the most tried)` : ''} | ${lost?.south_hp_lost ?? ''} |\n`;
      }
      ladders += '\n';
      continue;
    }
    // W: the first unit won, l: the second, =: a draw, several fights as W/l, ?: none valid yet.
    const from = Number(text.match(/ from=([\d.]+)/)[1]);
    const cell = rows.length ? [0, 8, 16].map(d => {
      const w = rows.filter(r => Number(r.distance_squares) === from + d).map(r => ({ south: 'W', north: 'l' })[r.winner] ?? '=');
      return w.length ? [...new Set(w)].length === 1 ? w[0] : w.join('/') : '?';
    }).join(' ') : '';
    duels.push({ a: `${a} (${count(text, 'south')})`, name: a, b, n: count(text, 'north'), cell });
  }
  let md = '';
  if (all.length) {
    const days = all.map(r => r.day.replace(/(\d{4})(\d\d)/, '$1-$2-')).sort();
    md += `${all.length} fight${all.length > 1 ? 's' : ''} set up as asked, game build ${[...new Set(all.map(r => r.game_version))].join(' and ')}, ${days[0]}${days.at(-1) !== days[0] ? ` to ${days.at(-1)}` : ''}.\n\n`;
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
