# Wasp against Fangs, equal supply

One Wasp (200 supply) against 2 Fang squads (200 supply), all level 1, with no techs,
items, research or specialists. The Wasp stands at the front of the south zone; the Fangs
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Wasp" half=south]
[unit="Wasp" at=-7.5,-2 level=1]
[/side]
[side name="Fang" half=north]
[unit=Fang at=-10.5,6 level=1]
[unit=Fang at=-5.5,6 level=1]
[/side]
[/board]
```
