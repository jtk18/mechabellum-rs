# Vulcan against Crawlers, equal supply, sides swapped

One Vulcan (400 supply) against 4 Crawler squads (400 supply), all level 1, with no techs,
items, research or specialists. The Vulcan stands at the front of the north zone; the Crawlers
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=south from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Crawler" half=south]
[unit=Crawler at=-16.5,-5 level=1]
[unit=Crawler at=-10.5,-5 level=1]
[unit=Crawler at=-4.5,-5 level=1]
[unit=Crawler at=1.5,-5 level=1]
[/side]
[side name="Vulcan" half=north]
[unit="Vulcan" at=-8,3 level=1]
[/side]
[/board]
```
