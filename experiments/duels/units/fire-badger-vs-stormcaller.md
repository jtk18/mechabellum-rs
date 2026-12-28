# Fire Badger against Stormcaller, equal supply

One Fire Badger against one Stormcaller (200 supply a side), all level 1, with no techs, items,
research or specialists. The Fire Badger side stands at the front of its zone; the Stormcaller side starts
further back each fight. See [README.md](README.md) for the set and its scope.

```text
[sweep move=north from=8 to=24 step=8 repeats=1]
[board map="Railway Town" round=2]
[side name="Fire Badger" half=south]
[unit="Fire Badger" at=-7.5,-2 level=1]
[/side]
[side name="Stormcaller" half=north]
[unit="Stormcaller" at=-7.5,6 level=1]
[/side]
[/board]
```
