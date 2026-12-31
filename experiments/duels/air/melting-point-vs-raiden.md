# Melting Point against Raiden, equal supply

one Melting Point (400 supply) against one Raiden (400 supply), all level 1, with no techs, items,
research or specialists. The Melting Point side stands at the front of its zone; the Raiden side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Melting Point" half=south]
[unit="Melting Point" at=-8,-3 level=1]
[/side]
[side name="Raiden" half=north]
[unit="Raiden" at=-8,5 level=1]
[/side]
[/board]
```
