# Marksman against Sledgehammer, equal supply

2 Marksmans (200 supply) against one Sledgehammer (200 supply), all level 1, with no techs, items,
research or specialists. The Marksman side stands at the front of its zone; the Sledgehammer side starts
further back each fight. Does it kill medium mechs? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Marksman" half=south]
[unit="Marksman" at=-10,-2 level=1]
[unit="Marksman" at=-7,-2 level=1]
[/side]
[side name="Sledgehammer" half=north]
[unit="Sledgehammer" at=-7.5,6 level=1]
[/side]
[/board]
```
