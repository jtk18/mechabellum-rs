# Farseer against Phantom Ray, equal supply

2 Farseers (600 supply) against 3 Phantom Rays (600 supply), all level 1, with no techs, items,
research or specialists. The Farseer side stands at the front of its zone; the Phantom Ray side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Farseer" half=south]
[unit="Farseer" at=-9.5,-2.5 level=1]
[unit="Farseer" at=-5.5,-2.5 level=1]
[/side]
[side name="Phantom Ray" half=north]
[unit="Phantom Ray" at=-15.5,6 level=1]
[unit="Phantom Ray" at=-10.5,6 level=1]
[unit="Phantom Ray" at=-5.5,6 level=1]
[/side]
[/board]
```
