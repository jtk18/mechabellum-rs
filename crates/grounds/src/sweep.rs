//! Distance sweeps: one board fought again and again in Testing Grounds, with one side moved
//! further back each time, to find how far apart two armies must start for the result to change.
//! An experiment file holds the board code and a `[sweep]` line; docs/duels.md is the guide.
//!
//! The distance is measured along the board, center to center, between each side's unit nearest
//! the middle. Every unit of the moving side moves by the same amount, so a formation keeps its
//! shape. A sweep `way=across` moves the side sideways instead, away from a unit standing beside
//! it in a flank column, and measures across the board.

use mechabellum::board::{Board, BoardUnit, Half, Side};
use mechabellum::BattleRecord;

use std::fmt::Write as _;

/// Testing Grounds' deployment zone, in replay units (10 per square) from the middle: its front
/// edge from round 2 on, and its back edge, which is the ranked zone's.
const ZONE_FRONT: i32 = (crate::FRONT_EDGE * 10.0) as i32;
const ZONE_BACK: i32 = 310;
/// How far from the board's center line a unit may reach across, in replay units.
const ZONE_SIDE: i32 = (crate::SIDE_EDGE * 10.0) as i32;
/// Units centered further out than this stand in a flank column (`mechabellum::board`).
const FLANK_FROM: i32 = 300;
/// The first round flank columns are open.
const FLANK_OPENS_ROUND: u32 = 3;
/// Most distances one sweep may hold, and most fights per distance.
const MAX_DISTANCES: usize = 200;
const MAX_REPEATS: u32 = 50;

/// Which way a sweep moves its side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// Straight back from the middle; distances are along the board.
    Back,
    /// Sideways, away from the other side's unit in a flank column; distances are across.
    Across,
    /// Not at all: each fight has another number of the side's units, the first so many the board
    /// lists. `from` and `to` are numbers of units, and only the fights needed to find the most
    /// the other side beats are fought.
    Packs,
}

/// What a `[sweep]` line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sweep {
    /// The half whose units move.
    pub moving: Half,
    pub way: Way,
    /// Distances in replay units (10 per square), center to center along the board (across it
    /// for `Way::Across`).
    pub from: i32,
    pub to: i32,
    pub step: i32,
    /// Fights at each distance.
    pub repeats: u32,
}

impl Sweep {
    /// Read the first `[sweep ...]` line in an experiment file, e.g.
    /// `[sweep move=north from=7 to=33 step=2 repeats=1]`. Distances are in squares.
    pub fn parse(text: &str) -> Result<Sweep, String> {
        let lower = text.to_ascii_lowercase();
        let start = lower.find("[sweep").ok_or("no [sweep ...] line found")?;
        let end = start
            + text[start..]
                .find(']')
                .ok_or("the [sweep ...] line has no closing ]")?;
        let mut sweep = Sweep {
            moving: Half::North,
            way: Way::Back,
            from: 0,
            to: 0,
            step: 10,
            repeats: 1,
        };
        let (mut from, mut to) = (None, None);
        for attr in text[start + "[sweep".len()..end].split_whitespace() {
            let (key, value) = attr
                .split_once('=')
                .ok_or_else(|| format!("{attr:?} needs a value"))?;
            let squares = |v: &str| -> Result<i32, String> {
                let n: f64 = v
                    .parse()
                    .map_err(|_| format!("{key}={v}: not a number of squares"))?;
                if !(0.0..=80.0).contains(&n) || (n * 2.0).fract() != 0.0 {
                    return Err(format!("{key}={v}: whole or half squares from 0 to 80"));
                }
                Ok((n * 10.0).round() as i32)
            };
            match key.to_ascii_lowercase().as_str() {
                "move" => {
                    sweep.moving = match value.to_ascii_lowercase().as_str() {
                        "north" => Half::North,
                        "south" => Half::South,
                        _ => return Err(format!("move={value}: north or south")),
                    }
                }
                "way" => {
                    sweep.way = match value.to_ascii_lowercase().as_str() {
                        "back" => Way::Back,
                        "across" => Way::Across,
                        "packs" => Way::Packs,
                        _ => return Err(format!("way={value}: back, across or packs")),
                    }
                }
                "from" => from = Some(squares(value)?),
                "to" => to = Some(squares(value)?),
                "step" => sweep.step = squares(value)?,
                "repeats" => {
                    sweep.repeats = value
                        .parse()
                        .ok()
                        .filter(|n| (1..=MAX_REPEATS).contains(n))
                        .ok_or_else(|| format!("repeats={value}: 1 to {MAX_REPEATS}"))?
                }
                _ => return Err(format!("[sweep] has no {key} attribute")),
            }
        }
        sweep.from = from.ok_or("[sweep] needs from=")?;
        sweep.to = to.ok_or("[sweep] needs to=")?;
        if sweep.step == 0 || sweep.step % 10 != 0 {
            return Err(
                "step is a whole number of squares, at least 1: moving a unit by part \
                        of a square takes it off the grid"
                    .into(),
            );
        }
        if sweep.way == Way::Packs
            && (sweep.from < 10 || sweep.step != 10 || sweep.from % 10 != 0 || sweep.to % 10 != 0)
        {
            return Err("a sweep way=packs counts units: whole numbers from 1, step 1".into());
        }
        if sweep.to < sweep.from {
            return Err("to is less than from".into());
        }
        if sweep.distances().len() > MAX_DISTANCES {
            return Err(format!("more than {MAX_DISTANCES} distances"));
        }
        Ok(sweep)
    }

    /// The same sweep with `repeats` fights at each distance.
    pub fn with_repeats(mut self, repeats: u32) -> Result<Sweep, String> {
        if !(1..=MAX_REPEATS).contains(&repeats) {
            return Err(format!("repeats={repeats}: 1 to {MAX_REPEATS}"));
        }
        self.repeats = repeats;
        Ok(self)
    }

    /// Every distance, nearest first, in replay units.
    pub fn distances(&self) -> Vec<i32> {
        (0..)
            .map(|k| self.from + k * self.step)
            .take_while(|d| *d <= self.to)
            .take(MAX_DISTANCES + 1)
            .collect()
    }
}

/// Why the board can't be fought yet, if it can't. Setting research levels and specialists in
/// Testing Grounds isn't done yet, so a board with any waits for it.
pub fn not_ready(board: &Board) -> Option<String> {
    let sides: Vec<String> = board
        .sides
        .iter()
        .filter(|s| s.attack > 0 || s.defense > 0 || !s.specialists.is_empty())
        .map(|s| s.name.clone().unwrap_or_else(|| "a side".into()))
        .collect();
    (!sides.is_empty()).then(|| {
        format!(
            "{} has research levels or specialists, and setting those in Testing Grounds \
             isn't done yet; --plan still lists the distances",
            sides.join(" and ")
        )
    })
}

/// One distance's board.
#[derive(Debug, Clone)]
pub struct Trial {
    /// Center to center, in replay units.
    pub distance: i32,
    /// Edge to edge between the two nearest units, in replay units.
    pub gap: i32,
    pub board: Board,
}

fn in_flank(u: &BoardUnit) -> bool {
    u.x.abs() > FLANK_FROM
}

/// A unit's width across the board and depth along it, in replay units. Units in a flank
/// column stand on end, so there `rotated` reads the other way, as in board code.
fn extent(u: &BoardUnit) -> (i32, i32) {
    let (w, d) = mechabellum::footprint(u.unit_id).unwrap_or((2, 2));
    let (w, d) = if u.rotated != in_flank(u) {
        (d, w)
    } else {
        (w, d)
    };
    (i32::from(w) * 10, i32::from(d) * 10)
}

fn depth(u: &BoardUnit) -> i32 {
    extent(u).1
}

/// How far a side's units stand from the middle: (nearest center, its unit's depth).
fn front(side: &Side) -> Option<(i32, i32)> {
    side.units
        .iter()
        .map(|u| (u.y.abs(), depth(u)))
        .min_by_key(|(y, _)| *y)
}

