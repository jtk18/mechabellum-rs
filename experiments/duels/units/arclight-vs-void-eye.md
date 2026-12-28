# Arclight against Void Eye, equal supply

One Arclight against one Void Eye (100 supply a side), all level 1, with no techs, items,
research or specialists. The Arclight side stands at the front of its zone; the Void Eye side starts
further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Arclight" half=south]
[unit="Arclight" at=-8,-2 level=1]
[/side]
[side name="Void Eye" half=north]
[unit="Void Eye" at=-8,6 level=1]
[/side]
[/board]
```
