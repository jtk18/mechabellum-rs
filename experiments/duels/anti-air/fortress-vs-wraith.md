# Fortress against Wraiths

What do its anti-air techs add? All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the Wraiths until it's known how many it beats. See [README.md](README.md).

```text
[try techs="Anti-Air Barrage" packs=3 step=1]
[try techs="Fang Production" packs=3 step=1]
[try techs="Anti-Air Barrage, Fang Production" packs=3 step=1]
[board map="Railway Town" round=2]
[side name="Fortress" half=south]
[unit="Fortress" at=-11,-3 level=1]
[unit="Fortress" at=-6,-3 level=1]
[/side]
[side name="Wraith" half=north]
[unit="Wraith" at=-7.5,14.5 level=1]
[unit="Wraith" at=-13.5,14.5 level=1]
[unit="Wraith" at=-19.5,14.5 level=1]
[unit="Wraith" at=-25.5,14.5 level=1]
[unit="Wraith" at=-7.5,22.5 level=1]
[unit="Wraith" at=-13.5,22.5 level=1]
[unit="Wraith" at=-19.5,22.5 level=1]
[unit="Wraith" at=-25.5,22.5 level=1]
[/side]
[/board]
```
