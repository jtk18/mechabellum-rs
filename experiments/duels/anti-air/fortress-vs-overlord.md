# Fortress against Overlords

What do its anti-air techs add? All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the Overlords until it's known how many it beats. See [README.md](README.md).

```text
[try techs="Anti-Air Barrage" packs=2 step=1]
[try techs="Fang Production" packs=2 step=1]
[try techs="Anti-Air Barrage, Fang Production" packs=2 step=1]
[board map="Railway Town" round=2]
[side name="Fortress" half=south]
[unit="Fortress" at=-11,-3 level=1]
[unit="Fortress" at=-6,-3 level=1]
[/side]
[side name="Overlord" half=north]
[unit="Overlord" at=-7.5,22.5 level=1]
[unit="Overlord" at=-13.5,22.5 level=1]
[unit="Overlord" at=-19.5,22.5 level=1]
[unit="Overlord" at=-25.5,22.5 level=1]
[unit="Overlord" at=-7.5,28.5 level=1]
[unit="Overlord" at=-13.5,28.5 level=1]
[/side]
[/board]
```
