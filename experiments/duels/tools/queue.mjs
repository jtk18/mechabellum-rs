// Fights a queue of experiment files in the game, unattended (Windows). Run from the repo's root:
//   node experiments/duels/tools/queue.mjs [queue.txt] [--until 2027-01-01T10:00] [--now]
// Each line of the queue is an experiment file: one with [try ...] lines goes to `grounds techs`,
// any other to `grounds sweep`. What's already done is skipped, so a stopped queue can be run again.
//
// Moving the mouse stops the fight at hand; the queue goes on once nobody has touched the
// computer for 10 minutes. It starts the same way, unless --now says not to wait. On battery it waits for the charger. No new file starts within 20
// minutes of --until, and one still going 5 minutes before it is stopped. A file named `stop` in
// the state folder ends the queue after the file at hand. At the end it closes the game.
import fs from 'node:fs';
import path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fights, tries, verdict } from './results.mjs';

const args = process.argv.slice(2);
const untilAt = args.indexOf('--until');
const until = untilAt < 0 ? Infinity : new Date(args.splice(untilAt, 2)[1]).getTime();
if (Number.isNaN(until)) throw new Error('--until takes a date and time, like 2027-01-01T10:00');
const nowAt = args.indexOf('--now');
if (nowAt >= 0) args.splice(nowAt, 1);
const list = args[0] ?? 'experiments/duels/tools/queue.txt';
const GROUNDS = path.resolve('target/release/grounds.exe');
const STATE = 'experiments/duels/results/queue'; // ignored by git, like every results folder
const [DONE, STOP] = [`${STATE}/done.jsonl`, `${STATE}/stop`];
const START_MARGIN = 20 * 60e3, END_MARGIN = 5 * 60e3, LONGEST = 150 * 60e3, IDLE = 600, TRIES = 3;
fs.mkdirSync(STATE, { recursive: true });
if (!fs.existsSync(GROUNDS)) throw new Error(`build ${GROUNDS} first`);

const log = s => {
  const line = `${new Date().toLocaleString('sv')} ${s}`;
  console.log(line);
  fs.appendFileSync(`${STATE}/log.txt`, line + '\n');
};
const sleep = s => new Promise(r => setTimeout(r, s * 1000));
const ps = c => (spawnSync('powershell.exe', ['-NoProfile', '-Command', c], { encoding: 'utf8', windowsHide: true }).stdout ?? '').trim();
const gameUp = () => ps('(Get-Process Mechabellum -ErrorAction SilentlyContinue).Id') !== '';
const onBattery = () => ps('Add-Type -A System.Windows.Forms;[Windows.Forms.SystemInformation]::PowerStatus.PowerLineStatus') === 'Offline';
// Seconds since the last mouse or key input, the queue's own clicks included.
const idle = () => Number(ps(`Add-Type 'using System;using System.Runtime.InteropServices;public class I{public struct L{public uint s;public uint t;}[DllImport("user32.dll")]public static extern bool GetLastInputInfo(ref L l);public static uint S(){L l=new L();l.s=8;GetLastInputInfo(ref l);return ((uint)Environment.TickCount-l.t)/1000;}}';[I]::S()`)) || 0;
const freeGb = () => { const s = fs.statfsSync('.'); return (s.bavail * s.bsize) / 1e9; };

async function closeGame() {
  ps('$g=Get-Process Mechabellum -ErrorAction SilentlyContinue; if($g){[void]$g.CloseMainWindow(); if(-not $g.WaitForExit(30000)){Stop-Process -Id $g.Id -Force -Confirm:$false}}');
  await sleep(5);
  log(gameUp() ? 'GAME STILL OPEN' : 'game closed');
}
async function finish(why) {
  log(why);
  await closeGame();
  log('queue done');
  process.exit();
}
const over = () => Date.now() > until - START_MARGIN || fs.existsSync(STOP);
async function waitFor(what, ready) {
  if (ready()) return;
  log(`waiting: ${what}`);
  while (!ready()) {
    if (over()) await finish('out of time or asked to stop');
    await sleep(30);
  }
  log('going on');
}

