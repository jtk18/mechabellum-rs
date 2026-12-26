# Typhoon against Fangs, equal supply

One Typhoon (300 supply) against 3 Fang squads (300 supply), all level 1, with no techs,
items, research or specialists. The Typhoon stands at the front of its zone; the Fangs
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Typhoon" half=south]
[unit="Typhoon" at=-8,-2 level=1]
[/side]
[side name="Fang" half=north]
[unit=Fang at=-13.5,6 level=1]
[unit=Fang at=-7.5,6 level=1]
[unit=Fang at=-1.5,6 level=1]
[/side]
[/board]
```
