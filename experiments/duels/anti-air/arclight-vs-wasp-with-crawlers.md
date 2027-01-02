# Arclight against Wasps with Crawlers

The same with two packs of Crawlers on the ground in front: does it still shoot the air? All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the Wasps until it's known how many it beats. See [README.md](README.md).

```text
[try techs="Anti-Aircraft Ammunition" packs=2 step=1 keep=2]
[try techs="Anti-Aircraft Ammunition, Range Enhancement" packs=2 step=1 keep=2]
[board map="Railway Town" round=2]
[side name="Arclight" half=south]
[unit="Arclight" at=-13,-2 level=1]
[unit="Arclight" at=-10,-2 level=1]
[unit="Arclight" at=-7,-2 level=1]
[unit="Arclight" at=-4,-2 level=1]
[/side]
[side name="Wasp" half=north]
[unit="Crawler" at=-11.5,8 level=1]
[unit="Crawler" at=-5.5,8 level=1]
[unit="Wasp" at=-7.5,14 level=1]
[unit="Wasp" at=-13.5,14 level=1]
[unit="Wasp" at=-19.5,14 level=1]
[unit="Wasp" at=-25.5,14 level=1]
[unit="Wasp" at=-7.5,22 level=1]
[unit="Wasp" at=-13.5,22 level=1]
[/side]
[/board]
```
