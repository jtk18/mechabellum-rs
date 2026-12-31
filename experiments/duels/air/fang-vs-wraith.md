# Fang against Wraith, equal supply

3 Fangs (300 supply) against one Wraith (300 supply), all level 1, with no techs, items,
research or specialists. The Fang side stands at the front of its zone; the Wraith side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Fang" half=south]
[unit="Fang" at=-15.5,-2 level=1]
[unit="Fang" at=-10.5,-2 level=1]
[unit="Fang" at=-5.5,-2 level=1]
[/side]
[side name="Wraith" half=north]
[unit="Wraith" at=-7.5,6.5 level=1]
[/side]
[/board]
```
