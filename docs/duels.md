# Unit against unit: distance sweeps in Testing Grounds

A duel test answers questions like "how far back must the Rhino start for the Sabertooth to
win?" It sets up one board in the game's Testing Grounds, fights it, moves one side a step
further back, fights again, and so on, then writes down who won at each distance. Each fight is
a real fight in the game, read back from the replay the game saves.

You need the game on Windows or macOS and the `grounds` tool from this repo, set up as in
[testing-grounds.md](testing-grounds.md). A run takes over the mouse; moving the mouse stops it.

## An experiment file

An experiment is a text or markdown file holding a `[sweep]` line and a board code
([board-code.md](board-code.md)). Anything else in the file is notes for people.

```text
[sweep move=north from=5 to=21 step=1 repeats=1]
[board map="Railway Town" round=2]
[side name="Sabertooth" half=south]
[unit=Sabertooth at=-7.5,-2.5 level=2]
[/side]
[side name="Rhino" half=north]
[unit=Rhino at=-7.5,2.5 level=2]
[/side]
[/board]
```

The `[sweep]` line says which side moves and which distances to fight:

| Attribute | Means |
|---|---|
| `move` | `north` or `south`: the side that moves. Every unit of it moves by the same amount, so a group keeps its shape. |
| `way` | `back` (the default): straight back from the middle, distances along the board. `across`: sideways, away from a unit beside it in a flank column, distances across the board (see Flanks below). `packs`: nothing moves; `from` and `to` are how many of that side's units stand on the board (see How many packs below). |
| `from`, `to` | The nearest and farthest distance, in squares. |
| `step` | Squares between distances: a whole number, since units stand on the grid. Default 1. |
| `repeats` | Fights at each distance, 1 to 50. Default 1. `--repeats N` on the command line overrides it. |

**Distance** is measured along the board, center to center, between each side's unit nearest
the middle. In the example the Sabertooth's center is 2.5 squares south of the middle and the
Rhino's 2.5 north, so they start 5 squares apart; both are 3 squares deep, so that leaves 2
squares between their edges. That is as close as two sides can start across the middle, since
neither zone reaches within a square of it; from round 3 a flank column lets them start closer,
side by side. The results give both figures. The board's own distance must be a whole number of
squares from the sweep's distances.

A distance is skipped, with the reason given, when it would put a unit outside the Testing
Grounds deployment zone (from 1 to 31 squares from the middle, from round 2) or on top of a
tower or another unit. Run `--plan` to see which distances fit before fighting.

### Flanks

