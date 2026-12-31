# Void Eye against Raiden, equal supply

4 Void Eyes (400 supply) against one Raiden (400 supply), all level 1, with no techs, items,
research or specialists. The Void Eye side stands at the front of its zone; the Raiden side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Void Eye" half=south]
[unit="Void Eye" at=-20,-2 level=1]
[unit="Void Eye" at=-15,-2 level=1]
[unit="Void Eye" at=-10,-2 level=1]
[unit="Void Eye" at=-5,-2 level=1]
[/side]
[side name="Raiden" half=north]
[unit="Raiden" at=-8,6 level=1]
[/side]
[/board]
```
