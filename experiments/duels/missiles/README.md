# Missiles against anti-missile

Does the Mustang's Missile Interceptor pay against units that fire missiles, and does the Missile
Interceptor device? Each set of techs faces one enemy, then two, and so on until it loses. The
controls: no techs, Range Enhancement instead, and Scorpions, to see whether the tech does anything
against shells. The Sledgehammer files are the same fight with and without the device.

Scope: level 1, no items, research or specialists, Railway Town, Testing Grounds, one fight per
cell. The first-named side is always the south half; no swapped controls. Each fight is in the
next round of its session, so distance and round change together. Prices are from `list_price` in
`game_data.rs`, measured on 2.0 matches.

## Results

<!-- results: summarize.mjs -->
48 fights set up as asked, game build 2422, 2026-12-31 to 2027-01-01.

### [Mustang against Farseers](mustang-vs-farseer.md)

Does Missile Interceptor pay against Farseers? 2 Mustangs in each fight.

| Techs | Beat | Not beaten | Reactor HP lost to those |
|---|---|---|---|
| none | 1 | 2 | 500 |
| Missile Interceptor | 1 | 2 | 500 |
| Range Enhancement | 1 | 2 | 500 |
| Missile Interceptor, Range Enhancement | 2 | 3 | 750 |

### [Mustang against Overlords](mustang-vs-overlord.md)

Does Missile Interceptor pay against Overlords? 3 Mustangs in each fight.

| Techs | Beat | Not beaten | Reactor HP lost to those |
|---|---|---|---|
| none | 2 | 2 | 400 |
| Missile Interceptor | 2 | 3 | 1200 |
| Range Enhancement | 2 | 3 | 1200 |
| Missile Interceptor, Range Enhancement | 2 | 3 | 1200 |

### [Mustang against Scorpions](mustang-vs-scorpion.md)

Does Missile Interceptor pay against Scorpions? 2 Mustangs in each fight.

| Techs | Beat | Not beaten | Reactor HP lost to those |
|---|---|---|---|
| none | none | 1 | 250 |
| Missile Interceptor | 1 | 2 | 500 |
| Range Enhancement | 1 | 2 | 500 |
| Missile Interceptor, Range Enhancement | 1 | 2 | 500 |

### [Mustang against Stormcallers](mustang-vs-stormcaller.md)

Does Missile Interceptor pay against Stormcallers? 2 Mustangs in each fight.

| Techs | Beat | Not beaten | Reactor HP lost to those |
|---|---|---|---|
| none | 3 | 4 | 400 |
| Missile Interceptor | 3 | 4 | 650 |
| Range Enhancement | 2 | 3 | 400 |
| Missile Interceptor, Range Enhancement | 3 | 4 | 400 |

### [Sledgehammer against Stormcallers](sledgehammer-device-vs-stormcaller.md)

With a Missile Interceptor device beside it. 1 Sledgehammer in each fight.

| Techs | Beat | Not beaten | Reactor HP lost to those |
|---|---|---|---|
| none | 1 | 2 | 250 |

### [Sledgehammer against Stormcallers](sledgehammer-vs-stormcaller.md)

The control for the interceptor device: none here. 1 Sledgehammer in each fight.

| Techs | Beat | Not beaten | Reactor HP lost to those |
|---|---|---|---|
| none | 1 | 2 | 350 |
<!-- end of results -->

With Missile Interceptor, Mustangs beat up to 3 Stormcallers, 1 Farseer or 2 Overlords and kept more
of their own; no techs won against as many, losing more. Against 2 Farseers only both techs
together won. The Scorpion control doesn't settle whether it stops shells: Range Enhancement did as
much. 3 Mustangs without techs against 2 Overlords went both ways in two fights. The device's gain (the Sledgehammer
kept 60% against one Stormcaller, not 40%) is one fight each.