/// The board at each of the sweep's distances, and a line for each distance it can't hold
/// (a unit would leave the zone or overlap a tower).
pub fn trials(board: &Board, sweep: &Sweep) -> Result<(Vec<Trial>, Vec<String>), String> {
    let moving = board
        .sides
        .iter()
        .position(|s| s.half == Some(sweep.moving))
        .ok_or("no side has the half the sweep moves (give each side half=south or north)")?;
    let other_half = match sweep.moving {
        Half::South => Half::North,
        Half::North => Half::South,
    };
    let other = board
        .sides
        .iter()
        .position(|s| s.half == Some(other_half))
        .ok_or("a sweep needs one side on each half")?;
    if sweep.way == Way::Across {
        return trials_across(board, sweep, moving, other);
    }
    if sweep.way == Way::Packs {
        return trials_packs(board, sweep, moving, other);
    }
    if let Some(u) = board
        .sides
        .iter()
        .flat_map(|s| &s.units)
        .find(|u| in_flank(u))
    {
        return Err(format!(
            "the {} stands in a flank column, beside the other side rather than across the \
             middle from it, so the distance along the board isn't how far apart they are; \
             use way=across",
            u.name
        ));
    }
    let (Some((near, near_depth)), Some((other_near, other_depth))) =
        (front(&board.sides[moving]), front(&board.sides[other]))
    else {
        return Err("both sides need units".into());
    };
    let own = near + other_near;
    let mut out = Vec::new();
    let mut skipped = Vec::new();
    for distance in sweep.distances() {
        let squares = f64::from(distance) / 10.0;
        if (distance - own) % 10 != 0 {
            return Err(format!(
                "the board's units stand {:.1} squares apart; a sweep moves them by whole \
                 squares, so its distances must be whole squares from that",
                f64::from(own) / 10.0
            ));
        }
        let shift = distance - own;
        let mut b = board.clone();
        let sign = if sweep.moving == Half::South { -1 } else { 1 };
        let mut outside = None;
        for u in &mut b.sides[moving].units {
            u.y += sign * shift;
            let (t, d) = (u.y.abs(), depth(u));
            if t - d / 2 < ZONE_FRONT || t + d / 2 > ZONE_BACK || u.y.signum() != sign {
                outside = Some(u.name.clone());
            }
        }
        if let Some(name) = outside {
            skipped.push(format!(
                "{squares:.1} squares: the {name} would stand outside Testing Grounds' zone \
                 (from {} to {} squares from the middle)",
                ZONE_FRONT / 10,
                ZONE_BACK / 10
            ));
            continue;
        }
        let problems: Vec<String> = b
            .problems()
            .into_iter()
            .filter(|p| p.contains("overlaps"))
            .collect();
        if !problems.is_empty() {
            skipped.push(format!("{squares:.1} squares: {}", problems.join("; ")));
            continue;
        }
        out.push(Trial {
            distance,
            gap: distance - near_depth / 2 - other_depth / 2,
            board: b,
        });
    }
    Ok((out, skipped))
}

/// `trials` for a sweep `way=packs`: the board with the first so many of the moving side's units.
fn trials_packs(
    board: &Board,
    sweep: &Sweep,
    moving: usize,
    other: usize,
) -> Result<(Vec<Trial>, Vec<String>), String> {
    let listed = board.sides[moving].units.len();
    if sweep.to / 10 > listed as i32 {
        return Err(format!(
            "to={} but the moving side lists {listed} units",
            sweep.to / 10
        ));
    }
    let overlaps: Vec<String> = board
        .problems()
        .into_iter()
        .filter(|p| p.contains("overlaps"))
        .collect();
    if !overlaps.is_empty() {
        return Err(overlaps.join("; "));
    }
    let (other_near, other_depth) = front(&board.sides[other]).ok_or("both sides need units")?;
    let mut out = Vec::new();
    for count in sweep.distances() {
        let mut b = board.clone();
        b.sides[moving].units.truncate((count / 10) as usize);
        let (near, near_depth) = front(&b.sides[moving]).ok_or("both sides need units")?;
        out.push(Trial {
            distance: count,
            gap: near + other_near - near_depth / 2 - other_depth / 2,
            board: b,
        });
    }
    Ok((out, Vec::new()))
}

/// Which number of units to fight next to find the most a side beats, given the most it has
/// beaten and the fewest it hasn't. `None` once they are next to each other.
pub fn next_count(beaten: i32, not_beaten: i32) -> Option<i32> {
    (not_beaten - beaten > 1).then(|| (beaten + not_beaten) / 2)
}

/// `trials` for a sweep `way=across`: the moving side starts beside the other side's unit in a
/// flank column, level with it, and moves across the board away from it.
fn trials_across(
    board: &Board,
    sweep: &Sweep,
    moving: usize,
    other: usize,
) -> Result<(Vec<Trial>, Vec<String>), String> {
    if board.round.is_some_and(|r| r < FLANK_OPENS_ROUND) {
        return Err(format!(
            "flank columns open in round {FLANK_OPENS_ROUND}; give the board round=3 or later"
        ));
    }
    if let Some(u) = board.sides[moving].units.iter().find(|u| in_flank(u)) {
        return Err(format!(
            "the {} stands in a flank column, which is 6 squares wide; in a sweep way=across \
             the moving side stands in its zone and the other side's unit in the flank",
            u.name
        ));
    }
    let (m, o) = board.sides[moving]
        .units
        .iter()
        .flat_map(|m| board.sides[other].units.iter().map(move |o| (m, o)))
        .min_by_key(|(m, o)| (m.x - o.x).abs())
        .ok_or("both sides need units")?;
    if !in_flank(o) {
        return Err(format!(
            "the {} isn't in a flank column; a sweep way=across moves a side away from a unit \
             standing beside it in one (centered more than {} squares from the middle line \
             down the board)",
            o.name,
            FLANK_FROM / 10
        ));
    }
    if m.y != o.y {
        return Err(format!(
            "a sweep way=across measures across the board, so the {} and the {} must stand \
             level (they are at {:.1} and {:.1})",
            m.name,
            o.name,
            f64::from(m.y) / 10.0,
            f64::from(o.y) / 10.0
        ));
    }
    let own = (m.x - o.x).abs();
    let away = (m.x - o.x).signum();
    let reach = extent(m).0 / 2 + extent(o).0 / 2;
    let mut out = Vec::new();
    let mut skipped = Vec::new();
    for distance in sweep.distances() {
        let squares = f64::from(distance) / 10.0;
        if (distance - own) % 10 != 0 {
            return Err(format!(
                "the board's units stand {:.1} squares apart across; a sweep moves them by \
                 whole squares, so its distances must be whole squares from that",
                f64::from(own) / 10.0
            ));
        }
        let mut b = board.clone();
        let mut outside = None;
        for u in &mut b.sides[moving].units {
            u.x += away * (distance - own);
            if u.x.abs() + extent(u).0 / 2 > ZONE_SIDE {
                outside = Some(u.name.clone());
            }
        }
        if let Some(name) = outside {
            skipped.push(format!(
                "{squares:.1} squares: the {name} would stand outside Testing Grounds' zone \
                 (up to {} squares across from the middle line down the board)",
                ZONE_SIDE / 10
            ));
            continue;
        }
        let problems: Vec<String> = b
            .problems()
            .into_iter()
            .filter(|p| p.contains("overlaps"))
            .collect();
        if !problems.is_empty() {
            skipped.push(format!("{squares:.1} squares: {}", problems.join("; ")));
            continue;
        }
        out.push(Trial {
            distance,
            gap: distance - reach,
            board: b,
        });
    }
    Ok((out, skipped))
}

