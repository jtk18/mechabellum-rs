# Sabertooth against a Rhino

The control for [sabertooth-vs-rhino-cost-control.md](sabertooth-vs-rhino-cost-control.md):
the same duel with no specialist on either side. A level 2 Sabertooth starts at the front of
its half every fight; a level 2 Rhino starts further back each time, a square at a time from 5
squares apart (center to center, the closest two sides can start across the middle) to 21. See
[docs/duels.md](../../docs/duels.md).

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

## Results

**2026-12-22, game 2.2.0.0.2409, macOS.** Railway Town, the lane at x = -7.5, both units level 2
with no techs, items, research or specialists. One fight per distance; each fight in a session
is in the next round (the `round` column), and a fresh session starts after 15. Every fight was
set up as asked (checked against its replay).

| Apart (center to center) | Between edges | Round | Winner | Reactor HP lost |
|---|---|---|---|---|
| 5 | 2 | 2 | Rhino | Sabertooth's side 200 |
| 6 | 3 | 3 | Rhino | 200 |
| 7 | 4 | 4 | Rhino | 200 |
| 8 | 5 | 5 | draw | none |
| 9 to 19 | 6 to 16 | 6 to 16 | Sabertooth, all 11 | Rhino's side 200 each |
| 20, 21 | 17, 18 | 2, 3 | Sabertooth | 200 each |

The Rhino wins only when it starts within about 7 squares; from 9 the Sabertooth wins every
time. The change isn't sharp. In earlier fights the same day, with each unit a square further
back (Sabertooth at -3.5), the Sabertooth won from 7 squares apart in round 2 four times out of
four, and from 9 and 11 in rounds 3 and 4.

**Repeats near the change** (same set-up, stopped after 5 of 12 fights): 6 squares apart, the
Rhino won in rounds 2 and 6; 7 apart was a draw in round 3 (the Rhino had won it in round 4); 8
apart a draw again, in round 4; 9 apart the Sabertooth won in round 5. So 6 is the Rhino's, 9
the Sabertooth's, and 7 to 8 goes either way or neither, by round. Finishing the repeats (`from=6
to=9 repeats=3`) would say how often.

**Scope.** One map, one lane, one round per fight, Testing Grounds rather than a ranked match.
A Rhino at full strength loses from 9 squares on, so the ranked fight that started this (a Rhino
weakened by Cost Control winning from about 10) most likely turned on something this duel
leaves out: techs, items, research, other units, or the angle they met at. The Cost Control
sweep will show whether the specialist alone moves the change. This sweep also stops at 5 squares
because neither zone comes closer to the middle; from round 3 a Rhino in a flank column can
start beside the Sabertooth, a square away, which
[sabertooth-vs-rhino-flank.md](sabertooth-vs-rhino-flank.md) sets up.
