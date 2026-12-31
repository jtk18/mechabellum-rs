# Mustang against Overlord, equal supply

5 Mustangs (1000 supply) against 2 Overlords (1000 supply), all level 1, with no techs, items,
research or specialists. The Mustang side stands at the front of its zone; the Overlord side starts
further back each fight. Does it shoot down air? See [README.md](README.md).

```text
[sweep move=north from=8.5 to=24.5 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Mustang" half=south]
[unit="Mustang" at=-25.5,-2 level=1]
[unit="Mustang" at=-20.5,-2 level=1]
[unit="Mustang" at=-15.5,-2 level=1]
[unit="Mustang" at=-10.5,-2 level=1]
[unit="Mustang" at=-5.5,-2 level=1]
[/side]
[side name="Overlord" half=north]
[unit="Overlord" at=-10.5,6.5 level=1]
[unit="Overlord" at=-5.5,6.5 level=1]
[/side]
[/board]
```