/// One side's part in the replay's last listed fight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub half: Option<Half>,
    /// The name the replay gives the player (Testing Grounds: you and "Bot").
    pub player: String,
    /// "Win", "Lose" or "Deuce", as the replay lists it.
    pub result: String,
    /// Reactor HP the fight cost the side, when the replay records the round after it.
    pub hp_lost: Option<i64>,
}

/// Each side's result in the last fight the replay lists, and the reactor HP it cost them. A
/// Testing Grounds replay saved after a fight lists that fight last, and its last round record
/// is the deployment after it.
pub fn last_fight(record: &BattleRecord) -> Vec<Outcome> {
    let detail = record.match_detail();
    let last_board = detail
        .rounds
        .len()
        .checked_sub(1)
        .and_then(|i| Board::from_round(&detail, i));
    record
        .player_records
        .player_record
        .iter()
        .map(|p| {
            let results = p.fight_results().unwrap_or_default();
            let fights = results.len() as u32;
            let hp = |round: u32| -> Option<i64> {
                p.player_round_records
                    .player_round_record
                    .iter()
                    .find(|r| r.round.trim().parse::<u32>().ok() == Some(round))
                    .and_then(|r| r.player_data.reactor_core.trim().parse().ok())
            };
            // Fight N is fought in round N; the record for round N+1 has the HP after it.
            let hp_lost = match (hp(fights), hp(fights + 1)) {
                (Some(before), Some(after)) if fights > 0 => Some(before - after),
                _ => None,
            };
            let half = last_board.as_ref().and_then(|b| {
                b.sides
                    .iter()
                    .find(|s| s.name.as_deref() == Some(p.name.as_str()))
                    .and_then(|s| s.half)
            });
            Outcome {
                half,
                player: p.name.clone(),
                result: results
                    .last()
                    .map(|r| r.trim().to_owned())
                    .unwrap_or_default(),
                hp_lost,
            }
        })
        .collect()
}

/// The round the replay's last listed fight was fought in: fight N is fought in round N.
pub fn last_fight_round(record: &BattleRecord) -> u32 {
    record
        .player_records
        .player_record
        .iter()
        .filter_map(|p| p.fight_results().map(|r| r.len() as u32))
        .max()
        .unwrap_or(0)
}

/// Which half won a fight: "south", "north", "draw" (both listed alike), or "unknown".
pub fn winner(outcomes: &[Outcome]) -> &'static str {
    let of = |half: Half| outcomes.iter().find(|o| o.half == Some(half));
    match (of(Half::South), of(Half::North)) {
        (Some(s), Some(n)) => match (s.result.as_str(), n.result.as_str()) {
            ("Win", "Lose") => "south",
            ("Lose", "Win") => "north",
            (a, b) if a == b && !a.is_empty() => "draw",
            _ => "unknown",
        },
        _ => "unknown",
    }
}

/// One fight of a sweep, as the results file records it.
#[derive(Debug, Clone)]
pub struct Row {
    pub distance: i32,
    pub gap: i32,
    pub repeat: u32,
    /// The round it was fought in. Units' attack timing varies by round, so the same board
    /// fought in the same round should come out the same.
    pub round: u32,
    pub version: u32,
    pub winner: &'static str,
    /// The board code's names for the winning side, or the half when it has none.
    pub winner_name: String,
    pub south_hp_lost: Option<i64>,
    pub north_hp_lost: Option<i64>,
    /// Where the replay's board differs from the trial's (empty: set up as asked).
    pub differences: Vec<String>,
    pub replay: String,
}

/// The results file's first line.
pub const CSV_HEADER: &str = "distance_squares,gap_squares,repeat,round,game_version,winner,\
                              winner_side,south_hp_lost,north_hp_lost,set_up_as_asked,differences,\
                              replay";

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_owned()
    }
}

impl Row {
    /// One line of the results file.
    pub fn csv(&self) -> String {
        let opt = |v: Option<i64>| v.map(|v| v.to_string()).unwrap_or_default();
        let mut line = String::new();
        let _ = write!(
            line,
            "{:.1},{:.1},{},{},{},{},{},{},{},{},{},{}",
            f64::from(self.distance) / 10.0,
            f64::from(self.gap) / 10.0,
            self.repeat,
            self.round,
            self.version,
            self.winner,
            csv_field(&self.winner_name),
            opt(self.south_hp_lost),
            opt(self.north_hp_lost),
            self.differences.is_empty(),
            csv_field(&self.differences.join("; ")),
            csv_field(&self.replay),
        );
        line
    }
}

/// The side names a board code gives each half, for reading results.
pub fn side_name(board: &Board, half: Half) -> String {
    board
        .sides
        .iter()
        .find(|s| s.half == Some(half))
        .and_then(|s| s.name.clone())
        .unwrap_or_else(|| format!("{half:?}").to_lowercase())
}

/// A summary of a sweep's rows: at each distance, how many fights each side won, and where the
/// winner changes. Rows set up other than asked are counted apart.
pub fn summary(board: &Board, rows: &[Row]) -> String {
    let mut out = String::new();
    let (south, north) = (side_name(board, Half::South), side_name(board, Half::North));
    let mut distances: Vec<i32> = rows.iter().map(|r| r.distance).collect();
    distances.sort_unstable();
    distances.dedup();
    let at_distances = distances.len();
    let _ = writeln!(
        out,
        "{:>9} {:>6}  {:>12} {:>12} {:>6} {:>8}",
        "distance", "gap", south, north, "draw", "set up off"
    );
    let mut verdicts = Vec::new();
    for d in distances {
        let at: Vec<&Row> = rows.iter().filter(|r| r.distance == d).collect();
        let good = || at.iter().filter(|r| r.differences.is_empty());
        let count = |w: &str| good().filter(|r| r.winner == w).count();
        let off = at.iter().filter(|r| !r.differences.is_empty()).count();
        let (s, n, draw) = (count("south"), count("north"), count("draw"));
        let _ = writeln!(
            out,
            "{:>9.1} {:>6.1}  {:>12} {:>12} {:>6} {:>8}",
            f64::from(d) / 10.0,
            f64::from(at[0].gap) / 10.0,
            s,
            n,
            draw,
            off
        );
        let verdict = match (s, n, draw) {
            (s, 0, 0) if s > 0 => Some(south.as_str()),
            (0, n, 0) if n > 0 => Some(north.as_str()),
            (0, 0, d) if d > 0 => Some("draw"),
            (0, 0, 0) => None,
            _ => Some("split"),
        };
        if let Some(v) = verdict {
            verdicts.push((d, v));
        }
    }
    let changes: Vec<String> = verdicts
        .windows(2)
        .filter(|w| w[0].1 != w[1].1)
        .map(|w| {
            format!(
                "between {:.1} and {:.1} squares: {} to {}",
                f64::from(w[0].0) / 10.0,
                f64::from(w[1].0) / 10.0,
                w[0].1,
                w[1].1
            )
        })
        .collect();
    if changes.is_empty() {
        if let Some((_, v)) = verdicts.first() {
            let _ = writeln!(
                out,
                "\nThe winner never changes: {v} at every distance with a fight set up as asked \
                 ({} of {}).",
                verdicts.len(),
                at_distances
            );
        }
    } else {
        let _ = writeln!(out, "\nThe winner changes {}", changes.join("; "));
    }
    out
}

/// One set of techs to try on the south's unit, against how many of the north's units first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Try {
    /// For every south unit of the same type as the first one listed.
    pub techs: Vec<String>,
    pub packs: usize,
    /// How many more to send after a win; half as many again, at least 2, when not given. When
    /// given, a try that loses its first fight is sent that many fewer until it wins.
    pub step: Option<usize>,
    /// Techs for the north's packs: every north unit of the same type as the first pack.
    pub enemy: Vec<String>,
    /// How many of the north's first units stand in every fight and aren't counted as packs.
    pub keep: usize,
}

