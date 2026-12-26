# Arclight against Crawlers, equal supply, sides swapped

One Arclight (100 supply) against one Crawler squad (100 supply), all level 1, with no techs,
items, research or specialists. The Arclight stands at the front of the north zone; the Crawlers
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=south from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Crawler" half=south]
[unit=Crawler at=-7.5,-6 level=1]
[/side]
[side name="Arclight" half=north]
[unit="Arclight" at=-8,2 level=1]
[/side]
[/board]
```
