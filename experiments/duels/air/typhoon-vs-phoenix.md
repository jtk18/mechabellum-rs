# Typhoon against Phoenix, equal supply

2 Typhoons (600 supply) against 3 Phoenixs (600 supply), all level 1, with no techs, items,
research or specialists. The Typhoon side stands at the front of its zone; the Phoenix side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Typhoon" half=south]
[unit="Typhoon" at=-11,-2 level=1]
[unit="Typhoon" at=-6,-2 level=1]
[/side]
[side name="Phoenix" half=north]
[unit="Phoenix" at=-15,6 level=1]
[unit="Phoenix" at=-10,6 level=1]
[unit="Phoenix" at=-5,6 level=1]
[/side]
[/board]
```
