# Medium killers against medium mechs

Which units beat the 200-supply mechs when both sides spend the same? No techs. Each file puts the
killer at the front of its zone and starts the mechs further back each fight.

Scope: level 1, no items, research or specialists, Railway Town, Testing Grounds, one fight per
cell. The first-named side is always the south half; no swapped controls. Each fight is in the
next round of its session, so distance and round change together. Prices are from `list_price` in
`game_data.rs`, measured on 2.0 matches.

## Results

A cell gives who won at about 8 / 16 / 24 squares: **W** the row's unit, **l** the column's, **=** a
draw, **?** no valid fight. A letter in brackets is a fight with one unit up to 2 squares off
its spot, shown where there's no clean one; letters with a slash are repeats that differed. Last,
how many of each fought; a cell with only that hasn't been fought yet.

<!-- results: summarize.mjs -->
150 fights set up as asked and 3 with one unit off, game build 2422, 2026-12-31 to 2027-01-01.

| | Fire Badger | Rhino | Sabertooth | Sledgehammer | Tarantula |
|---|---|---|---|---|---|
| **Fortress** | W W W (1 v 2) | W W W (1 v 2) | W W W (1 v 2) | W W W (1 v 2) | W W W (1 v 2) |
| **Hacker** | l W W (1 v 1) | l l l (1 v 1) | l l l (1 v 1) | l l l (1 v 1) | l l l (1 v 1) |
| **Marksman** | l W W (2 v 1) | l l l (2 v 1) | l l W (2 v 1) | l W W (2 v 1) | l W W (2 v 1) |
| **Melting Point** | W W W (1 v 2) | W W W (1 v 2) | l W W (1 v 2) | W W W (1 v 2) | W W W (1 v 2) |
| **Phantom Ray** | W W W (1 v 1) | W W W (1 v 1) | W W W (1 v 1) | W W W (1 v 1) | W W W (1 v 1) |
| **Phoenix** | W W W (1 v 1) | W W W (1 v 1) | W W W (1 v 1) | W W W (1 v 1) | W W W (1 v 1) |
| **Scorpion** | W W W (2 v 3) | W W W (2 v 3) | l l l (2 v 3) | (W) W W (2 v 3) | W W W (2 v 3) |
| **Steel Ball** | W W W (1 v 1) | W W W (1 v 1) | W W W (1 v 1) | W W W (1 v 1) | W W W (1 v 1) |
| **Void Eye** | W W W (2 v 1) | W W W (2 v 1) | W W W (2 v 1) | W W W (2 v 1) | W W W (2 v 1) |
| **Vortex** | W W W (2 v 1) | l l l (2 v 1) | W l l (2 v 1) | W W W (2 v 1) | W W W (2 v 1) |
<!-- end of results -->

Phantom Ray, Phoenix, Steel Ball, Void Eye and Fortress won all 15 of theirs; the first two fly, and
none of these mechs shot them down. Melting Point lost once, to Sabertooths up close. Scorpion lost
only to Sabertooths, Vortex to Rhinos and to Sabertooths past 8 squares. Marksmen need distance
and never beat the Rhino. The Hacker beat only Fire Badgers.
