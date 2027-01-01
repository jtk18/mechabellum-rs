# Fang against Overlord, equal supply

5 Fangs (500 supply) against one Overlord (500 supply), all level 1, with no techs, items,
research or specialists. The Fang side stands at the front of its zone; the Overlord side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Fang" half=south]
[unit="Fang" at=-18.5,-2 level=1]
[unit="Fang" at=-12.5,-2 level=1]
[unit="Fang" at=-6.5,-2 level=1]
[unit="Fang" at=-0.5,-2 level=1]
[unit="Fang" at=5.5,-2 level=1]
[/side]
[side name="Overlord" half=north]
[unit="Overlord" at=-7.5,6.5 level=1]
[/side]
[/board]
```
