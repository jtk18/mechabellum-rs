# Sabertooth against Rhino, equal supply

One Sabertooth against one Rhino (200 supply a side), all level 1, with no techs, items,
research or specialists. The Sabertooth side stands at the front of its zone; the Rhino side starts
further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Sabertooth" half=south]
[unit="Sabertooth" at=-7.5,-2.5 level=1]
[/side]
[side name="Rhino" half=north]
[unit="Rhino" at=-7.5,5.5 level=1]
[/side]
[/board]
```
