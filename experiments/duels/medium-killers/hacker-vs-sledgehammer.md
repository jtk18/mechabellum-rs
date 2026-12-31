# Hacker against Sledgehammer, equal supply

one Hacker (200 supply) against one Sledgehammer (200 supply), all level 1, with no techs, items,
research or specialists. The Hacker side stands at the front of its zone; the Sledgehammer side starts
further back each fight. Does it kill medium mechs? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Hacker" half=south]
[unit="Hacker" at=-7.5,-2.5 level=1]
[/side]
[side name="Sledgehammer" half=north]
[unit="Sledgehammer" at=-7.5,6 level=1]
[/side]
[/board]
```
