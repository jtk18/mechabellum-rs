# Mustang against Stormcallers

Does Missile Interceptor pay against Stormcallers? All level 1. Each [try] line turns its techs on and
faces one more Stormcaller after each win, up to 5. See [README.md](README.md).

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
[side name="Stormcaller" half=north]
[unit="Stormcaller" at=-10.5,14 level=1]
[unit="Stormcaller" at=-5.5,14 level=1]
[unit="Stormcaller" at=-15.5,14 level=1]
[unit="Stormcaller" at=-20.5,14 level=1]
[unit="Stormcaller" at=-25.5,14 level=1]
[/side]
[/board]
```
