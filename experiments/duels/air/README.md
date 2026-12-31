# Anti-air against air

Which units shoot down air for the same supply? No techs, so units that only reach air with one
aren't here. Where the prices don't divide (Overlord 500, Farseer and Typhoon 300) the sides are as
close as whole units get; each file says by how much. Mustangs and Marksmen against Phoenixes and
Wasps are in [the first set](../units/README.md).

Scope: level 1, no items, research or specialists, Railway Town, Testing Grounds, one fight per
cell. The first-named side is always the south half; no swapped controls. Each fight is in the
next round of its session, so distance and round change together. Prices are from `list_price` in
`game_data.rs`, measured on 2.0 matches.

## Results

A cell gives who won at about 8 / 16 / 24 squares: **W** the row's unit, **l** the column's, **=** a
draw, **?** no valid fight. In brackets, how many of each fought; an empty result
hasn't been fought yet.

<!-- results: summarize.mjs -->
| | Overlord | Phantom Ray | Phoenix | Raiden | Wasp | Wraith |
|---|---|---|---|---|---|---|
| **Fang** | (5 v 1) | (2 v 1) | (2 v 1) | (4 v 1) | (2 v 1) | (3 v 1) |
| **Farseer** | (3 v 2) | (2 v 3) | (2 v 3) | (4 v 3) | (2 v 3) | (1 v 1) |
| **Marksman** | (5 v 1) | (2 v 1) |  | (4 v 1) |  | (3 v 1) |
| **Melting Point** | (3 v 2) | (1 v 2) | (1 v 2) | (1 v 1) | (1 v 2) | (3 v 4) |
| **Mustang** | (5 v 2) | (1 v 1) |  | (2 v 1) |  | (3 v 2) |
| **Typhoon** | (3 v 2) | (2 v 3) | (2 v 3) | (4 v 3) | (2 v 3) | (1 v 1) |
| **Void Eye** | (5 v 1) | (2 v 1) | (2 v 1) | (4 v 1) | (2 v 1) | (3 v 1) |
<!-- end of results -->
