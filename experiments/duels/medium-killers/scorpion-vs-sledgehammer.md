# Scorpion against Sledgehammer, equal supply

2 Scorpions (600 supply) against 3 Sledgehammers (600 supply), all level 1, with no techs, items,
research or specialists. The Scorpion side stands at the front of its zone; the Sledgehammer side starts
further back each fight. Does it kill medium mechs? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Scorpion" half=south]
[unit="Scorpion" at=-9.5,-2.5 level=1]
[unit="Scorpion" at=-5.5,-2.5 level=1]
[/side]
[side name="Sledgehammer" half=north]
[unit="Sledgehammer" at=-17.5,6 level=1]
[unit="Sledgehammer" at=-11.5,6 level=1]
[unit="Sledgehammer" at=-5.5,6 level=1]
[/side]
[/board]
```
