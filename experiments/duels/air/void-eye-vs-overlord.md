# Void Eye against Overlord, equal supply

5 Void Eyes (500 supply) against one Overlord (500 supply), all level 1, with no techs, items,
research or specialists. The Void Eye side stands at the front of its zone; the Overlord side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Void Eye" half=south]
[unit="Void Eye" at=-25,-2 level=1]
[unit="Void Eye" at=-20,-2 level=1]
[unit="Void Eye" at=-15,-2 level=1]
[unit="Void Eye" at=-10,-2 level=1]
[unit="Void Eye" at=-5,-2 level=1]
[/side]
[side name="Overlord" half=north]
[unit="Overlord" at=-7.5,6.5 level=1]
[/side]
[/board]
```
