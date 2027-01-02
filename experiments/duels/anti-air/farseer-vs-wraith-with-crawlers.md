# Farseer against Wraiths with Crawlers

The same with two packs of Crawlers on the ground in front: does it still shoot the air? All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the Wraiths until it's known how many it beats. See [README.md](README.md).

```text
[try techs="" packs=2 step=1 keep=2]
[try techs="Aerial Specialization" packs=2 step=1 keep=2]
[board map="Railway Town" round=2]
[side name="Farseer" half=south]
[unit="Farseer" at=-9.5,-2.5 level=1]
[unit="Farseer" at=-5.5,-2.5 level=1]
[/side]
[side name="Wraith" half=north]
[unit="Crawler" at=-11.5,8 level=1]
[unit="Crawler" at=-5.5,8 level=1]
[unit="Wraith" at=-7.5,14.5 level=1]
[unit="Wraith" at=-13.5,14.5 level=1]
[unit="Wraith" at=-19.5,14.5 level=1]
[unit="Wraith" at=-25.5,14.5 level=1]
[unit="Wraith" at=-7.5,22.5 level=1]
[unit="Wraith" at=-13.5,22.5 level=1]
[/side]
[/board]
```