impl Try {
    /// How many units to send after beating `packs`, of the `most` the board lists.
    pub fn next(&self, packs: usize, most: usize) -> usize {
        (packs + self.step.unwrap_or((packs / 2).max(2))).min(most)
    }

    /// How many to send after losing to `lost` with `beaten` the most beaten so far; None when
    /// the answer is known.
    pub fn fewer(&self, lost: usize, beaten: usize) -> Option<usize> {
        let step = self.step?;
        (beaten == 0 && lost > 1).then(|| lost.saturating_sub(step).max(1))
    }
}

/// The tries `picks` names, as "0" or "2:5" (the third, starting from 5 packs); all when empty.
pub fn only(tries: Vec<Try>, picks: &[String]) -> Result<Vec<Try>, String> {
    if picks.is_empty() {
        return Ok(tries);
    }
    picks
        .iter()
        .map(|p| {
            let (i, packs) = p.split_once(':').map_or((p.as_str(), None), |(i, n)| (i, Some(n)));
            let mut t = i
                .parse()
                .ok()
                .and_then(|i: usize| tries.get(i).cloned())
                .ok_or_else(|| format!("no [try ...] line {i}"))?;
            if let Some(n) = packs {
                t.packs = n.parse().ok().filter(|&n| n > 0).ok_or_else(|| format!("{p}: packs is a number"))?;
            }
            Ok(t)
        })
        .collect()
}

/// Which try to fight next, given how many packs each wants (None: it's answered) and how many
/// stand. Placing packs takes longest, so every try that wants the ones standing goes first, then
/// the fewest more, and only then fewer, for which the board is cleared.
pub fn pick(wanted: &[Option<usize>], standing: usize) -> Option<usize> {
    let open = || wanted.iter().enumerate().filter_map(|(i, w)| w.map(|w| (i, w)));
    open()
        .filter(|&(_, w)| w >= standing)
        .min_by_key(|&(i, w)| (w, i))
        .or_else(|| open().max_by_key(|&(i, w)| (w, std::cmp::Reverse(i))))
        .map(|(i, _)| i)
}

/// The `[try techs="A, B" packs=4 step=1 enemy="C" keep=2]` lines of a file for `grounds techs`,
/// in order; `step`, `enemy` and `keep` may be left out.
pub fn parse_tries(text: &str) -> Result<Vec<Try>, String> {
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| l.starts_with("[try ")) {
        let list = |key: &str| -> Option<Vec<String>> {
            let (_, rest) = line.split_once(&format!(" {key}=\""))?;
            let names = rest.split_once('"')?.0.split(',').map(|t| t.trim().to_owned());
            Some(names.filter(|t| !t.is_empty()).collect())
        };
        let techs = list("techs").ok_or_else(|| format!("{line}: needs techs=\"...\""))?;
        let enemy = list("enemy").unwrap_or_default();
        if techs.len() > 4 || enemy.len() > 4 {
            return Err(format!("{line}: a unit equips at most 4 techs"));
        }
        // What's outside the quotes.
        let bare: String = line.trim_end_matches(']').split('"').step_by(2).collect::<Vec<_>>().join(" ");
        let number = |key: &str| {
            bare
                .split_whitespace()
                .find_map(|w| w.strip_prefix(key))
                .map(|n| n.parse().ok().filter(|n| *n > 0))
        };
        let packs = number("packs=").flatten().ok_or_else(|| format!("{line}: needs packs="))?;
        let step = match number("step=") {
            Some(None) => return Err(format!("{line}: step= takes a whole number from 1")),
            step => step.flatten(),
        };
        let keep = match number("keep=") {
            Some(None) => return Err(format!("{line}: keep= takes a whole number from 1")),
            keep => keep.flatten().unwrap_or(0),
        };
        out.push(Try { techs, packs, step, enemy, keep });
    }
    if out.is_empty() {
        return Err("no [try ...] lines found".into());
    }
    Ok(out)
}

/// The board with the try's techs on each side's units and only `packs` of the north's, after the
/// ones that always stand.
pub fn try_board(board: &Board, t: &Try, packs: usize) -> Result<Board, String> {
    let mut b = board.clone();
    for side in &mut b.sides {
        let (techs, first) = match side.half {
            Some(Half::South) => (&t.techs, 0),
            Some(Half::North) => {
                if t.keep + packs > side.units.len() {
                    return Err(format!(
                        "{packs} packs and {} that always stand, but the north lists {}",
                        t.keep,
                        side.units.len()
                    ));
                }
                side.units.truncate(t.keep + packs);
                (&t.enemy, t.keep)
            }
            None => return Err("give each side half=south or north".into()),
        };
        let Some(unit) = side.units.get(first).map(|u| u.unit_id) else { continue };
        for u in side.units.iter_mut().filter(|u| u.unit_id == unit) {
            u.techs = techs.clone();
        }
    }
    Ok(b)
}

/// The units to add to `standing` to make `wanted`, when it only needs more: a side's units
/// already there must be the first ones wanted. None when the board must be cleared instead.
pub fn additions(standing: &Board, wanted: &Board) -> Option<Board> {
    if standing.sides.len() != wanted.sides.len() {
        return None;
    }
    let mut more = wanted.clone();
    for (old, new) in standing.sides.iter().zip(&mut more.sides) {
        // Devices can be used up in a fight.
        if old.half != new.half || !new.devices.is_empty() || !new.units.starts_with(&old.units) {
            return None;
        }
        new.units.drain(..old.units.len());
        new.buildings.clear();
    }
    more.sides.retain(|s| !s.units.is_empty());
    Some(more)
}

/// How many of `count` packs' worth a lost fight cleared: each unit still standing costs its
/// price in reactor HP, 100 for a level 1 pack of Crawlers or Fangs.
pub fn cleared(count: usize, hp_lost: i64) -> f64 {
    count as f64 - hp_lost as f64 / 100.0
}

/// Whether a set-up difference is only one of the north's packs standing up to 2 squares off its
/// spot, which can't decide a fight against many. (The results file still lists it.)
pub fn slightly_off(difference: &str) -> bool {
    let spot = |s: &str| -> Option<(f64, f64)> {
        let (x, y) = s.rsplit_once(" at ")?.1.split_once(',')?;
        Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
    };
    let Some((asked, landed)) = difference
        .strip_prefix("North: ")
        .and_then(|d| d.split_once(" landed at "))
    else {
        return false;
    };
    match (spot(asked), spot(landed)) {
        (Some(a), Some(b)) => (a.0 - b.0).hypot(a.1 - b.1) <= 2.0,
        _ => false,
    }
}

/// A sweep `way=packs`'s fights in the order fought, one line each.
pub fn packs_summary(rows: &[Row]) -> String {
    let mut out = String::new();
    for r in rows {
        let _ = writeln!(
            out,
            "{:>3} packs: {}{}",
            r.distance / 10,
            r.winner_name,
            if r.differences.is_empty() { "" } else { " (set up off, not counted)" }
        );
    }
    out
}

/// What a sweep `way=packs` found, in words.
pub fn packs_result(board: &Board, sweep: &Sweep, beaten: i32, not_beaten: i32) -> String {
    let other = match sweep.moving {
        Half::South => Half::North,
        Half::North => Half::South,
    };
    let (unit, chaff) = (side_name(board, other), side_name(board, sweep.moving));
    if not_beaten > sweep.to / 10 {
        format!("{unit} beats {beaten} {chaff}, the most tried")
    } else if beaten < sweep.from / 10 {
        format!("{unit} doesn't beat {not_beaten} {chaff}, the fewest tried")
    } else {
        format!("{unit} beats {beaten} {chaff}, not {not_beaten}")
    }
}

#[cfg(any(windows, target_os = "macos"))]
pub use driving::*;

#[cfg(any(windows, target_os = "macos"))]
mod driving {
    use super::*;
    use crate::calibration::Calibrations;
    use crate::flow;
    use crate::setup::{self, Options, Report};

    use anyhow::{bail, Context, Result};

