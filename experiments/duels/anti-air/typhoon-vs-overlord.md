# Typhoon against Overlords

What do its anti-air techs add? All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the Overlords until it's known how many it beats. See [README.md](README.md).

```text
[try techs="" packs=1 step=1]
[try techs="Air Defense Mark" packs=1 step=1]
[try techs="Range Enhancement" packs=1 step=1]
[try techs="Air Defense Mark, Range Enhancement" packs=1 step=1]
[board map="Railway Town" round=2]
[side name="Typhoon" half=south]
[unit="Typhoon" at=-11,-2 level=1]
[unit="Typhoon" at=-6,-2 level=1]
[/side]
[side name="Overlord" half=north]
[unit="Overlord" at=-7.5,22.5 level=1]
[unit="Overlord" at=-13.5,22.5 level=1]
[unit="Overlord" at=-19.5,22.5 level=1]
[/side]
[/board]
```
