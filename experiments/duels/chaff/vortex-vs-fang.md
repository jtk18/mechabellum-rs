# Vortex against Fangs, equal supply

One Vortex (100 supply) against one Fang squad (100 supply), all level 1, with no techs,
items, research or specialists. The Vortex stands at the front of the south zone; the Fangs
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Vortex" half=south]
[unit="Vortex" at=-8,-2 level=1]
[/side]
[side name="Fang" half=north]
[unit=Fang at=-7.5,6 level=1]
[/side]
[/board]
```