From round 3, a flank column 6 squares wide opens along each edge of the board, past the side
edges of both zones ([board-code.md](board-code.md)). A side's flank columns reach into the
opponent's half, so a unit there can stand beside an enemy unit in that unit's own zone, a
square apart at the edges in Testing Grounds (whose zones stop a square short of ranked's sides).
`way=back` refuses a board with a flank unit, because its distance along the board wouldn't be
how far apart they are. `way=across` is for this: the other side's unit stands in the flank
column, the moving side stands level with it in its zone and moves across the board away from
it, and the distance is measured across, center to center:

```text
[sweep move=south way=across from=4 to=20 step=1]
[board map="Railway Town" round=3]
[side name="Sabertooth" half=south]
[unit=Sabertooth at=-27.5,-5.5 level=2]
[/side]
[side name="Rhino" half=north]
[unit=Rhino at=-31.5,-5.5 level=2]
[/side]
[/board]
```

Here the Rhino stands in the north's flank column on the left edge (x = -36 to -30), inside the
south's half, and the Sabertooth beside it at the south zone's edge: 4 squares apart, a square
between them. A flank column is long, but `grounds` can only reach part of it, since the
camera doesn't move: on Railway Town, the north's column on the left edge from the middle to
about 17 squares into the south's half, and the south's on the right edge, the same distance
into the north's. None of this has been checked on game 2.2.0 yet; the set-up check will say
whether the units landed where asked.

### How many packs

`way=packs` asks how many of the moving side's units the other side beats. The board lists the most
units wanted, and `[sweep move=north way=packs from=1 to=15]` fights the first so many of them,
halving the range each time instead of trying every number, with `repeats` fights at each number tried.

### Sets of techs

`grounds techs FILE` asks the same question for several sets of techs on the south's unit. The file
holds a board with every pack that may be needed, and one line per set, with how many packs to send first:

```text
[try techs="Armor Enhancement, Shockwave" packs=9]
[try techs="" packs=4]
[try techs="Anti-Air Missile" packs=2 step=1 enemy="Energy Shield" keep=2]
```

A unit equips at most 4 techs. After a win the set faces more packs (half as many again, at least 2
more, or `step=` more if the line gives it), until it loses or has beaten every pack listed. With
`step=`, a set that loses its first fight faces fewer instead, until it wins. `enemy=` puts techs on
the north's packs. `keep=` has the first so many of the north's units stand in every fight without
counting as packs, like Crawlers in front of aircraft. A fight set up wrong is fought again, up to 3
times; a pack standing up to 2 squares off its spot is accepted, and listed in the results.

`grounds` turns the techs on in Testing Grounds Tools, so they needn't be in the account's own
loadout, but the account must have unlocked them. It knows the panel's
layout for every unit but Death Knell, which doesn't appear in 1v1.

The sets take turns: all those that face the number of packs standing fight before more are placed,
which is the slow part. A run that stopped goes on with `--only`, which names the `[try ...]` lines
left, counted from 0, each with the packs to start from if that isn't the line's own: `--only 0,2:5`.

`results.csv` has a line per fight: `techs`, `packs`, `round`, `game_version`, `winner`,
`south_hp_lost`, `north_hp_lost`, `set_up_as_asked`, `differences` and `replay`. In a lost fight each
level 1 Crawler or Fang pack still standing costs the south 100 reactor HP, so `packs` less
`south_hp_lost` / 100 is about how many it cleared. That understates a set sent far more packs than it
can beat, so compare sets on the smallest fight each one lost.

## What can be set

Per unit, in the board code: the unit, its `level`, `techs`, `items` and where it stands.

Per side: `attack` and `defense` (Attack and Defense Enhancement levels) and `specialists`,
for instance `[side name="Rhino" half=north specialists="Cost Control Specialist"]`.
Specialists that change attack, HP or how a unit attacks are the ones that matter here:

- for every unit: Cost Control Specialist (less attack and HP, more supply), Advanced
  Offensive Tactics, Advanced Defensive Tactics, Fortified Specialist, Advanced Targeting
  System (more range for ranged units);
- for one unit type, the unit's own specialists, such as Mass-Produced, Elite and Berserk
  Rhino, or Extended Range, Mass-Produced and Improved Sabertooth.

**Not yet:** `grounds` can't set research levels or specialists in Testing Grounds; finding the
clicks for them needs the game. Until then, `grounds sweep` plans a code with them but refuses
to fight it.

## Running one

```sh
cargo build --release -p mechabellum-grounds
target/release/grounds sweep --plan experiments/duels/sabertooth-vs-rhino.md
target/release/grounds sweep experiments/duels/sabertooth-vs-rhino.md
```

Start the game first; `grounds` finds its way into Testing Grounds on the board's map from the
main menu, the lobby or a round. Every 15 fights it starts a fresh session. On game 2.2.0 it
was checked on macOS (2026-12-22). The camera drifts a little with each fight, so every fight in
a session lines up against the view of the fresh board, where placements land exactly.

Results go to `results/<file name>/<date>-<system>/` beside the experiment file, or `--out DIR`:

- `results.csv`: one line per fight, written as soon as it's known, so a run that stops keeps
  what it found. Columns: `distance_squares`, `gap_squares` (between edges), `repeat`, `round`
  (the round it was fought in), `game_version`, `winner` (`south`, `north`, `draw` or
  `unknown`), `winner_side` (the side's name), `south_hp_lost` and `north_hp_lost` (reactor HP
  the fight cost each side), `set_up_as_asked`, `differences`, `replay`.
- `summary.txt`: at each distance, how many fights each side won, and between which distances
  the winner changes.
- `replays/`: each fight's replay, so the result can be checked or re-read later.
- `experiment.txt`: a copy of the experiment file as it was run.

## Controls

A result means little alone. Each sweep should come with these:

1. **The set-up check.** Every fight's replay is read back and compared with the board asked
   for: each unit's type, place, level, rotation, techs and items, the buildings and devices,
   and each side's research levels and specialists. A fight set up differently is marked
   `set_up_as_asked=false` with what differed, and the summary counts it apart.
2. **Without the variable.** To show what a specialist or research level does, run the same
   sweep without it. If the distance where the winner changes doesn't move, the variable
   didn't matter in this duel.
3. **Sides swapped.** Run the mirror image: the same units on the other halves, the other side
   moving. In Testing Grounds the south half is yours and the north the Bot's, and the result
   shouldn't depend on that. If it does, every result needs both.
4. **Repeats.** Attack timing has a random part. A hypothesis from another project's notes,
   not checked here: it's drawn from the round number and the team, so the same board fought in
   the same round comes out the same. Within a session each fight is in a new round, and the
   `round` column records it; repeat the distances near the change and see whether the winner
   holds across rounds.

## Scope

A result holds for what was fought: the game version (in `game_version`), the map, the round,
the lane (or the flank), the levels, techs and items, and Testing Grounds rather than a ranked match. Say so
when quoting one. Distances are in squares; how many meters the game's text means by a square
hasn't been measured.

## Re-running someone's experiment

An experiment file is all another person needs: clone this repo, build `grounds`, set the game
up as [testing-grounds.md](testing-grounds.md) says (16:10 picture, "Increase max camera
height" on, and on macOS the Accessibility and Screen Recording permissions), and run the same
file. Results are kept per system and date, so several people's runs of one experiment sit side
by side.

To share results, send `results.csv` and `summary.txt`. The replays, and the replay names in
`results.csv`, carry your account name; share them only if you're happy to.
`experiments/**/results/` is in `.gitignore` so a run isn't committed by accident.
