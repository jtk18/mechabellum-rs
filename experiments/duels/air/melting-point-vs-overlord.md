# Melting Point against Overlord, closest supply

3 Melting Points (1200 supply) against 2 Overlords (1000 supply), all level 1, with no techs, items,
research or specialists. The Melting Point side stands at the front of its zone; the Overlord side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Melting Point" half=south]
[unit="Melting Point" at=-15,-3 level=1]
[unit="Melting Point" at=-10,-3 level=1]
[unit="Melting Point" at=-5,-3 level=1]
[/side]
[side name="Overlord" half=north]
[unit="Overlord" at=-10.5,5.5 level=1]
[unit="Overlord" at=-5.5,5.5 level=1]
[/side]
[/board]
```
