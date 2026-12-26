# Fortress against Fangs, equal supply

One Fortress (400 supply) against 4 Fang squads (400 supply), all level 1, with no techs,
items, research or specialists. The Fortress stands at the front of the south zone; the Fangs
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Fortress" half=south]
[unit="Fortress" at=-8,-3 level=1]
[/side]
[side name="Fang" half=north]
[unit=Fang at=-16.5,5 level=1]
[unit=Fang at=-10.5,5 level=1]
[unit=Fang at=-4.5,5 level=1]
[unit=Fang at=1.5,5 level=1]
[/side]
[/board]
```
