# Work list

Last updated 2026-09-30. Newest decisions are in `ORIENTATION.md` at the scratchpad root.

## Overnight loop (autonomous)

Rules for each pass: take the top unfinished item, keep the game's Replay folder read-only,
run `cargo test --workspace` and `npm run build` (apps/desktop) before committing, commit and
push each finished item, tick it here, and note surprises in ORIENTATION.md. Nothing is sent
to outside servers; sync tests use a local server on 127.0.0.1.

0. ~~Hidden window goes stale; 10 uncounted matches~~ Done: the page refreshes when shown, and the
   status line says how many matches ended before the first fight (no result to count).
   Tonight's ratings from `Player.log` are all in `player_ratings`.
Then items 1, 2, 4, 5, 6, 7, 8, 9, 11, 13, 14 (single instance, autostart), 24, 21, 12.

Needs the user (skip overnight): 15 (Mac/Linux machines), 16 (the Ubuntu server), 17 (Steam
Web API key), 22 (drives the live game), 23 done.

## In progress: sharing matches (trust phase 1)

Done: server side (validation, key binding to one account, name hiding, `/missing`, ratings,
purge), MMR capture from `Player.log`, and the desktop sync worker (`sync.rs`, off by default).

1. ~~Sync settings UI~~ Done: a Sharing tab with server, key, on/off, progress, refused
   matches with reasons, and "Share now" (which also retries refused matches).
2. ~~End-to-end test of sync~~ Done against a local server: 1,018 of 1,025 own matches shared,
   the 7 refused are offline bot games; names hidden; ratings attached; nothing resent after a
   restart. Found and fixed on the way: the XP table (see ORIENTATION) rejected tonight's
   Centurion games, and tournament replays you watched were offered (now skipped). The
   second-key name fill is covered by `test_shared_uploads`, not re-run end to end.
3. ~~Check tonight's games~~ Done.
4. ~~Show MMR~~ Done: badges in the match list, and in the board title.

## Stats

5. ~~Win rate by opponent MMR band~~ Done: a Stats panel, opponent minus your MMR in five bands (1v1).
6. ~~Group builds~~ Done: the heatmap groups by month (default) or build. Replays carry no season, and published season dates are incomplete, so seasons are left out for now. Offline games now get their date from the battle ID.
7. ~~Tech icons by (unit, tech ID)~~ Done: `player_techs.tech_id`; 257 of 264 rows resolve by ID, the rest by name. The same name can
   have different icons per unit.
