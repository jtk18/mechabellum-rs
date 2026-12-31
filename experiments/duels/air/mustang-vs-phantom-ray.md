# Mustang against Phantom Ray, equal supply

one Mustang (200 supply) against one Phantom Ray (200 supply), all level 1, with no techs, items,
research or specialists. The Mustang side stands at the front of its zone; the Phantom Ray side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Mustang" half=south]
[unit="Mustang" at=-7.5,-2 level=1]
[/side]
[side name="Phantom Ray" half=north]
[unit="Phantom Ray" at=-7.5,6 level=1]
[/side]
[/board]
```
