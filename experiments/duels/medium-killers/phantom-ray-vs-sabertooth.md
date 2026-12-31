# Phantom Ray against Sabertooth, equal supply

one Phantom Ray (200 supply) against one Sabertooth (200 supply), all level 1, with no techs, items,
research or specialists. The Phantom Ray side stands at the front of its zone; the Sabertooth side starts
further back each fight. Does it kill medium mechs? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Phantom Ray" half=south]
[unit="Phantom Ray" at=-7.5,-2 level=1]
[/side]
[side name="Sabertooth" half=north]
[unit="Sabertooth" at=-7.5,6.5 level=1]
[/side]
[/board]
```
