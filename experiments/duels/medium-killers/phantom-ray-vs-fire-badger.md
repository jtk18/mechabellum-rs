# Phantom Ray against Fire Badger, equal supply

one Phantom Ray (200 supply) against one Fire Badger (200 supply), all level 1, with no techs, items,
research or specialists. The Phantom Ray side stands at the front of its zone; the Fire Badger side starts
further back each fight. Does it kill medium mechs? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Phantom Ray" half=south]
[unit="Phantom Ray" at=-7.5,-2 level=1]
[/side]
[side name="Fire Badger" half=north]
[unit="Fire Badger" at=-7.5,6 level=1]
[/side]
[/board]
```
