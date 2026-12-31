# Scorpion against Tarantula, equal supply

2 Scorpions (600 supply) against 3 Tarantulas (600 supply), all level 1, with no techs, items,
research or specialists. The Scorpion side stands at the front of its zone; the Tarantula side starts
further back each fight. Does it kill medium mechs? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Scorpion" half=south]
[unit="Scorpion" at=-9.5,-2.5 level=1]
[unit="Scorpion" at=-5.5,-2.5 level=1]
[/side]
[side name="Tarantula" half=north]
[unit="Tarantula" at=-12.5,5.5 level=1]
[unit="Tarantula" at=-8.5,5.5 level=1]
[unit="Tarantula" at=-4.5,5.5 level=1]
[/side]
[/board]
```
