# Void Eye against Sledgehammer, equal supply

2 Void Eyes (200 supply) against one Sledgehammer (200 supply), all level 1, with no techs, items,
research or specialists. The Void Eye side stands at the front of its zone; the Sledgehammer side starts
further back each fight. Does it kill medium mechs? See [README.md](README.md).

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Void Eye" half=south]
[unit="Void Eye" at=-11,-2 level=1]
[unit="Void Eye" at=-6,-2 level=1]
[/side]
[side name="Sledgehammer" half=north]
[unit="Sledgehammer" at=-7.5,6 level=1]
[/side]
[/board]
```
