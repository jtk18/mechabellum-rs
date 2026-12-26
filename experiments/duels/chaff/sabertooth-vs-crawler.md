# Sabertooth against Crawlers, equal supply

One Sabertooth (200 supply) against 2 Crawler squads (200 supply), all level 1, with no techs,
items, research or specialists. The Sabertooth stands at the front of the south zone; the Crawlers
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Sabertooth" half=south]
[unit="Sabertooth" at=-7.5,-2.5 level=1]
[/side]
[side name="Crawler" half=north]
[unit=Crawler at=-10.5,6 level=1]
[unit=Crawler at=-5.5,6 level=1]
[/side]
[/board]
```
