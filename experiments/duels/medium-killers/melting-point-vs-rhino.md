# Melting Point against Rhino, equal supply

one Melting Point (400 supply) against 2 Rhinos (400 supply), all level 1, with no techs, items,
research or specialists. The Melting Point side stands at the front of its zone; the Rhino side starts
further back each fight. Does it kill medium mechs? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Melting Point" half=south]
[unit="Melting Point" at=-8,-3 level=1]
[/side]
[side name="Rhino" half=north]
[unit="Rhino" at=-9.5,5.5 level=1]
[unit="Rhino" at=-5.5,5.5 level=1]
[/side]
[/board]
```
