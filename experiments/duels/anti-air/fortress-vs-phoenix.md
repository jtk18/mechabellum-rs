# Fortress against Phoenixs

What do its anti-air techs add? All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the Phoenixs until it's known how many it beats. See [README.md](README.md).

```text
[try techs="Anti-Air Barrage" packs=4 step=1]
[try techs="Fang Production" packs=4 step=1]
[try techs="Anti-Air Barrage, Fang Production" packs=4 step=1]
[board map="Railway Town" round=2]
[side name="Fortress" half=south]
[unit="Fortress" at=-11,-3 level=1]
[unit="Fortress" at=-6,-3 level=1]
[/side]
[side name="Phoenix" half=north]
[unit="Phoenix" at=-8,14 level=1]
[unit="Phoenix" at=-14,14 level=1]
[unit="Phoenix" at=-20,14 level=1]
[unit="Phoenix" at=-26,14 level=1]
[unit="Phoenix" at=-8,22 level=1]
[unit="Phoenix" at=-14,22 level=1]
[unit="Phoenix" at=-20,22 level=1]
[unit="Phoenix" at=-26,22 level=1]
[/side]
[/board]
```