// Whether the file's results answer it: each distance fought as asked, or each set of techs
// fought until it lost or beat the most listed.
const complete = file => progress(file).complete;
// For a file of [try ...] lines, `open` is the ones still to answer and how many packs each faces
// next; for a sweep, `missing` is the distances that aren't.
function progress(file) {
  const text = fs.readFileSync(file, 'utf8');
  const rows = fights(file);
  const asked = tries(text);
  if (asked.length) {
    const open = asked.flatMap((t, i) => {
      const { beat, lost, done } = verdict(t, rows);
      if (done) return [];
      const next = beat ? Math.min(t.most, beat + (t.step || Math.max(2, beat >> 1))) : lost < Infinity ? Math.max(1, lost - t.step) : 0;
      return [next ? `${i}:${next}` : String(i)];
    });
    return { complete: !open.length, open };
  }
  const [from, to, step] = ['from', 'to', 'step'].map(k => Number(text.match(new RegExp(` ${k}=([\\d.]+)`))[1]));
  const missing = [];
  for (let d = from; d <= to; d += step) if (!rows.some(r => Number(r.distance_squares) === d)) missing.push(d);
  return { complete: !missing.length, missing };
}

function fight(file) {
  const kind = /^\[try /m.test(fs.readFileSync(file, 'utf8')) ? 'techs' : 'sweep';
  const out = `${STATE}/${path.basename(path.dirname(file))}-${path.basename(file, '.md')}.txt`;
  const fd = fs.openSync(out, 'a');
  const start = fs.fstatSync(fd).size; // earlier tries' output stays
  const { open, missing } = progress(file);
  const args = [kind, file];
  if (open) args.push('--only', open.join(','));
  // Distances fought already aren't fought again: ask only from the first missing to the last.
  if (kind === 'sweep' && missing?.length) {
    const part = `${STATE}/part.md`;
    fs.writeFileSync(part, fs.readFileSync(file, 'utf8').replace(/ from=\S+ to=\S+/, ` from=${missing[0]} to=${missing.at(-1)}`));
    const stamp = new Date().toISOString().replace(/[-:]/g, '').replace('T', '-').slice(0, 15);
    args[1] = part;
    args.push('--out', path.join(path.dirname(file), 'results', path.basename(file, '.md'), `${stamp}-windows`));
  }
  const child = spawn(GROUNDS, args, { stdio: ['ignore', fd, fd], windowsHide: true });
  const timer = setTimeout(() => child.kill(), Math.min(LONGEST, until - END_MARGIN - Date.now()));
  return new Promise(done => child.on('close', () => {
    clearTimeout(timer);
    fs.closeSync(fd);
    done(fs.readFileSync(out).subarray(start).toString());
  }));
}

// Keeps the computer and the screen awake for as long as this runs.
spawn('powershell.exe', ['-NoProfile', '-Command', `Add-Type 'using System.Runtime.InteropServices;public class A{[DllImport("kernel32.dll")]public static extern uint SetThreadExecutionState(uint f);}'; while(Get-Process -Id ${process.pid} -ErrorAction SilentlyContinue){[void][A]::SetThreadExecutionState([uint32]"0x80000003");Start-Sleep 30}`], { stdio: 'ignore', windowsHide: true }).unref();

if (fs.existsSync(STOP)) fs.unlinkSync(STOP);
const files = fs.readFileSync(list, 'utf8').split(/\r?\n/).map(l => l.trim()).filter(l => l && !l.startsWith('#'));
log(`queue: ${files.length} files, ${files.filter(complete).length} already done`);
if (nowAt < 0) await waitFor('10 quiet minutes', () => idle() > IDLE);
for (const [n, file] of files.entries()) {
  for (let t = 1; t <= TRIES && !complete(file); t++) {
    if (over()) await finish('out of time or asked to stop');
    if (freeGb() < 5) await finish('FAILED: less than 5 GB free on the disk');
    await waitFor('the charger', () => !onBattery());
    if (!gameUp()) {
      log('starting the game');
      ps("Start-Process 'steam://rungameid/669330'");
      for (let i = 0; i < 20 && !gameUp(); i++) await sleep(10);
      await sleep(60);
    }
    const t0 = Date.now();
    const out = await fight(file);
    const mins = ((Date.now() - t0) / 60e3).toFixed(1);
    if (complete(file)) {
      log(`done ${n + 1}/${files.length} ${file} (${mins} min)`);
      fs.appendFileSync(DONE, JSON.stringify({ file, at: new Date().toISOString(), mins: Number(mins) }) + '\n');
      break;
    }
    if (/mouse moved/.test(out)) {
      t--;
      await waitFor('the mouse moved; 10 quiet minutes', () => idle() > IDLE);
      continue;
    }
    log(`FAILED ${file} try ${t} (${mins} min): ${out.match(/^Error.*(\n.*){0,4}/m)?.[0].replace(/\s*\n\s*/g, ' ') ?? 'no error; some fights missing or set up wrong'}`);
    // A second failure in a row may be the game's state: start it afresh.
    if (t === 2) await closeGame();
  }
}
await finish('every file is done or was tried');
