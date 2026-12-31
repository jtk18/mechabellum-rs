# Melting Point against Phantom Ray, equal supply

one Melting Point (400 supply) against 2 Phantom Rays (400 supply), all level 1, with no techs, items,
research or specialists. The Melting Point side stands at the front of its zone; the Phantom Ray side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Melting Point" half=south]
[unit="Melting Point" at=-8,-3 level=1]
[/side]
[side name="Phantom Ray" half=north]
[unit="Phantom Ray" at=-10.5,5 level=1]
[unit="Phantom Ray" at=-5.5,5 level=1]
[/side]
[/board]
```
