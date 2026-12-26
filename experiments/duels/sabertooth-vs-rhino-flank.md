# Sabertooth against a Rhino from a flank

The same duel as [sabertooth-vs-rhino.md](sabertooth-vs-rhino.md), started closer than the
main zones allow. From round 3 the north's flank column on the left edge reaches into the
south's half, so the Rhino can stand there beside the Sabertooth. The Sabertooth starts level
with it at its zone's left edge, 4 squares away center to center (a square between their
edges), and moves a square further across the board each fight, out to 20. Both are level 2,
with no techs, items, research or specialists. See [docs/duels.md](../../docs/duels.md), under
Flanks.

**Question.** Does the Rhino still win this close, and from how far across does the Sabertooth
win? Along the board (that file), the Rhino won at 5 and 6 squares and the Sabertooth from 9.
Here the two meet side on rather than head on, so the change may come at another distance.

**Result on 2.2.1 (2026-12-26).** One fight per distance, 17 fights in rounds 3 to 17 of one
session and 3 to 4 of a second. The Sabertooth won all 16 from 4 to 19 squares; the Rhino won at 20.
Each winner's result matches the 200 HP the other side lost. Both units stood where asked in every
fight, read from the replays. Head on, on the same version, the Rhino won at 5 to 7 squares, so
coming from the flank it loses the close range it wins along the board.

Repeats in fresh sessions: at 19 the Sabertooth won again (round 3); at 20 it was a draw in round 3
and the Rhino won in round 4, the round it had won in before. So 20 is about where the Sabertooth
stops winning, and nothing past it was fought.

The results file from that run says "no units were recorded" for the Rhino and gives no winner:
the reader then took a side's half from where its units stood, and a lone unit in a flank column
stands in the other half. The replays were reread after the fix. Ten earlier fights, in
`results/invalid-flank`, don't count: the Rhino never left its spawn pad.

```text
[sweep move=south way=across from=4 to=20 step=1 repeats=1]
[board map="Railway Town" round=3]
[side name="Sabertooth" half=south]
[unit=Sabertooth at=-27.5,-8.5 level=2]
[/side]
[side name="Rhino" half=north]
[unit=Rhino at=-31.5,-8.5 level=2]
[/side]
[/board]
```
