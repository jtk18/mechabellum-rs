# Unit against unit at equal supply

Which unit wins when both sides spend the same? Each file puts one side at the front of its zone
and starts the other further back each fight: about 8, 16 and 24 squares, center to center.

Scope: level 1, no techs, items, research or specialists, Railway Town, Testing Grounds, one
fight per distance. The first-named side is always the south half; no swapped controls. Each fight
is in the next round of its session, so distance and round change together. Prices are from
`list_price` in `game_data.rs`, measured on 2.0 matches.

## Results on 2.2.1 (2026-12-27)

126 fights; 125 were set up as asked, and only those count. In each, the losing side is the one
that lost reactor HP. A cell gives who won at about 8 / 16 / 24 squares: **W** the row's unit,
**l** the column's, **?** no valid fight.

**200 supply, one against one**

| | Rhino | Tarantula | Sledgehammer | Fire Badger | Stormcaller | Mustang |
|---|---|---|---|---|---|---|
| Sabertooth | W W W | W W W | W W W | W W W | W W W | W W l |
| Rhino | | W W W | W W W | W W W | W W W | W W W |
| Tarantula | | | W W W | W W W | W l ? | W W W |
| Sledgehammer | | | | l W W | W W W | W W W |
| Fire Badger | | | | | W W W | W W W |
| Stormcaller | | | | | | W l l |

**100 supply, one against one**

| | Marksman | Void Eye | Arclight | Hound |
|---|---|---|---|---|
| Vortex | W W l | W W W | W W W | W W W |
| Marksman | | l W W | l W W | l W W |
| Void Eye | | | W l W | W W W |
| Arclight | | | | W W W |

**400 supply**

| | Fortress | Vulcan |
|---|---|---|
| Melting Point | W W W | W W W |
| Fortress | | W W W |

| | Fortress | Vulcan | Melting Point |
|---|---|---|---|
| 4 Marksman squads | l l W | l W W | l W W |

**Air, 200 supply**

| | Phoenix | Wasp |
|---|---|---|
| Mustang | W W W | W W W |
| Wasp | W W W | |
| 2 Marksman squads | W W W | l l l |

**Limits.** One fight per cell. A row that changes once with distance fits a longer range or a
faster approach, but Arclight against Void Eye (l W l from the Arclight's side) and the
Sabertooth's one loss to a Mustang need repeats before they mean anything. Tarantula against
Stormcaller at 24 has no valid fight: the Tarantula stayed on its spawn pad.
