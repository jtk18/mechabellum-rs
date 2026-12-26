# Vulcan against Fangs, equal supply, sides swapped

One Vulcan (400 supply) against 4 Fang squads (400 supply), all level 1, with no techs,
items, research or specialists. The Vulcan stands at the front of the north zone; the Fangs
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=south from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Fang" half=south]
[unit=Fang at=-16.5,-5 level=1]
[unit=Fang at=-10.5,-5 level=1]
[unit=Fang at=-4.5,-5 level=1]
[unit=Fang at=1.5,-5 level=1]
[/side]
[side name="Vulcan" half=north]
[unit="Vulcan" at=-8,3 level=1]
[/side]
[/board]
```
