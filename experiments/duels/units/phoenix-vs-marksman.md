# Phoenix against Marksman, equal supply

One Phoenix against 2 Marksman squads (200 supply a side), all level 1, with no techs, items,
research or specialists. The Phoenix side stands at the front of its zone; the Marksman side starts
further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Phoenix" half=south]
[unit="Phoenix" at=-8,-2 level=1]
[/side]
[side name="Marksman" half=north]
[unit="Marksman" at=-11,6 level=1]
[unit="Marksman" at=-5,6 level=1]
[/side]
[/board]
```
