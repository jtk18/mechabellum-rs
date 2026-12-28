# Sabertooth against Sledgehammer, equal supply

One Sabertooth against one Sledgehammer (200 supply a side), all level 1, with no techs, items,
research or specialists. The Sabertooth side stands at the front of its zone; the Sledgehammer side starts
further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Sabertooth" half=south]
[unit="Sabertooth" at=-7.5,-2.5 level=1]
[/side]
[side name="Sledgehammer" half=north]
[unit="Sledgehammer" at=-7.5,6 level=1]
[/side]
[/board]
```
