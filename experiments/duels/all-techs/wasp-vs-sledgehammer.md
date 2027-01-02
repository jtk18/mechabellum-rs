# Wasp against Sledgehammers

Which of its techs help against medium mechs? All level 1. Each [try] line starts at about equal supply and
faces more or fewer of the Sledgehammers until it's known how many it beats. See [README.md](README.md).

```text
[try techs="" packs=2 step=1]
[try techs="Energy Shield" packs=2 step=1]
[try techs="Range Enhancement" packs=2 step=1]
[try techs="Jump Drive" packs=2 step=1]
[try techs="Ground Specialization" packs=2 step=1]
[try techs="Elite Marksman" packs=2 step=1]
[try techs="Ignite" packs=2 step=1]
[try techs="Electromagnetic Shot" packs=2 step=1]
[try techs="High-Explosive Ammo" packs=2 step=1]
[try techs="Armor-Piercing Bullets" packs=2 step=1]
[try techs="Aerial Specialization" packs=2 step=1]
[board map="Railway Town" round=2]
[side name="Wasp" half=south]
[unit="Wasp" at=-11.5,-2 level=1]
[unit="Wasp" at=-5.5,-2 level=1]
[/side]
[side name="Sledgehammer" half=north]
[unit="Sledgehammer" at=-7.5,14 level=1]
[unit="Sledgehammer" at=-13.5,14 level=1]
[unit="Sledgehammer" at=-19.5,14 level=1]
[unit="Sledgehammer" at=-25.5,14 level=1]
[unit="Sledgehammer" at=-7.5,22 level=1]
[unit="Sledgehammer" at=-13.5,22 level=1]
[/side]
[/board]
```
