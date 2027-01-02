# Void Eye against Phoenixs with Crawlers

The same with two packs of Crawlers on the ground in front: does it still shoot the air? All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the Phoenixs until it's known how many it beats. See [README.md](README.md).

```text
[try techs="Aerial Mode" packs=2 step=1 keep=2]
[try techs="Aerial Mode, Range Enhancement" packs=2 step=1 keep=2]
[board map="Railway Town" round=2]
[side name="Void Eye" half=south]
[unit="Void Eye" at=-16,-2 level=1]
[unit="Void Eye" at=-11,-2 level=1]
[unit="Void Eye" at=-6,-2 level=1]
[unit="Void Eye" at=-1,-2 level=1]
[/side]
[side name="Phoenix" half=north]
[unit="Crawler" at=-11.5,8 level=1]
[unit="Crawler" at=-5.5,8 level=1]
[unit="Phoenix" at=-8,14 level=1]
[unit="Phoenix" at=-14,14 level=1]
[unit="Phoenix" at=-20,14 level=1]
[unit="Phoenix" at=-26,14 level=1]
[unit="Phoenix" at=-8,22 level=1]
[unit="Phoenix" at=-14,22 level=1]
[/side]
[/board]
```
