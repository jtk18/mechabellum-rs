# Sledgehammer against Crawlers, equal supply

One Sledgehammer (200 supply) against 2 Crawler squads (200 supply), all level 1, with no techs,
items, research or specialists. The Sledgehammer stands at the front of its zone; the Crawlers
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Sledgehammer" half=south]
[unit="Sledgehammer" at=-7.5,-2 level=1]
[/side]
[side name="Crawler" half=north]
[unit=Crawler at=-10.5,6 level=1]
[unit=Crawler at=-5.5,6 level=1]
[/side]
[/board]
```