    use std::io::Write;
    use std::path::{Path, PathBuf};

    /// Fights in one Testing Grounds session before starting a fresh one, well inside the
    /// preset's round limit.
    const FIGHTS_PER_SESSION: usize = 15;

    /// Most fights spent on one number of units in a sweep `way=packs` when the set-up goes wrong.
    const SET_UP_TRIES: u32 = 3;

    /// Fight every trial `sweep.repeats` times (`way=packs`: find the most units beaten that many
    /// times, fighting only the numbers that needs). Each row is appended to `results` (a CSV file,
    /// created with its header if new) as soon as it's known, and each fight's replay copied
    /// into `keep`, so a run that stops keeps what it found.
    pub fn run(
        board: &Board,
        sweep: &Sweep,
        calibrations: &Calibrations,
        replays: &Path,
        results: &Path,
        keep: &Path,
        report: &dyn Report,
    ) -> Result<Vec<Row>> {
        if let Some(why) = not_ready(board) {
            bail!(why);
        }
        let (trials, skipped) = trials(board, sweep).map_err(anyhow::Error::msg)?;
        for line in &skipped {
            report.line(&format!("skipped {line}"));
        }
        if trials.is_empty() {
            bail!("no distance in the sweep fits on the board");
        }
        std::fs::create_dir_all(keep)?;
        let new_file = !results.exists();
        let mut csv = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(results)
            .with_context(|| format!("opening {}", results.display()))?;
        if new_file {
            if sweep.way == Way::Packs {
                writeln!(csv, "{}", CSV_HEADER.replacen("distance_squares", "packs", 1))?;
            } else {
                writeln!(csv, "{CSV_HEADER}")?;
            }
        }
        let (south, north) = setup::projections(calibrations, setup::board_map(board))?;
        let mut rows = Vec::new();
        // The open session, and its fresh board's view of each half (see `SetUp::reference`).
        let mut session: Option<(crate::driver::Game, (image::RgbImage, image::RgbImage))> = None;
        let mut fights_in_session = 0;
        let total = trials.len() * sweep.repeats as usize;
        let packs = sweep.way == Way::Packs;
        for repeat in 1..=sweep.repeats {
            let mut listed = trials.iter();
            // For way=packs: the most units beaten and the fewest not, and tries at this number.
            let (mut beaten, mut not_beaten) = (sweep.from / 10 - 1, sweep.to / 10 + 1);
            let mut tries = 0;
            loop {
                let trial = if packs {
                    let Some(count) = next_count(beaten, not_beaten) else {
                        report.line(&format!(
                            "result {repeat}: {}",
                            packs_result(board, sweep, beaten, not_beaten)
                        ));
                        break;
                    };
                    trials
                        .iter()
                        .find(|t| t.distance == count * 10)
                        .context("no board for that many units")?
                } else {
                    let Some(trial) = listed.next() else { break };
                    trial
                };
                let n = rows.len() + 1;
                report.line(&if packs {
                    format!("fight {n}: {} packs, repeat {repeat}", trial.distance / 10)
                } else {
                    format!(
                        "fight {n} of {total}: {:.1} squares apart, repeat {repeat}",
                        f64::from(trial.distance) / 10.0
                    )
                });
                let file = match session.as_mut() {
                    Some((game, reference)) if fights_in_session < FIGHTS_PER_SESSION => {
                        // Clear, but line up against the session's first view: one taken now
                        // has drifted with the fights, and would hide the drift.
                        flow::clear_both(game)?;
                        setup::place(
                            game,
                            &trial.board,
                            &south,
                            &north,
                            None,
                            Some(reference),
                            replays,
                            report,
                        )?;
                        flow::run_round_and_save(game, replays)?
                    }
                    _ => {
                        // A fresh session: Testing Grounds on the board's map, its round reached,
                        // research and specialists taken, the first trial placed.
                        let options = Options {
                            fresh: true,
                            leave_out: false,
                        };
                        let (mut game, set_up) =
                            setup::set_up(&trial.board, calibrations, replays, options, report)?;
                        fights_in_session = 0;
                        let file = flow::run_round_and_save(&mut game, replays)?;
                        session = Some((game, set_up.reference));
                        file
                    }
                };
                fights_in_session += 1;
                let row = read_fight(board, trial, repeat, &file, keep)?;
                report.line(&format!(
                    "  {}{}",
                    match row.winner {
                        "draw" => "a draw".to_owned(),
                        "unknown" => "no result read".to_owned(),
                        _ => format!("{} won", row.winner_name),
                    },
                    if row.differences.is_empty() {
                        String::new()
                    } else {
                        format!(" (set up off: {})", row.differences.join("; "))
                    }
                ));
                writeln!(csv, "{}", row.csv())?;
                csv.flush()?;
                if packs {
                    tries += 1;
                    let count = trial.distance / 10;
                    let other = if sweep.moving == Half::North { "south" } else { "north" };
                    if row.differences.is_empty() && row.winner != "unknown" {
                        if row.winner == other {
                            beaten = count;
                        } else {
                            not_beaten = count;
                        }
                        tries = 0;
                    } else if tries >= SET_UP_TRIES {
                        bail!("{count} packs set up wrong {tries} times");
                    }
                }
                rows.push(row);
            }
        }
        flow::tidy_replays();
        Ok(rows)
    }

