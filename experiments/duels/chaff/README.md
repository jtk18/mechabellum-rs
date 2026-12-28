# Chaff clear against chaff

Which units clear Crawlers and Fangs at equal supply, and from how far? Each file pits one
clearing unit at the front of its zone against as many chaff squads as its price buys (100
supply each), at three distances: about 8, 16 and 24 squares, center to center.

Scope: level 1, no techs, items, research or specialists, Railway Town, Testing Grounds, one
fight per distance. Each fight is in the next round of its session, so distance and round change
together. The clearing unit is the south half, except in the `-swapped` files, which are the control
for sides.
Prices are from `list_price` in `game_data.rs`, measured on 2.0 matches.

## Results on 2.2.1 (2026-12-26 and 27)

Who won at about 8 / 16 / 24 squares: **C** the clearing unit, **x** the chaff, **?** no valid fight.
One fight per cell; the matchups that were repeated are in the next table. A fight counts only if its replay shows both sides where the file asked.

| Clearing unit | vs Crawler | vs Fang |
|---|---|---|
| Arclight | C C C | C C C |
| Fire Badger | C C C | C C C |
| Hound | C C C | C C C |
| Tarantula | C C C | C C C |
| Typhoon | C C C | C C C |
| Vulcan | C C C | C C C |
| Wraith | C C C | C C C |
| Sledgehammer | x C x | C C C |
| Phoenix | C C C | x x x |
| Wasp | C C C | x x x |
| Stormcaller | x x x | x C C |
| Scorpion | x x x | x C C |
| Rhino | x x C | x x C |
| Mustang | x x x | x x C |
| Fortress | x x x | x x x |
| Marksman | x x x | x x x |
| Melting Point | x x x | x x x |
| Sabertooth | x x x | x x x |
| Void Eye | x x x | x x x |
| Vortex | x x x | x x x |

**Control, sides swapped:** Arclight, Fire Badger and Vulcan won all 18 of their fights from the
north too. Mustang lost to Crawler 3 of 3 again. Against Fang it won at 16 squares from the north
and lost there from the south; one fight each way can't say whether that's the side or a close
matchup.

**Repeats.** Fights the clearing unit won, of all valid ones, first runs included:

| Matchup | ~8 | ~16 | ~24 |
|---|---|---|---|
| Sledgehammer vs Crawler | 3 of 4 | 4 of 4 | 1 of 3 |
| Mustang vs Fang (both sides) | 1 of 4 | 3 of 4 | 4 of 4 |
| Stormcaller vs Fang | 0 of 3 | 2 of 3 | 2 of 2 |
| Scorpion vs Fang | 0 of 2 | 3 of 3 | 3 of 3 |
| Rhino vs Fang | 0 of 3 | 0 of 3 | 3 of 3 |
| Rhino vs Crawler | 0 of 4 | 0 of 4 | 1 of 4 |

So against Fangs these units gain with distance; the Rhino's first win over Crawlers at 24 didn't
repeat; and the Sledgehammer beats Crawlers from up to 16 squares, with 24 unsettled.

**Limits.** The rows that weren't repeated rest on one fight per distance.

**Set-ups that failed**, left out above:

- Three squads 5 squares apart: the second and third Crawler or Fang landed 2 squares off. All six
  Typhoon fights were rerun with the squads 6 apart, which fixed it; the table has the reruns.
- In five third fights the clearing unit stayed on its spawn pad: Void Eye against Fang and Vortex
  against Crawler twice each, Wraith against Crawler once. Fought as the first fight of a new
  session, all three set up correctly; the table has those. It happened twice more in the repeats,
  in a session's fourth and sixth fights. Cause not found.
