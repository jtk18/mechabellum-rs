# Mustang against Scorpions

Does Missile Interceptor pay against Scorpions? All level 1. Each [try] line turns its techs on and
faces one more Scorpion after each win, up to 5. See [README.md](README.md).

```text
[try techs="" packs=1 step=1]
[try techs="Missile Interceptor" packs=1 step=1]
[try techs="Range Enhancement" packs=1 step=1]
[try techs="Missile Interceptor, Range Enhancement" packs=1 step=1]
[board map="Railway Town" round=2]
[side name="Mustang" half=south]
[unit="Mustang" at=-10.5,-2 level=1]
[unit="Mustang" at=-5.5,-2 level=1]
[/side]
[side name="Scorpion" half=north]
[unit="Scorpion" at=-8.5,14.5 level=1]
[unit="Scorpion" at=-4.5,14.5 level=1]
[unit="Scorpion" at=-12.5,14.5 level=1]
[unit="Scorpion" at=-16.5,14.5 level=1]
[unit="Scorpion" at=-20.5,14.5 level=1]
[/side]
[/board]
```