    /// For each try, turn on its techs and fight its number of packs, then more after each win,
    /// until a fight is lost or every pack the board lists is beaten. The tries take turns (see
    /// `pick`), in as few sessions as they fit, since techs can be turned on and off between fights.
    pub fn run_tries(
        board: &Board,
        tries: &[Try],
        calibrations: &Calibrations,
        replays: &Path,
        results: &Path,
        keep: &Path,
        report: &dyn Report,
    ) -> Result<()> {
        let north_units = board
            .sides
            .iter()
            .find(|s| s.half == Some(Half::North))
            .map_or(0, |s| s.units.len());
        let unit = |half: Half, i: usize| {
            board
                .sides
                .iter()
                .find(|s| s.half == Some(half))
                .and_then(|s| s.units.get(i))
                .with_context(|| format!("the {} needs more units", setup::half_name(half)))
        };
        let mine = unit(Half::South, 0)?;
        std::fs::create_dir_all(keep)?;
        let mut csv = std::fs::File::create(results)?;
        writeln!(csv, "techs,enemy_techs,packs,round,game_version,winner,south_hp_lost,north_hp_lost,set_up_as_asked,differences,replay")?;
        let (south, north) = setup::projections(calibrations, setup::board_map(board))?;
        // The session: the game, each half's empty view, each side's loadout with the techs turned
        // on for each unit, and the board standing there.
        struct Session {
            game: crate::driver::Game,
            reference: (image::RgbImage, image::RgbImage),
            techs: std::collections::HashMap<(bool, u32), (Vec<String>, Vec<String>)>,
            standing: Board,
        }
        let mut session: Option<Session> = None;
        let mut fights = 0;
        // For each try: the packs it faces next, the most beaten, the fewest not, set-ups gone wrong.
        struct Ladder {
            packs: Option<usize>,
            beaten: usize,
            lost_to: usize,
            wrong: u32,
        }
        let most = |t: &Try| north_units.saturating_sub(t.keep);
        let mut ladders: Vec<Ladder> = tries
            .iter()
            .map(|t| Ladder { packs: Some(t.packs.min(most(t))), beaten: 0, lost_to: usize::MAX, wrong: 0 })
            .collect();
        let mut standing_packs = 0;
        loop {
            if fights >= FIGHTS_PER_SESSION {
                session = None;
            }
            if session.is_none() {
                standing_packs = 0;
            }
            let wanted: Vec<_> = ladders.iter().map(|l| l.packs).collect();
            let Some(i) = pick(&wanted, standing_packs) else { break };
            let (t, ladder) = (&tries[i], &mut ladders[i]);
            let label = |l: &[String]| if l.is_empty() { "no techs".to_owned() } else { l.join(" + ") };
            let mut name = label(&t.techs);
            if !t.enemy.is_empty() {
                name += &format!(" vs {}", label(&t.enemy));
            }
            let north_units = most(t);
            let theirs = unit(Half::North, t.keep)?;
            let packs = ladder.packs.take().context("no packs to face")?;
            {
                report.line(&format!("[{name}] against {packs}"));
                let asked = try_board(board, t, packs).map_err(anyhow::Error::msg)?;
                // Techs are turned on in the panel, not on the unit's card.
                let mut bare = asked.clone();
                bare.sides.iter_mut().flat_map(|s| &mut s.units).for_each(|u| u.techs.clear());
                if let Some(s) = session.as_mut() {
                    // Units come back after a fight, so most boards only need more of them.
                    let more = additions(&s.standing, &bare);
                    if more.is_none() {
                        flow::clear_both(&mut s.game)?;
                    }
                    let more = more.as_ref().unwrap_or(&bare);
                    if !more.sides.is_empty() {
                        setup::place(&mut s.game, more, &south, &north, None, Some(&s.reference), replays, report)?;
                    }
                    s.standing = bare;
                } else {
                    let options = Options { fresh: true, leave_out: false };
                    let (game, set_up) =
                        setup::set_up(&bare, calibrations, replays, options, report)?;
                    session = Some(Session {
                        game,
                        reference: set_up.reference,
                        techs: Default::default(),
                        standing: bare,
                    });
                    fights = 0;
                }
                standing_packs = packs;
                let s = session.as_mut().context("no session")?;
                let loadouts = crate::loadouts(replays)?;
                let mut side = Half::South;
                for (half, unit, wanted) in [(Half::South, mine, &t.techs), (Half::North, theirs, &t.enemy)] {
                    let north = half == Half::North;
                    let key = (north, unit.unit_id);
                    if wanted.is_empty() && !s.techs.contains_key(&key) {
                        continue;
                    }
                    let (equipped, on) = s.techs.entry(key).or_insert_with(|| {
                        let equipped = if north { &loadouts.1 } else { &loadouts.0 }
                            .get(&unit.unit_id)
                            .map(|l| l.iter().map(|(_, n)| n.clone()).collect())
                            .unwrap_or_default();
                        (equipped, Vec::new())
                    });
                    if crate::tech_clicks(wanted, &mut equipped.clone(), &mut on.clone()).is_empty() {
                        continue;
                    }
                    setup::switch_to(&mut s.game, half, &mut side);
                    setup::adjust_techs(&mut s.game, &unit.name, wanted, equipped, on)?;
                }
                setup::switch_to(&mut s.game, Half::South, &mut side);
                let game = &mut s.game;
                let file = flow::run_round_and_save(game, replays)?;
                fights += 1;
                let trial = Trial { distance: packs as i32 * 10, gap: 0, board: asked };
                let row = read_fight(board, &trial, 1, &file, keep)?;
                let opt = |v: Option<i64>| v.map(|v| v.to_string()).unwrap_or_default();
                let ok = row.differences.iter().all(|d| slightly_off(d));
                writeln!(
                    csv,
                    "{},{},{packs},{},{},{},{},{},{ok},{},{}",
                    csv_field(&t.techs.join(" + ")),
                    csv_field(&t.enemy.join(" + ")),
                    row.round,
                    row.version,
                    row.winner,
                    opt(row.south_hp_lost),
                    opt(row.north_hp_lost),
                    csv_field(&row.differences.join("; ")),
                    csv_field(&row.replay)
                )?;
                csv.flush()?;
                if !ok || row.winner == "unknown" {
                    report.line(&format!("  set up off: {}", row.differences.join("; ")));
                    ladder.wrong += 1;
                    if ladder.wrong >= SET_UP_TRIES {
                        report.line(&format!("gave up on [{name}]"));
                    } else {
                        ladder.packs = Some(packs);
                    }
                    // The panel's state may not be what's kept here; start over from a known one.
                    session = None;
                    continue;
                }
                let left = if row.winner == "south" { row.north_hp_lost } else { row.south_hp_lost };
                report.line(&format!("  {} won, {} left", row.winner, left.unwrap_or(0)));
                ladder.wrong = 0;
                ladder.packs = if row.winner == "south" {
                    ladder.beaten = packs;
                    Some(t.next(packs, north_units)).filter(|&n| n > packs && n < ladder.lost_to)
                } else {
                    ladder.lost_to = packs;
                    t.fewer(packs, ladder.beaten)
                };
                if ladder.packs.is_none() {
                    report.line(&match ladder.lost_to {
                        usize::MAX => format!("result [{name}]: beats {}, the most tried", ladder.beaten),
                        lost => format!("result [{name}]: beats {}, not {lost}", ladder.beaten),
                    });
                }
            }
        }
        flow::tidy_replays();
        Ok(())
    }

