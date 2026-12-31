# Melting Point against Fire Badger, equal supply

one Melting Point (400 supply) against 2 Fire Badgers (400 supply), all level 1, with no techs, items,
research or specialists. The Melting Point side stands at the front of its zone; the Fire Badger side starts
further back each fight. Does it kill medium mechs? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Melting Point" half=south]
[unit="Melting Point" at=-8,-3 level=1]
[/side]
[side name="Fire Badger" half=north]
[unit="Fire Badger" at=-10.5,5 level=1]
[unit="Fire Badger" at=-5.5,5 level=1]
[/side]
[/board]
```
