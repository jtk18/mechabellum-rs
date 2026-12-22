# Sabertooth against a Rhino

The control for [sabertooth-vs-rhino-cost-control.md](sabertooth-vs-rhino-cost-control.md):
the same duel with no specialist on either side. A level 2 Sabertooth stands still; a level 2
Rhino starts further back each fight, two squares at a time from 7 squares apart (center to
center) to 33. See [docs/duels.md](../../docs/duels.md).

This one needs nothing `grounds` can't set, so it can run now.

```text
[sweep move=north from=7 to=33 step=2 repeats=1]
[board map="Railway Town" round=2]
[side name="Sabertooth" half=south]
[unit=Sabertooth at=-7.5,-3.5 level=2]
[/side]
[side name="Rhino" half=north]
[unit=Rhino at=-7.5,3.5 level=2]
[/side]
[/board]
```
