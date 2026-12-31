# Mustang against Raiden, equal supply

2 Mustangs (400 supply) against one Raiden (400 supply), all level 1, with no techs, items,
research or specialists. The Mustang side stands at the front of its zone; the Raiden side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Mustang" half=south]
[unit="Mustang" at=-10.5,-2 level=1]
[unit="Mustang" at=-5.5,-2 level=1]
[/side]
[side name="Raiden" half=north]
[unit="Raiden" at=-8,6 level=1]
[/side]
[/board]
```
