# Fortress against Raidens

What do its anti-air techs add? All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the Raidens until it's known how many it beats. See [README.md](README.md).

```text
[try techs="Anti-Air Barrage" packs=2 step=1]
[try techs="Fang Production" packs=2 step=1]
[try techs="Anti-Air Barrage, Fang Production" packs=2 step=1]
[board map="Railway Town" round=2]
[side name="Fortress" half=south]
[unit="Fortress" at=-11,-3 level=1]
[unit="Fortress" at=-6,-3 level=1]
[/side]
[side name="Raiden" half=north]
[unit="Raiden" at=-8,14 level=1]
[unit="Raiden" at=-14,14 level=1]
[unit="Raiden" at=-20,14 level=1]
[unit="Raiden" at=-26,14 level=1]
[unit="Raiden" at=-8,22 level=1]
[unit="Raiden" at=-14,22 level=1]
[/side]
[/board]
```
