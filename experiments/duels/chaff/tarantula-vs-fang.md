# Tarantula against Fangs, equal supply

One Tarantula (200 supply) against 2 Fang squads (200 supply), all level 1, with no techs,
items, research or specialists. The Tarantula stands at the front of its zone; the Fangs
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Tarantula" half=south]
[unit="Tarantula" at=-7.5,-2.5 level=1]
[/side]
[side name="Fang" half=north]
[unit=Fang at=-10.5,6 level=1]
[unit=Fang at=-5.5,6 level=1]
[/side]
[/board]
```
