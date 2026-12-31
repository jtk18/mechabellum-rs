# Sandworm with Anti-Aerial against Wasps with Electromagnetic Shot

**Question.** In a brawl (`20261225--67460334`) a Sandworm with Kinetic Core kept surfacing,
burrowing, moving a short way and surfacing again without attacking the Wasps over it. Why?

Set up by hand in Testing Grounds (Railway Town, game 2.2.1, build 2419, 2026-12-25): one level 3
Sandworm with Anti-Aerial and Burrow Maintenance at (0, -26), four level 3 Wasp squads (48
Wasps) at y = 22, x = -10.5, -3.5, 3.5 and 10.5. One fight per set-up, each filmed. The damage
and kills are from the Sandworm's card.

| Kinetic Core | The Wasps' techs | The Sandworm | Damage | Kills |
|---|---|---|---|---|
| on | none | stays up and fights; wins | 44,784 | 48 |
| on | Energy Shield, Range Enhancement, Elite Marksman, Electromagnetic Shot | **the loop**: surfaces and burrows every couple of seconds while creeping to a tower | 3,400 | 1 |
| off | the same four | never attacks; dies quickly | 0 | 0 |
| on | the same without Electromagnetic Shot | stays up and fights; loses | 18,660 | 10 |

The kills and damage of the first fight are the card's totals less the second fight's.

**Reading.** The game says Electromagnetic Shot works by "temporarily disabling the target unit's
Tech", and a Sandworm attacks air only with Anti-Aerial. So each hit leaves it unable to attack
the Wasps, and turning that one tech off brings its attacks back. Kinetic Core (10% more HP for
every 10 m moved) doesn't cause the loop; it keeps the Sandworm alive long enough to show it.
Why it surfaces at all while it can't attack is a guess: perhaps the tech comes back
underground, so it picks a Wasp again and loses the tech on surfacing.

**Board code** for the second fight, the loop. For the others, drop the Wasps' techs (first), the
Kinetic Core (third) or Electromagnetic Shot (fourth). The fights were set up by hand, so this was
written from the set-up above, not run.

```text
[board map="Railway Town" round=2]
[side name="Sandworm" half=south]
[unit=Sandworm at=0,-26 level=3 techs="Anti-Aerial, Burrow Maintenance" items="Kinetic Core"]
[/side]
[side name="Wasp" half=north]
[unit=Wasp at=-10.5,22 level=3 techs="Energy Shield, Range Enhancement, Elite Marksman, Electromagnetic Shot"]
[unit=Wasp at=-3.5,22 level=3 techs="Energy Shield, Range Enhancement, Elite Marksman, Electromagnetic Shot"]
[unit=Wasp at=3.5,22 level=3 techs="Energy Shield, Range Enhancement, Elite Marksman, Electromagnetic Shot"]
[unit=Wasp at=10.5,22 level=3 techs="Energy Shield, Range Enhancement, Elite Marksman, Electromagnetic Shot"]
[/side]
[/board]
```
