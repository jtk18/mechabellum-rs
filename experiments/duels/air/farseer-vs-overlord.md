# Farseer against Overlord, closest supply

3 Farseers (900 supply) against 2 Overlords (1000 supply), all level 1, with no techs, items,
research or specialists. The Farseer side stands at the front of its zone; the Overlord side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Farseer" half=south]
[unit="Farseer" at=-12.5,-2.5 level=1]
[unit="Farseer" at=-8.5,-2.5 level=1]
[unit="Farseer" at=-4.5,-2.5 level=1]
[/side]
[side name="Overlord" half=north]
[unit="Overlord" at=-10.5,5.5 level=1]
[unit="Overlord" at=-5.5,5.5 level=1]
[/side]
[/board]
```
