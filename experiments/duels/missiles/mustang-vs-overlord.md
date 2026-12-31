# Mustang against Overlords

Does Missile Interceptor pay against Overlords? All level 1. Each [try] line turns its techs on and
faces one more Overlord after each win, up to 5. See [README.md](README.md).

```text
[try techs="" packs=1 step=1]
[try techs="Missile Interceptor" packs=1 step=1]
[try techs="Range Enhancement" packs=1 step=1]
[try techs="Missile Interceptor, Range Enhancement" packs=1 step=1]
[board map="Railway Town" round=2]
[side name="Mustang" half=south]
[unit="Mustang" at=-15.5,-2 level=1]
[unit="Mustang" at=-10.5,-2 level=1]
[unit="Mustang" at=-5.5,-2 level=1]
[/side]
[side name="Overlord" half=north]
[unit="Overlord" at=-10.5,22.5 level=1]
[unit="Overlord" at=-5.5,22.5 level=1]
[unit="Overlord" at=-15.5,22.5 level=1]
[unit="Overlord" at=-20.5,22.5 level=1]
[unit="Overlord" at=-25.5,22.5 level=1]
[/side]
[/board]
```
