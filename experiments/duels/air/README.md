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
draw, **?** no valid fight. A letter in brackets is a fight with one unit up to 2 squares off
its spot, shown where there's no clean one; letters with a slash are repeats that differed. Last,
how many of each fought; a cell with only that hasn't been fought yet.

<!-- results: summarize.mjs -->
116 fights set up as asked and 8 with one unit off, game build 2422, 2026-12-31 to 2027-01-01.

| | Overlord | Phantom Ray | Phoenix | Raiden | Wasp | Wraith |
|---|---|---|---|---|---|---|
| **Fang** | W W W (5 v 1) | W W W (2 v 1) | W W W (2 v 1) | W W W (4 v 1) | W W W (2 v 1) | l l l (3 v 1) |
| **Farseer** | l l W (3 v 2) | (l) l W (2 v 3) | W W W (2 v 3) | l l W (4 v 3) | l W W (2 v 3) | W W W (1 v 1) |
| **Marksman** | W W W (5 v 1) | l l l (2 v 1) |  | l l W (4 v 1) |  | W W W (3 v 1) |
| **Melting Point** | W W W (3 v 2) | l = W (1 v 2) | W W W (1 v 2) | W W W (1 v 1) | l l l (1 v 2) | (W) W W (3 v 4) |
| **Mustang** | W W W (5 v 2) | l l W (1 v 1) |  | W W W (2 v 1) |  | l l W (3 v 2) |
| **Typhoon** | l l l (3 v 2) | (l) l l (2 v 3) | W l l (2 v 3) | l l l (4 v 3) | (W) W W (2 v 3) | W W W (1 v 1) |
| **Void Eye** | l l l (5 v 1) | l l l (2 v 1) | l l l (2 v 1) | l l l (4 v 1) | l l l (2 v 1) | l l l (3 v 1) |
<!-- end of results -->

Fangs beat everything here but Wraiths, which Marksman, Farseer, Typhoon and Melting Point beat at
every distance. Only Fangs beat Phantom Rays at every distance. Void Eyes lost all 18, which says nothing about
them: they can't shoot air without Aerial Mode. With it, see [the anti-air techs](../anti-air/README.md).
