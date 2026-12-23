# Sabertooth against a Rhino with Cost Control, halves swapped

The mirror of [sabertooth-vs-rhino-cost-control.md](sabertooth-vs-rhino-cost-control.md): the
Rhino on the south half (yours in Testing Grounds) and moving, the Sabertooth on the north (the
Bot's). The winner should change at the same distance; if it doesn't, the half matters and
every result needs both. See [docs/duels.md](../../docs/duels.md).

```text
[sweep move=south from=5 to=21 step=1 repeats=1]
[board map="Railway Town" round=2]
[side name="Rhino" half=south specialists="Cost Control Specialist"]
[unit=Rhino at=-7.5,-2.5 level=2]
[/side]
[side name="Sabertooth" half=north]
[unit=Sabertooth at=-7.5,2.5 level=2]
[/side]
[/board]
```
