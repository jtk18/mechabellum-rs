# Sabertooth against Wraiths

What do its anti-air techs add? All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the Wraiths until it's known how many it beats. See [README.md](README.md).

```text
[try techs="Anti-Air Missile" packs=1 step=1]
[try techs="Anti-Air Missile, Range Enhancement" packs=1 step=1]
[board map="Railway Town" round=2]
[side name="Sabertooth" half=south]
[unit="Sabertooth" at=-9.5,-2.5 level=1]
[unit="Sabertooth" at=-5.5,-2.5 level=1]
[/side]
[side name="Wraith" half=north]
[unit="Wraith" at=-7.5,14.5 level=1]
[unit="Wraith" at=-13.5,14.5 level=1]
[unit="Wraith" at=-19.5,14.5 level=1]
[/side]
[/board]
```