    /// Read a fight's replay: who won, and whether the board it recorded is the trial's.
    fn read_fight(
        board: &Board,
        trial: &Trial,
        repeat: u32,
        file: &Path,
        keep: &Path,
    ) -> Result<Row> {
        let kept: PathBuf = keep.join(file.file_name().context("replay has no file name")?);
        std::fs::copy(file, &kept).with_context(|| format!("keeping {}", file.display()))?;
        let record = BattleRecord::new_from_file(file, false)
            .map_err(|e| anyhow::anyhow!("reading {}: {e:?}", file.display()))?;
        let (_, _, differences) = setup::check_saved(&trial.board, &record)?;
        let outcomes = last_fight(&record);
        let winner = winner(&outcomes);
        let lost = |half: Half| {
            outcomes
                .iter()
                .find(|o| o.half == Some(half))
                .and_then(|o| o.hp_lost)
        };
        let winner_name = match winner {
            "south" => side_name(board, Half::South),
            "north" => side_name(board, Half::North),
            other => other.to_owned(),
        };
        Ok(Row {
            distance: trial.distance,
            gap: trial.gap,
            repeat,
            round: last_fight_round(&record),
            version: record.version.trim().parse().unwrap_or(0),
            winner,
            winner_name,
            south_hp_lost: lost(Half::South),
            north_hp_lost: lost(Half::North),
            differences,
            replay: kept
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUEL: &str = r#"
[sweep move=north from=7 to=33 step=2 repeats=2]
[board map="Railway Town" round=2]
[side name="Sabertooth" half=south]
[unit=Sabertooth at=-7.5,-3.5 level=2]
[/side]
[side name="Rhino" half=north]
[unit=Rhino at=-7.5,3.5 level=2]
[/side]
[/board]"#;

    #[test]
    fn test_parse_sweep() {
        let sweep = Sweep::parse(DUEL).unwrap();
        assert_eq!(sweep.moving, Half::North);
        assert_eq!(sweep.way, Way::Back);
        assert_eq!(
            Sweep::parse("[sweep move=south way=across from=4 to=9]")
                .unwrap()
                .way,
            Way::Across
        );
        assert!(Sweep::parse("[sweep way=up from=4 to=9]").is_err());
        assert_eq!(
            (sweep.from, sweep.to, sweep.step, sweep.repeats),
            (70, 330, 20, 2)
        );
        assert_eq!(sweep.distances().len(), 14);
        assert!(
            Sweep::parse("[sweep from=7 to=9 step=0.5]").is_err(),
            "off the grid"
        );
        assert!(Sweep::parse("[sweep from=9 to=7]").is_err());
        assert!(Sweep::parse("[sweep from=7]").is_err());
        assert!(Sweep::parse("[sweep from=7 to=9 colour=red]").is_err());
        assert!(Sweep::parse("[sweep from=1 to=80 step=1 repeats=99]").is_err());
        assert!(Sweep::parse("no sweep here").is_err());
    }

    #[test]
    fn test_trials_move_one_side_back() {
        let board = Board::parse(DUEL).unwrap();
        let sweep = Sweep::parse(DUEL).unwrap();
        assert_eq!(not_ready(&board), None);
        let (trials, skipped) = trials(&board, &sweep).unwrap();
        // 3x3 units: the Rhino's center can go from 2.5 to 29.5 squares from the middle, so with
        // the Sabertooth at 3.5 the distances 7 to 33 all fit.
        assert_eq!(trials.len(), 14, "{skipped:?}");
        assert!(skipped.is_empty(), "{skipped:?}");
        for t in &trials {
            let saber = &t.board.sides[0].units[0];
            let rhino = &t.board.sides[1].units[0];
            assert_eq!((saber.x, saber.y), (-75, -35), "the other side stays put");
            assert_eq!(rhino.x, -75);
            assert_eq!(rhino.y - saber.y, t.distance);
            assert_eq!(t.gap, t.distance - 30);
        }
        // Past the back of the zone: skipped, and said why.
        let far = Sweep {
            to: 360,
            ..sweep.clone()
        };
        let (trials, skipped) = super::trials(&board, &far).unwrap();
        assert_eq!(trials.len(), 14);
        assert_eq!(skipped.len(), 1, "{skipped:?}");
        assert!(skipped[0].contains("outside"), "{skipped:?}");
        // At the front: the Rhino's edge may come to a square from the middle (6 apart), not
        // onto it (5 apart).
        let near = Sweep {
            from: 50,
            to: 60,
            step: 10,
            ..sweep.clone()
        };
        let (trials, skipped) = super::trials(&board, &near).unwrap();
        assert_eq!(trials.iter().map(|t| t.distance).collect::<Vec<_>>(), [60]);
        assert_eq!(skipped.len(), 1, "{skipped:?}");
        // Distances half a square off the board's own grid can't be reached.
        let half = Sweep {
            from: 75,
            to: 95,
            ..sweep
        };
        assert!(super::trials(&board, &half).is_err());

        // A side with a specialist can be planned but not fought yet.
        let with = DUEL.replace(
            r#"[side name="Rhino" half=north]"#,
            r#"[side name="Rhino" half=north specialists="Cost Control Specialist"]"#,
        );
        let board = Board::parse(&with).unwrap();
        assert!(not_ready(&board).unwrap().starts_with("Rhino has"));
        assert_eq!(super::trials(&board, &sweep).unwrap().0.len(), 14);
    }

    /// The Rhino in the north's flank column, level with the Sabertooth in the south's zone at
    /// its side edge, 4 squares apart across (a square between their edges).
    const FLANK: &str = r#"
[sweep move=south way=across from=3 to=60 step=1]
[board map="Railway Town" round=3]
[side name="Sabertooth" half=south]
[unit=Sabertooth at=-27.5,-5.5 level=2]
[/side]
[side name="Rhino" half=north]
[unit=Rhino at=-31.5,-5.5 level=2]
[/side]
[/board]"#;

    #[test]
    fn test_trials_across_from_a_flank() {
        let board = Board::parse(FLANK).unwrap();
        let sweep = Sweep::parse(FLANK).unwrap();
        let (trials, skipped) = trials(&board, &sweep).unwrap();
        // The Sabertooth's center can go from -27.5 to 27.5 across: 4 to 59 squares from the
        // Rhino. 3 would take it past the zone's side edge, toward the Rhino, and 60 past the
        // far one.
        assert_eq!(trials.len(), 56, "{skipped:?}");
        assert_eq!(
            (trials[0].distance, trials[55].distance),
            (40, 590),
            "{skipped:?}"
        );
        assert_eq!(skipped.len(), 2, "{skipped:?}");
        assert!(skipped.iter().all(|s| s.contains("outside")), "{skipped:?}");
        for t in &trials {
            let saber = &t.board.sides[0].units[0];
            let rhino = &t.board.sides[1].units[0];
            assert_eq!((rhino.x, rhino.y), (-315, -55), "the other side stays put");
            assert_eq!(saber.y, -55, "level");
            assert_eq!(saber.x - rhino.x, t.distance);
            assert_eq!(t.gap, t.distance - 30);
        }

        // Along the board, a flank unit's distance would be wrong: refused.
        let back = Sweep {
            way: Way::Back,
            ..sweep.clone()
        };
        assert!(super::trials(&board, &back).unwrap_err().contains("flank"));
        // Flank columns open in round 3.
        let early = Board::parse(&FLANK.replace("round=3", "round=2")).unwrap();
        assert!(super::trials(&early, &sweep)
            .unwrap_err()
            .contains("round 3"));
        // The two must stand level.
        let off = Board::parse(&FLANK.replace("at=-27.5,-5.5", "at=-27.5,-8.5")).unwrap();
        assert!(super::trials(&off, &sweep).unwrap_err().contains("level"));
        // The moving side can't be the one in the flank.
        let north = Sweep {
            moving: Half::North,
            ..sweep.clone()
        };
        assert!(super::trials(&board, &north)
            .unwrap_err()
            .contains("6 squares wide"));
        // Across needs a flank unit to measure from.
        let lane = Board::parse(&DUEL.replace("round=2", "round=3")).unwrap();
        assert!(super::trials(&lane, &sweep)
            .unwrap_err()
            .contains("isn't in a flank column"));
    }

    fn fixture(name: &str) -> BattleRecord {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join(name);
        BattleRecord::new_from_file(path, false).unwrap()
    }

    /// A Testing Grounds replay saved after one fight (game 2369): your side, south, lost it
    /// and 900 HP; the Bot, north, won.
    #[test]
    fn test_last_fight() {
        let record = fixture("testing_grounds_2369.xml");
        let outcomes = last_fight(&record);
        assert_eq!(outcomes.len(), 2);
        assert_eq!(outcomes[0].half, Some(Half::South));
        assert_eq!(outcomes[0].result, "Lose");
        assert_eq!(outcomes[0].hp_lost, Some(900));
        assert_eq!(outcomes[1].half, Some(Half::North));
        assert_eq!(outcomes[1].result, "Win");
        assert_eq!(outcomes[1].hp_lost, Some(0));
        assert_eq!(winner(&outcomes), "north");
        assert_eq!(last_fight_round(&record), 1);
    }

    /// Game 2.2.0 (2409): a replay saved after round 2's fight, a level 2 Sabertooth (south)
    /// against a level 2 Rhino (north) 7 squares apart, which the Sabertooth won. From 2409 a
    /// round's record lists only the fights before it, but Testing Grounds saves once the next
    /// round has begun, so the replay's last record (round 3's) lists the fight. Round 1 was
    /// fought empty to reach round 2, a draw.
    #[test]
    fn test_last_fight_2409() {
        let record = fixture("testing_grounds_2409.xml");
        assert_eq!(record.version.trim(), "2409");
        let outcomes = last_fight(&record);
        assert_eq!(winner(&outcomes), "south");
        assert_eq!(last_fight_round(&record), 2);
        let north = outcomes
            .iter()
            .find(|o| o.half == Some(Half::North))
            .unwrap();
        assert_eq!((north.result.as_str(), north.hp_lost), ("Lose", Some(200)));
        let south = outcomes
            .iter()
            .find(|o| o.half == Some(Half::South))
            .unwrap();
        assert_eq!((south.result.as_str(), south.hp_lost), ("Win", Some(0)));
    }

    #[test]
    fn test_tries() {
        let text = "x\n[try techs=\"\" packs=3]\n[try techs=\"Shockwave, Range Enhancement\" packs=4]\n";
        let tries = parse_tries(text).unwrap();
        assert_eq!(tries.len(), 2);
        assert!(tries[0].techs.is_empty());
        assert_eq!(tries[1].techs, ["Shockwave", "Range Enhancement"]);
        assert_eq!(tries[1].packs, 4);
        assert!(parse_tries("[try techs=\"a,b,c,d,e\" packs=1]").is_err());
        assert!(parse_tries("[try techs=\"a\"]").is_err());
        assert_eq!((tries[1].step, tries[1].next(4, 21), tries[1].next(4, 5)), (None, 6, 5));
        let one = &parse_tries("[try techs=\"a\" packs=1 step=1]").unwrap()[0];
        assert_eq!((one.packs, one.next(1, 4)), (1, 2));
        assert!(parse_tries("[try techs=\"a\" packs=1 step=0]").is_err());
        let board = Board::parse(DUEL).unwrap();
        let b = try_board(&board, &tries[1], 1).unwrap();
        assert_eq!(b.sides[0].units[0].techs, tries[1].techs);
        assert!(b.sides[1].units[0].techs.is_empty());
        assert!(try_board(&board, &tries[0], 2).is_err());
        assert_eq!((one.fewer(3, 0), one.fewer(1, 0), one.fewer(3, 2)), (Some(2), None, None));
        assert_eq!(tries[1].fewer(3, 0), None);

        // Techs on both sides, and a unit that always stands.
        let t = &parse_tries("[try techs=\"\" packs=2 step=1 enemy=\"Jump Drive, Energy Shield\" keep=1]").unwrap()[0];
        assert_eq!((t.packs, t.keep, t.enemy.len()), (2, 1, 2));
        let mut crowd = board.clone();
        let wasp = BoardUnit { unit_id: 6, name: "Wasp".into(), ..crowd.sides[1].units[0].clone() };
        crowd.sides[1].units.extend([wasp.clone(), wasp]);
        let (one, two) = (try_board(&crowd, t, 1).unwrap(), try_board(&crowd, t, 2).unwrap());
        assert_eq!((one.sides[1].units.len(), two.sides[1].units.len()), (2, 3));
        assert!(two.sides[1].units[0].techs.is_empty());
        assert_eq!(two.sides[1].units[2].techs, t.enemy);
        // One more only needs adding; one fewer needs a clear board.
        let more = additions(&one, &two).unwrap();
        assert_eq!((more.sides.len(), more.sides[0].units.len()), (1, 1));
        assert!(additions(&two, &two).unwrap().sides.is_empty());
        assert!(additions(&two, &one).is_none());
        assert!(slightly_off("North: Fang at 4.5,11.0 landed at Fang at 4.5,10.0"));
        assert!(!slightly_off("North: Fang at 4.5,14.0 landed at Fang at 0.5,18.0"));
        assert!(!slightly_off("South: Arclight at -8.0,-2.0 landed at Arclight at -8.0,-3.0"));
        assert!(!slightly_off("North: missing Fang at 4.5,11.0"));
        assert!((cleared(4, 236) - 1.64).abs() < 1e-9);
    }

    #[test]
    fn test_packs() {
        let code = r#"[board map="Railway Town" round=2]
[side name="Arclight" half=south]
[unit=Arclight at=-8,-2 level=1]
[/side]
[side name="Crawler" half=north]
[unit=Crawler at=-7.5,8 level=1]
[unit=Crawler at=-13.5,8 level=1]
[unit=Crawler at=-1.5,8 level=1]
[/side]
[/board]"#;
        let board = Board::parse(code).unwrap();
        let sweep = Sweep::parse("[sweep move=north way=packs from=1 to=3]").unwrap();
        let (trials, _) = trials(&board, &sweep).unwrap();
        let counts: Vec<usize> = trials.iter().map(|t| t.board.sides[1].units.len()).collect();
        assert_eq!(counts, [1, 2, 3]);
        assert!(trials.iter().all(|t| t.board.sides[0].units.len() == 1));
        assert_eq!(trials[0].gap, 80);
        // More than the board lists, and counts that aren't whole, are refused.
        let more = Sweep::parse("[sweep move=north way=packs from=1 to=4]").unwrap();
        assert!(super::trials(&board, &more).unwrap_err().contains("lists 3"));
        assert!(Sweep::parse("[sweep move=north way=packs from=0.5 to=3]").is_err());
        assert_eq!(packs_result(&board, &sweep, 2, 3), "Arclight beats 2 Crawler, not 3");
        assert_eq!(packs_result(&board, &sweep, 3, 4), "Arclight beats 3 Crawler, the most tried");
        // Whatever the answer, the search finds it, in at most 4 fights out of 15.
        for most in 0..=15 {
            let (mut beaten, mut not_beaten, mut fights) = (0, 16, 0);
            while let Some(n) = next_count(beaten, not_beaten) {
                fights += 1;
                if n <= most {
                    beaten = n
                } else {
                    not_beaten = n
                }
            }
            assert_eq!(beaten, most);
            assert!(fights <= 4);
        }
    }

    #[test]
    fn test_rows_and_summary() {
        let board = Board::parse(DUEL).unwrap();
        let row = |distance: i32, winner: &'static str, off: bool| Row {
            distance,
            gap: distance - 30,
            repeat: 1,
            round: 2,
            version: 2409,
            winner,
            winner_name: if winner == "south" {
                "Sabertooth"
            } else {
                "Rhino"
            }
            .into(),
            south_hp_lost: Some(0),
            north_hp_lost: None,
            differences: if off {
                vec!["North: Rhino at -7.5,9.5 landed, \"far\"".into()]
            } else {
                vec![]
            },
            replay: "x.grbr".into(),
        };
        let line = row(90, "north", true).csv();
        assert_eq!(line.split(',').next(), Some("9.0"));
        assert!(
            line.contains(",false,\"North: Rhino at -7.5,9.5 landed, \"\"far\"\"\","),
            "{line}"
        );
        assert_eq!(CSV_HEADER.split(',').count(), 12);
        assert_eq!(line.split(',').nth(3), Some("2"), "the round");

        let rows = vec![
            row(70, "north", false),
            row(90, "north", false),
            row(90, "south", true),
            row(110, "south", false),
            row(130, "south", false),
        ];
        let text = summary(&board, &rows);
        assert!(
            text.contains("between 9.0 and 11.0 squares: Rhino to Sabertooth"),
            "{text}"
        );

        // Only draws at a distance: a draw, not a split.
        let rows = vec![
            row(70, "north", false),
            row(80, "draw", false),
            row(90, "south", false),
        ];
        let text = summary(&board, &rows);
        assert!(
            text.contains("7.0 and 8.0 squares: Rhino to draw; between 8.0 and 9.0 squares: draw to Sabertooth"),
            "{text}"
        );

        // A distance whose only fight was set up wrong says nothing about the winner.
        let rows = vec![row(70, "south", false), row(90, "north", true)];
        let text = summary(&board, &rows);
        assert!(
            text.contains("Sabertooth at every distance with a fight set up as asked (1 of 2)"),
            "{text}"
        );
    }

    #[test]
    fn test_pick() {
        // Those wanting what stands go first, in order; then the fewest more; then the most fewer.
        assert_eq!(pick(&[Some(5), Some(4), Some(4)], 4), Some(1));
        assert_eq!(pick(&[Some(7), Some(3), Some(5)], 4), Some(2));
        assert_eq!(pick(&[Some(1), Some(3), Some(3), None], 4), Some(1));
        assert_eq!(pick(&[Some(4), Some(3)], 0), Some(1));
        assert_eq!(pick(&[None, None], 4), None);
    }

    #[test]
    fn test_only() {
        let tries = parse_tries("[try techs=\"A\" packs=4]\n[try techs=\"B\" packs=4]").unwrap();
        let picked = only(tries.clone(), &["1:6".to_owned()]).unwrap();
        assert_eq!((picked.len(), picked[0].techs[0].as_str(), picked[0].packs), (1, "B", 6));
        assert_eq!(only(tries.clone(), &[]).unwrap().len(), 2);
        assert!(only(tries.clone(), &["2".to_owned()]).is_err());
        assert!(only(tries, &["0:0".to_owned()]).is_err());
    }
}