8. ~~Remaining art~~ Done: Star Expedition cards (`TD_*`), "Mass-produced" cards (item art
   `E_*_S2`), and 73 of 79 equipment icons (`E_*`, on the board's unit card and card rows). Still
   unknown: card ID 40001 (no name in the game's tables).
9. ~~Verify `towerStrengthenLevels` order~~ Done 2026-10-02 in Testing Grounds: upgrading only the
   Research Center recorded `PAD_StrengthenTower` with `Index` 1 and levels `[0, 1]`. So index 0 is
   the Command Center and index 1 the Research Center, as assumed.

## Board

10. ~~Command Center and Research Center positions~~ Done: the same on every 2.0 map, mirrored
    (centers at x = +-14, y = -17 in a side's own frame, each exactly 2x2; no unit covers them in
    2,821 replay boards on 5 maps). `TOWER_X`/`TOWER_Y` in board.rs; Testing Grounds agrees (T3).
11. **Verify inferred footprints** against the game and correct `game_data.rs`. 2026-09-30: five
    corrected from 2,821 replay boards (`check-board`); every footprint now fits the corpus. Still
    unconfirmed in game: exact sizes below the zone-edge bounds (e.g. Stormcaller and Wasp 3x2). 2026-10-01: Crawler is 5x2 (row spacing in replays, and Testing Grounds).
    2026-10-02: Stormcaller and Wasp are 5x2 and Phantom Ray 5x2 (was 2x2): row spacing in replays,
    the half-square grid (odd widths center on half squares; every unit in 2,821 boards follows
    it), and Testing Grounds refusals. A sweep of every unit's closest same-type pairs fits the
    table now; `check-board` flags units off the grid.
25. ~~Battle stats~~ Done 2026-10-01: the match list shows each player's starter pack (unit
    icons and counts) beside a Won/Lost tag; the board marks units new this round with a green
    border and the unit with the most XP each fight with a star (per side), with a legend.
    Per-unit damage isn't in replays, so it isn't shown. Stored packs need schema 9 (auto reindex).
26. ~~Whole-match stats and match cards~~ Done 2026-10-27 (schema 10, auto reindex):
    `mechabellum::PlayerGame` per player (army size, levels and level-ups, units added and sold,
    every unit type fielded, every fight's result and HP), a deployment class per player per
    fight (`classify`; see the README), `/api/cards` and the `/matches` page (both armies on the
    board per fight, a fight tape, a tale of the tape, units used), and whole-match panels on
    `/stats` (`/api/stats/games`). The class thresholds (3 squares, 5 in front of the towers,
    40%, three quarters) are first guesses measured on 13 replays from this Mac; re-check them on
    the full 2.0 corpus.
    The desktop app shows the same (2026-10-27): the Stats view's whole-match panels (with its
    Me / My opponents / Everyone view), each player's most used deployment in the match list, and
    in the match view each side's class per round, band lines on the board, and a whole-match
    strip under it (a fight tape that picks the round, the tale of the tape, units used).
    A match is classed by round 1's layout, not the last round's (J, 2026-10-27; schema 11). The
    headline everywhere, the stats, and the match-against-match grid use round 1; cards and the
    desktop match view open on round 1. The per-fight classes stay on the fight tape and the round
    bar.
    Three bands since schema 16: aggressive (front edge within 5 squares of the zone's front
    edge), midboard (back to the towers' centers) and backboard. A symmetric midboard army is
    Standard and a one-sided one Asym mid aggro; aggressive splits into sym and asym. J's
    example, the opponent's round 1 on Forest Eye (`20261027--67342143`), is Asym mid aggro.
    Backboard isn't split until J rules on it. Two one-sided 1v1 armies meet in an asym headbutt
    or an asym crossfire (opposite lanes).
    Also fixed: the Settings view showed under every other view (`.sharing-view` set `display`,
    which beat `hidden`).
    Found on the way: version 2340 writes `preRoundFightResult` as "Win" for both players every
    round, so schema 9 stored both players of a 2340 match as winners. 2340 adds
    `roundFightResult`, every fight's result with the last fight included, which also settles who
    won the deciding fight for 2340 on. Fixture: `battle_record_2340.xml` (opponent's name removed).

## Platform and distribution

12. ~~Art extraction without .NET~~ Done: the `unity-bundle-assets` crate (pure Rust, its own repo,
    jtk18/unity-bundle-assets, developed as `unity-sprites`) reads Sprite/Texture2D/SpriteAtlas with hard-coded 2022.3 layouts and
    decodes DXT1/DXT5/RGBA. Nothing is downloaded or run. Checked on macOS: 422 sprites, 37 units,
    765 techs, 218 specialists. Not yet compared pixel-for-pixel against an AssetStudio
    extraction.
13. **CI:** a GitHub Actions matrix (Windows, macOS, Ubuntu) to build and test the workspace and
    the Tauri app.
14. ~~Start on login, single instance~~ Done (Settings tab; a second launch focuses the first).
    Installers: `npx tauri build` makes an MSI and a setup.exe on Windows (verified); the
    Release workflow builds all three platforms into a draft GitHub release on a `v*` tag.
    Still to do: code signing (Windows SmartScreen, macOS notarization) and an updater.
15. **Verify macOS and Linux (Proton and native)** replay and log folder detection with real
    installs.
16. **Verify the Docker build** on the Ubuntu server.

## Server and website (trust phases 2 and 3; see docs/upload-trust.md)

17. ~~Steam sign-in~~ Done 2026-10-29: `/auth/steam` on a public server (`--public-url`), checked
    with Steam, optional age and playtime checks (`--steam-api-key-file`), keys per device for
    each member's account, and "Sign in with Steam" in the desktop app's Sharing settings. Live
    use needs outbound network for the server and a Steam Web API key (README).
    Open from the sign-in red team (2026-10-29), needed before a community server takes
    sign-ins: (a) about 2,000 anonymous `GET /auth/steam` fill the pending-login cap and refuse
    every new sign-in for 10 minutes; carry the login in a signed, expiring token (return
    address and cookie) instead of a server-side map, one attempt per token. (b) Junk assertions
    each cost a `check_authentication` call to Steam, holding one of four slots; add a global
    budget and a per-source one keyed by a header the operator trusts (`X-Real-IP` behind uredo,
    whose proxy overwrites it).
18. ~~Corroboration~~ Done on the server: each shared copy is fingerprinted from what the game
    recorded (every round's armies, HP, results; no names), `corroborated_only` in the stats
    filter, and `mechabellum-server disputes`. Not yet checked: that two real players' copies
    of one match fingerprint identically (needs both copies; watch `disputes` once people share).
19. ~~Per-uploader caps, median of means, outlier review~~ Done: `crates/server/src/aggregate.rs`,
    `/api/stats/robust`, and `mechabellum-server outliers`. The website should show these rather
    than the plain rates once there are many uploaders.
20. **Public website.** Done: a stats page served at `/` (crates/server/web/index.html)
    showing robust unit and specialist win rates, patch and mode filters, a "both players
    shared" switch, and a month heatmap; `/api/facets` names no players. Still to do: per-player
    pages for players who share (pseudonymous otherwise), and caching once traffic grows.

## Tester track

21. ~~Read unlocked techs~~ Done: `mechabellum::profile` reads GameData.grdb; the Loadout tab shows
    each unit's unlocked techs with your games and win rate with each.
22. **Automate Testing Grounds** from board code. `grounds place` now sets up both sides on Railway Town, verified against the saved replay (docs/testing-grounds.md). Earlier: the board code format
    (docs/board-code.md; `mechabellum::board`), "Copy board code" on the match board, and
    `replay-parse board` / `check-board`. Next: map board squares to screen positions in Testing
    Grounds, then place units, set levels and techs (needs the game running).

### Overnight Testing Grounds plan (2026-09-28, /loop)

Rules: Solo, Testing Grounds only (never Multiplayer or Play); never type in chat; delete the
practice replays each run creates (names contain `__` and `VS[Bot]`, made during the run).
Commit each step once it's verified.

- [x] T1. `grounds verify code.txt`: place, Start, save the replay, diff the round against the
      code (positions within the snap, level, rotation, techs). `grounds clear` and
      `grounds enter [--map NAME]` to make runs repeatable from the main menu or the lobby.
- [x] T2. `grounds calibrate --map NAME`: drop units at known screen points on both halves, save,
      fit the projection, and write per-map calibration (a data file, not constants).
      Done: all five maps pass verify (Railway Town, Forest Eye, Training Base measured; Dusk
      and Night share Railway Town's). Forest Eye's camera faces the other way, so each map
      needs its own. The tool relaunches the game after a crash and tidies its own replays.
- [x] T3. Tower anchors: record Command Center and Research Center positions per map;
      `from=command-center` / `from=research-center`.
- [x] T4. Items: the tools' Equipment tab grants any item into your inventory; click it there,
      then a unit (see docs/testing-grounds.md). All 79 catalog cells map to confirmed item IDs
      (crates/grounds/src/equipment.rs, checked with `grounds items-check`). Codes name items,
      adding `#ID` where a name is shared; `place` equips them and reports ones a unit can't
      wear. Verified 2026-09-29: Heavy Armor #13030013, Laser Sights #13030012, and Deployment
      Module on both halves matched the replay.
- [ ] T5. Replay real rounds from the user's replays and compare the outcome. `grounds replay
      FILE --round N` is written: it leaves out techs not in the Testing Grounds loadout, units
      it can't place, and items, then compares each half's result and HP lost. Runs end to end
      on Railway Town (see docs/testing-grounds.md). Open: Testing Grounds refuses drops right
      beside the towers that ranked games allow, so tight formations there get nudged and the
      outcome can differ. Forest Eye round 2: all 14 units away from the towers landed
      exactly; all 6 beside them were nudged. Replays don't record tower positions.
      2026-09-29, with items and buildings placed too: Forest Eye round 2 now fights out the
      same as the real round (both walls built; only the 5 tower-side units differ).
      2026-09-29, advancing to the code's round (cb7b2b9): a round-2 test board matched
      exactly, front line and turned units included.
      2026-09-29 afternoon (game version 2326): the front edge is 2 squares from the middle,
      not 1, so front units (and the ones packed behind them) move back a square; the camera
      drifts about a square with fights and side switches, so each half is lined up with its
      view from just after clearing; the check now allows half a square, not one (which hid
      the drift). The 5-round batch: all 5 re-fights came out as the real rounds did.
      Still open:
      - Units about 2 squares in front of the Research Center land 1 square farther forward.
        The ground is free (ranked allows it, and so does Testing Grounds by hand), but from
        the tool's camera the tower's model covers that square, so the click hits the tower.
        Panning and zooming keep the camera's angle, so neither helps; turning the camera
        would, with its own calibration. Everywhere else by the towers lands exactly
        (2026-09-30, version 2328).
        2026-10-01: the tool now looks straight down (hold R), with calibrations measured from
        drawn tiles (Night within 9 px). Sides and backs of both towers land flush; the square
        flush in front of the Command Center (and, on the north half, both towers' fronts and
        the Command Center's sides) still can't be clicked: the tower takes the click even
        mid-screen, so those units land a square off. Not solved; ideas: the Forced Move tool,
        or a drag that ends there instead of a click.
      - Testing Grounds' zone is a square smaller at the sides too (x = +-29); `place` moves
        units in, verified 2026-10-01.
      - ~~Straight-down calibrations for the other maps~~ Done 2026-10-01: all five maps, two
        passes each (fits within 7 to 13 px). A test board of anchors, names, and rows
        (tower faces, a row on the back edge, a turned Fang on the right edge, Hounds stacked
        forward, Marksmen in a gapped row) placed everything exactly on all of them except
        units flush against a tower: sides land on some maps and not others (Night and
        Training Base mostly yes, Forest Eye no), so a tower's click area reaches past its
        sides too, about as far as its 2x2 footprint plus a square. Those land 3 squares
        sideways (the nudge list). A Tarantula behind the Research Center was once moved by a
        later unit's retries (Dusk, Training Base): the Arclight's click beside it hit the
        Tarantula's model, picked it up, and the first nudge put it down there (11.5,-15.5).
        2026-10-02: `place` now sets each side's big models (3x3 and up) down last, so no
        click can land on one. Not yet re-run on Dusk and Training Base.
        2026-10-02: `place` reported units still on the spawn pad as placed (the landing check
        trusted green near the target, which is always there beside a tower). Fixed (44630e4):
        the pad must read empty. Earlier flush-board scores were too high. The spots flush
        against a tower's side are refused even alone; only an off-spot aim takes, a square out,
        and `place` now says so. Ordering by neighbours didn't help. See testing-grounds.md.
      - ~~Dusk's view differs from Railway Town's by a square~~ Done 2026-09-30: Dusk and
        Night each have their own calibration (two runs pooled, fit within 24 px), and a
        Crawler test board matches exactly on both, in round 1 and round 2.
      - The tool doesn't recognize the "Network disconnected" dialog.
      - 2026-10-02, after the landing-check fix (bb1a826): re-fought round 2 of a real Night
        match (20 units, two buildings): every unit landed where planned except one Hound moved
        in from the side edge, and the outcome matched the real round (lose / win).
- [x] T6. Buildings in board codes: `[building=Name at=x,y]`, read from replays
      (`constructionSnapshotDatas`). They stand in fixed sockets beside the towers.
- [x] T7. Place buildings in Testing Grounds: the Squad tab's Building section, then a click on
      the spot (anywhere, not just the sockets). All 9 tiles mapped to IDs. Verified 2026-09-29:
      five buildings on both halves, including off-socket, matched the replay.
- [x] T8. Devices (Shield Generator, Sentry Missile, Missile Interceptor): `[device=...]` in
      codes (read from replay `contraptions`), set up from the Squad tab's Devices row. Verified
      2026-09-29 on both halves, within 0.3 squares. A Missile Interceptor is used up stopping a
      missile, so verify reports its absence as a note.

## Game 2.2.0 (Season 10, 2026-12-17)

25. **Measure the Equipment tab again** (`grounds items-check`). 2.2.0 names 152 items against
    the catalog's 79: seven "Improved" items are gone and 80 are new (many arrived in 2.1, when
    the name table wasn't regenerated). Until then `grounds` puts the wrong item on a unit for
    any cell after the first removed one.
26. ~~Check `grounds enter` and the other screens on 2.2.0~~ Done 2026-12-22 on macOS: `enter`,
    `verify` and `sweep` work from the main menu, and the Tools panel and Upgrade button are
    where they were. Two things were found and fixed in passing: the level-up clicked the
    Tools button blind, and when the panel was already open the click bought a unit from the
    Squad list (a Wasp, which then took the Upgrade meant for a Rhino); and Testing Grounds'
    front edge is now a square from the middle, as in ranked, not two (docs/testing-grounds.md).
27. **Three units the rebuild misses** in 2386 replays (the control: 667 of 670 rounds exact,
    3 of 10,283 units wrong). Battle 20261217--67702986, round 9: a Fire Badger appears with no
    action that explains it. 20261217--67701823, round 5: a rebuilt Scorpion isn't there.
    20261205--67196260, round 5: a unit rebuilt as a Crawler is a Rhino.
28. **Battle 20261217--67692993 ends "Deuce" for both** in its last fight, with no game log left
    to say how it ended, so it counts toward nothing. If it's a concession too, the rule in
    `BattleRecord::conceded_during_last_fight` (a "Lose" against a "Deuce") doesn't cover it.
29. **2.2.0 replays don't record the last fight's result.** Version 2409's round records list
    only the fights before their round, so a match that ends with a reactor destroyed doesn't
    say who won (`LAST_FIGHT_UNLISTED_FROM`). The desktop app settles such matches from the
    game's log (`logged_results`), which only the machine that played has. Still open:
    - A community server can't: every shared 2.2.0 match stays unsettled there. The final
      fight's outcome would have to be worked out from the armies, which means simulating it.
    - The last fight's own result stays unknown in `player_fights` and the match card, even
      when the log settles the match.
    - How 2.2.0 records a concession during the last fight hasn't been seen yet.
    - The three 2409 replays this was worked out from aren't ours to commit; the tests reshape
      a 2340 fixture instead. Add one of our own once there is a 2.2.0 match to spare.
30. **The item used in a 2.2.0 match's last round is lost.** From 2409 `PAD_UseEquipment`
    names the slot it fills, and only the next round's item list says what's in it.

## Duels (docs/duels.md)

31. **Set research levels and specialists in Testing Grounds.** The Research Center panel has
    the two enhancements at y 1512, x 622 and 736; specialists are in the Tools tab. Measure
    both sides (the north half is the Bot's), then drop `setup::leave_out_research`'s blanket
    removal and `sweep::not_ready`. Until then the Cost Control sweep in `experiments/duels/`
    can't run; its no-specialist control can.
32. ~~Check a 2.2.0 Testing Grounds replay still holds the round after the fight~~ Done
    2026-12-22: it does. Testing Grounds saves once the next round has begun, so the last round
    record lists the fight (`sweep::tests::test_last_fight_2409`, a 2409 fixture). Its winner
    agreed with the game log's `R<n> : [0] Score:… / AliveMechCount:…` lines in both fights
    checked (one won by each side). (`replay-parse board` counts fewer rounds than the replay's records hold; that's
    misleading but not wrong for the sweep.)
33. **Re-measure what the sweep's controls assume:** that the south and north halves fight
    alike (the swapped control), and whether the same board in the same round always fights the
    same way (repeats, by the `round` column). On 2.2.2 (2027-01-01) three boards fought again in
    the same rounds of a new session had the same winner, but 0 to 40 more or less HP lost of
    about 500: not exactly the same way.
34. **One sweep stalled once** (2026-12-22, macOS): fight 2 of a session placed the Sabertooth,
    then nothing happened in the game for 6 minutes (no match action in the log) until the run
    was stopped. It hasn't recurred in the sessions since. If it does, sample the `grounds`
    process (`sample <pid> 5`) to see where it waits.
35. ~~Check flank placement~~ Done on 2.2.1 (2026-12-26): in Testing Grounds from round 3 a north
    Rhino lands at x=-31.5, y=-8.5, in the south's half, in all 17 fights of
    [sabertooth-vs-rhino-flank.md](../experiments/duels/sabertooth-vs-rhino-flank.md). Still
    open: how wide the column is there. The fixed camera reaches only about 17 squares of its
    length, and y=-5.5 is under the HP bar.
37. **A unit sometimes stays on its spawn pad** (2.2.1, 2026-12-26 and 27): 5 fights in the first
    [chaff sweeps](../experiments/duels/chaff/README.md) and 3 of 170 the next night, always the
    south unit, never in a session's first two fights. In 6 of the 8 the camera check had just reported
    an offset too large to trust. The set-up check catches it, but the sweep fights on; it could
    retry the placement. Refighting the distance in a new session worked all 3 times it was tried.
    `grounds techs` refights a wrong set-up by itself, up to 3 times; `grounds sweep` still fights on.
38. **Techs against chaff, the rest** (2026-12-31): [the first units](../experiments/duels/techs/README.md)
    are done; still to run are those its tables lack among the 12 units `grounds techs` knows, a repeat
    of each deciding fight, and more than 21 packs for the sets that beat them all.
39. **Medium killers, anti-air, anti-missile** (2026-12-31, done 2027-01-01): 94 files fought by
    [the queue scripts](../experiments/duels/tools/README.md); their READMEs hold the results.
    Next: repeat the cells that change with distance, and a cleaner control for Missile Interceptor.

## Housekeeping

23. ~~Delete the merged `version-compat` and `workspace` branches~~ Done 2026-10-02, locally and on GitHub.
24. ~~Clippy warnings~~ Done; CI now denies new ones. The old tester crate is excluded until it's
    reworked.
36. **Clippy on Rust 1.101 warns about older code** (2026-12-25): `bool::then` with a needless
    closure (`replays/summary.rs:333`), `chunks_exact` with a constant size (`grounds/src/mac.rs:835`),
    and `serde_path_to_error` and `tokio` unused in `crates/mechabellum/Cargo.toml`, besides the
    two `sort_by` warnings in `grounds` from 1.97. CI denies warnings, so clear them before a run.
