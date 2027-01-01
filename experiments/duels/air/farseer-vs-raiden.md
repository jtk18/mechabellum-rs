# Farseer against Raiden, equal supply

4 Farseers (1200 supply) against 3 Raidens (1200 supply), all level 1, with no techs, items,
research or specialists. The Farseer side stands at the front of its zone; the Raiden side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Farseer" half=south]
[unit="Farseer" at=-13.5,-2.5 level=1]
[unit="Farseer" at=-9.5,-2.5 level=1]
[unit="Farseer" at=-5.5,-2.5 level=1]
[unit="Farseer" at=-1.5,-2.5 level=1]
[/side]
[side name="Raiden" half=north]
[unit="Raiden" at=-15,6 level=1]
[unit="Raiden" at=-10,6 level=1]
[unit="Raiden" at=-5,6 level=1]
[/side]
[/board]
```
