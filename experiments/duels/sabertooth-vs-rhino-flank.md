# Sabertooth against a Rhino from a flank

The same duel as [sabertooth-vs-rhino.md](sabertooth-vs-rhino.md), started closer than the
main zones allow. From round 3 the north's flank column on the left edge reaches into the
south's half, so the Rhino can stand there beside the Sabertooth. The Sabertooth starts level
with it at its zone's left edge, 4 squares away center to center (a square between their
edges), and moves a square further across the board each fight, out to 20. Both are level 2,
with no techs, items, research or specialists. See [docs/duels.md](../../docs/duels.md), under
Flanks.

**Question.** Does the Rhino still win this close, and from how far across does the Sabertooth
win? Along the board (that file), the Rhino won at 5 and 6 squares and the Sabertooth from 9.
Here the two meet side on rather than head on, so the change may come at another distance.

**Not yet run.** Placing a unit in a flank column hasn't been checked on game 2.2.0, and the
Rhino's spot lies beyond the squares the aim was measured on; the set-up check will say whether
it landed where asked.

```text
[sweep move=south way=across from=4 to=20 step=1 repeats=1]
[board map="Railway Town" round=3]
[side name="Sabertooth" half=south]
[unit=Sabertooth at=-27.5,-5.5 level=2]
[/side]
[side name="Rhino" half=north]
[unit=Rhino at=-31.5,-5.5 level=2]
[/side]
[/board]
```
