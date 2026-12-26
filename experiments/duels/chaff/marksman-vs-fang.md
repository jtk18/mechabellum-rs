# Marksman against Fangs, equal supply

One Marksman (100 supply) against one Fang squad (100 supply), all level 1, with no techs,
items, research or specialists. The Marksman stands at the front of the south zone; the Fangs
start further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Marksman" half=south]
[unit="Marksman" at=-8,-2 level=1]
[/side]
[side name="Fang" half=north]
[unit=Fang at=-7.5,6 level=1]
[/side]
[/board]
```
