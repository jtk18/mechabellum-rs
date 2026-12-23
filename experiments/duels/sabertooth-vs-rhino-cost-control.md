# Sabertooth against a Rhino with Cost Control

**Question.** A level 2 Sabertooth meets a level 2 Rhino whose side has Cost Control
Specialist, which lowers every unit's attack and HP. In a ranked match the Rhino won from
about 10 squares away. How far back must the Rhino start for the Sabertooth to win?

**Method.** The Rhino moves back a square at a time, from 5 squares apart (center to center,
the closest two sides can start across the middle) to 21, on the same lane as the Sabertooth.
See [docs/duels.md](../../docs/duels.md).

**Controls.**

- [sabertooth-vs-rhino.md](sabertooth-vs-rhino.md): the same sweep with no specialist, to show
  what Cost Control changes.
- [sabertooth-vs-rhino-cost-control-swapped.md](sabertooth-vs-rhino-cost-control-swapped.md):
  the halves swapped, to show the half doesn't matter.
- Repeat the distances either side of the change with `--repeats 3`.

**Waiting on.** Setting specialists in Testing Grounds; until then `grounds sweep --plan`
lists the distances but the fights can't run. Cost Control's percentages show in its in-game
tooltip; note them here with the game version when the sweep is run.

```text
[sweep move=north from=5 to=21 step=1 repeats=1]
[board map="Railway Town" round=2]
[side name="Sabertooth" half=south]
[unit=Sabertooth at=-7.5,-2.5 level=2]
[/side]
[side name="Rhino" half=north specialists="Cost Control Specialist"]
[unit=Rhino at=-7.5,2.5 level=2]
[/side]
[/board]
```
