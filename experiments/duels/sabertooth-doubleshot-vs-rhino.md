# Sabertooth with Doubleshot against a Rhino

The same duel as [sabertooth-vs-rhino.md](sabertooth-vs-rhino.md), with Doubleshot researched for
the Sabertooth. Does it change the close range the Rhino wins?

```text
[sweep move=north from=5 to=12 step=1 repeats=1]
[board map="Railway Town" round=2]
[side name="Sabertooth" half=south]
[unit=Sabertooth at=-7.5,-2.5 level=2 techs="Doubleshot"]
[/side]
[side name="Rhino" half=north]
[unit=Rhino at=-7.5,2.5 level=2]
[/side]
[/board]
```

**Result on 2.2.1 (2026-12-27).** One fight per distance, all 8 set up as asked: the Sabertooth won
every one, from 5 to 12 squares. Without the tech, on the same version, the Rhino won at 5 to 7.
