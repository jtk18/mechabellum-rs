# Marksman against Melting Point, equal supply

4 Marksman squads against one Melting Point (400 supply a side), all level 1, with no techs, items,
research or specialists. The Marksman side stands at the front of its zone; the Melting Point side starts
further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Marksman" half=south]
[unit="Marksman" at=-17,-2 level=1]
[unit="Marksman" at=-11,-2 level=1]
[unit="Marksman" at=-5,-2 level=1]
[unit="Marksman" at=1,-2 level=1]
[/side]
[side name="Melting Point" half=north]
[unit="Melting Point" at=-8,6 level=1]
[/side]
[/board]
```
