# Hound against Vortex, equal supply

One Hound against one Vortex (100 supply a side), all level 1, with no techs, items,
research or specialists. The Hound side stands at the front of its zone; the Vortex side starts
further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Hound" half=south]
[unit="Hound" at=-8,-2 level=1]
[/side]
[side name="Vortex" half=north]
[unit="Vortex" at=-8,6 level=1]
[/side]
[/board]
```
