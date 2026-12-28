# Fortress against Melting Point, equal supply

One Fortress against one Melting Point (400 supply a side), all level 1, with no techs, items,
research or specialists. The Fortress side stands at the front of its zone; the Melting Point side starts
further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Fortress" half=south]
[unit="Fortress" at=-8,-3 level=1]
[/side]
[side name="Melting Point" half=north]
[unit="Melting Point" at=-8,5 level=1]
[/side]
[/board]
```
