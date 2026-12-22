//! Comparing the board a replay recorded with the board code that was set up.

use mechabellum::board::{Board, BoardBuilding, BoardUnit, Half, Side};

/// Largest distance between a unit's planned and recorded center, in replay units (10 per
/// square): half a square, for the snap of a center to the grid. More means it landed elsewhere.
const TOLERANCE: i32 = 5;

const MISSILE_INTERCEPTOR: u32 = 30001;

/// Lines starting with this are worth knowing but aren't differences in the setup.
pub const NOTE: &str = "note: ";

fn half_of(side: &Side, index: usize, count: usize) -> Half {
    side.half.unwrap_or(if count == 2 && index == 1 {
        Half::North
    } else {
        Half::South
    })
}

fn describe(u: &BoardUnit) -> String {
    format!(
        "{} at {:.1},{:.1}",
        u.name,
        f64::from(u.x) / 10.0,
        f64::from(u.y) / 10.0
    )
}

fn same_techs(a: &[String], b: &[String]) -> bool {
    let key = |s: &String| {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let mut a: Vec<String> = a.iter().map(key).collect();
    let mut b: Vec<String> = b.iter().map(key).collect();
    a.sort();
    b.sort();
    a == b
}

/// Items compared by ID where they resolve, else by name.
fn same_items(a: &[String], b: &[String]) -> bool {
    let key = |s: &String| {
        mechabellum::board::resolve_item(s).map_or_else(
            |_| {
                s.chars()
                    .filter(|c| c.is_alphanumeric())
                    .flat_map(char::to_lowercase)
                    .collect()
            },
            |id| id.to_string(),
        )
    };
    let mut a: Vec<String> = a.iter().map(key).collect();
    let mut b: Vec<String> = b.iter().map(key).collect();
    a.sort();
    b.sort();
    a == b
}

/// Everything in `recorded` that differs from `planned`, one line each. Sides are matched by
/// half. Empty means the game set up exactly what the code asked for.
pub fn differences(planned: &Board, recorded: &Board) -> Vec<String> {
    let mut out = Vec::new();
    for (i, want) in planned.sides.iter().enumerate() {
        let half = half_of(want, i, planned.sides.len());
        let Some(got) = recorded
            .sides
            .iter()
            .enumerate()
            .find(|(j, s)| half_of(s, *j, recorded.sides.len()) == half)
            .map(|(_, s)| s)
        else {
            if !want.units.is_empty() {
                out.push(format!("{half:?} half: no units were recorded"));
            }
            continue;
        };
        // Pair planned and recorded units of the same type, closest pairs first, so one unit
        // that landed off doesn't take a neighbour's exact match and shift the blame along.
        let mut pairs: Vec<(i32, usize, usize)> = Vec::new();
        for (a, w) in want.units.iter().enumerate() {
            for (b, g) in got.units.iter().enumerate() {
                if g.unit_id == w.unit_id {
                    pairs.push(((g.x - w.x).abs() + (g.y - w.y).abs(), a, b));
                }
            }
        }
        pairs.sort();
        let mut pair_of: Vec<Option<usize>> = vec![None; want.units.len()];
        let mut taken = vec![false; got.units.len()];
        for (_, a, b) in pairs {
            if pair_of[a].is_none() && !taken[b] {
                pair_of[a] = Some(b);
                taken[b] = true;
            }
        }
        for (w, paired) in want.units.iter().zip(&pair_of) {
            let Some(g) = paired.map(|b| &got.units[b]) else {
                out.push(format!("{half:?}: missing {}", describe(w)));
                continue;
            };
            if (g.x - w.x).abs() > TOLERANCE || (g.y - w.y).abs() > TOLERANCE {
                out.push(format!(
                    "{half:?}: {} landed at {}",
                    describe(w),
                    describe(g)
                ));
            }
            if g.level != w.level {
                out.push(format!(
                    "{half:?}: {} is level {}, not {}",
                    describe(w),
                    g.level,
                    w.level
                ));
            }
            if g.rotated != w.rotated {
                out.push(format!(
                    "{half:?}: {} is {}rotated",
                    describe(w),
                    if g.rotated { "" } else { "not " }
                ));
            }
            if !same_techs(&g.techs, &w.techs) {
                out.push(format!(
                    "{half:?}: {} has techs [{}], not [{}]",
                    describe(w),
                    g.techs.join(", "),
                    w.techs.join(", ")
                ));
            }
            if !same_items(&g.items, &w.items) {
                out.push(format!(
                    "{half:?}: {} has items [{}], not [{}]",
                    describe(w),
                    g.items.join(", "),
                    w.items.join(", ")
                ));
            }
        }
        for (g, _) in got.units.iter().zip(&taken).filter(|(_, t)| !**t) {
            out.push(format!("{half:?}: extra {}", describe(g)));
        }
        placed_differences(half, &want.buildings, &got.buildings, &mut out);
        placed_differences(half, &want.devices, &got.devices, &mut out);
        research_differences(half, want, got, &mut out);
    }
    out
}

/// Research Center enhancement levels and specialists. The replay saved after a fight lists
/// what the side held going into the next round, so whatever was taken before the fight shows.
fn research_differences(half: Half, want: &Side, got: &Side, out: &mut Vec<String>) {
    for (what, w, g) in [
        ("Attack Enhancement", want.attack, got.attack),
        ("Defense Enhancement", want.defense, got.defense),
    ] {
        if w != g {
            out.push(format!("{half:?}: {what} is level {g}, not {w}"));
        }
    }
    for s in &want.specialists {
        if !got.specialists.iter().any(|x| x.id == s.id) {
            out.push(format!("{half:?}: missing specialist {}", s.name));
        }
    }
    for s in &got.specialists {
        if !want.specialists.iter().any(|x| x.id == s.id) {
            out.push(format!("{half:?}: extra specialist {}", s.name));
        }
    }
}

/// Buildings or devices: each planned one is matched with the nearest recorded one with the
/// same ID.
fn placed_differences(
    half: Half,
    want: &[BoardBuilding],
    got: &[BoardBuilding],
    out: &mut Vec<String>,
) {
    let at = |b: &BoardBuilding| {
        format!(
            "{} at {},{}",
            b.name,
            f64::from(b.x) / 10.0,
            f64::from(b.y) / 10.0
        )
    };
    let mut left: Vec<&BoardBuilding> = got.iter().collect();
    for w in want {
        let best = left
            .iter()
            .enumerate()
            .filter(|(_, g)| g.building_id == w.building_id)
            .min_by_key(|(_, g)| (g.x - w.x).abs() + (g.y - w.y).abs())
            .map(|(k, g)| (k, *g));
        match best {
            // An interceptor that stopped a missile is gone by the time the replay records the
            // board, so its absence says nothing about the setup.
            None if w.building_id == MISSILE_INTERCEPTOR => out.push(format!(
                "{NOTE}{half:?}: no {} recorded (it's used up when it stops a missile)",
                at(w)
            )),
            None => out.push(format!("{half:?}: missing {}", at(w))),
            Some((k, g)) => {
                if (g.x - w.x).abs() > TOLERANCE || (g.y - w.y).abs() > TOLERANCE {
                    out.push(format!("{half:?}: {} landed at {}", at(w), at(g)));
                }
                left.remove(k);
            }
        }
    }
    for extra in left {
        out.push(format!("{half:?}: extra {}", at(extra)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_differences() {
        let planned = Board::parse(
            "[board][side half=south][unit=Crawler at=1,-5 level=2 techs=\"Impact Drill\"][unit=Fang at=10,-5][/side][side half=north][unit=Mustang at=0,5 rotated][/side][/board]",
        )
        .unwrap();
        // The game nudged the Crawler half a square: still a match.
        let same = Board::parse(
            "[board][side half=south][unit=Fang at=10,-5][unit=Crawler at=1.5,-5 level=2 techs=\"impact drill\"][/side][side half=north][unit=Mustang at=0,5 rotated][/side][/board]",
        )
        .unwrap();
        assert!(
            differences(&planned, &same).is_empty(),
            "{:?}",
            differences(&planned, &same)
        );

        let wrong = Board::parse(
            "[board][side half=south][unit=Crawler at=5,-5][unit=Hound at=0,-9][/side][side half=north][unit=Mustang at=0,5][/side][/board]",
        )
        .unwrap();
        let d = differences(&planned, &wrong);
        assert!(
            d.iter().any(|l| l.contains("Crawler at 1.0,-5.0 landed")),
            "{d:?}"
        );
        assert!(d.iter().any(|l| l.contains("level 1, not 2")), "{d:?}");
        assert!(d.iter().any(|l| l.contains("techs []")), "{d:?}");
        assert!(d.iter().any(|l| l.contains("missing Fang")), "{d:?}");
        assert!(d.iter().any(|l| l.contains("extra Hound")), "{d:?}");
        assert!(d.iter().any(|l| l.contains("not rotated")), "{d:?}");
    }

    #[test]
    fn test_research_and_specialist_differences() {
        let planned = Board::parse(
            r#"[board][side half=south][unit=Sabertooth at=-7.5,-3.5][/side][side half=north attack=1 specialists="Cost Control Specialist"][unit=Rhino at=-7.5,10.5][/side][/board]"#,
        )
        .unwrap();
        assert!(differences(&planned, &planned).is_empty());
        let got = Board::parse(
            r#"[board][side half=south defense=1][unit=Sabertooth at=-7.5,-3.5][/side][side half=north specialists="Fortified Specialist"][unit=Rhino at=-7.5,10.5][/side][/board]"#,
        )
        .unwrap();
        let d = differences(&planned, &got);
        assert!(
            d.iter()
                .any(|l| l == "South: Defense Enhancement is level 1, not 0"),
            "{d:?}"
        );
        assert!(
            d.iter()
                .any(|l| l == "North: Attack Enhancement is level 0, not 1"),
            "{d:?}"
        );
        assert!(
            d.iter()
                .any(|l| l.contains("missing specialist Cost Control")),
            "{d:?}"
        );
        assert!(
            d.iter().any(|l| l.contains("extra specialist Fortified")),
            "{d:?}"
        );
        assert_eq!(d.len(), 4, "{d:?}");
    }

    #[test]
    fn test_one_off_unit_is_one_line() {
        // Three Arclights in a row; the middle one landed far away. Only it is reported, not
        // its neighbours as well.
        let planned = Board::parse(
            "[board][side half=south][unit=Arclight at=-16,-17][unit=Arclight at=-16,-19][unit=Arclight at=-12,-19][/side][/board]",
        )
        .unwrap();
        let got = Board::parse(
            "[board][side half=south][unit=Arclight at=-16,-19][unit=Arclight at=-12,-19][unit=Arclight at=-19,-17][/side][/board]",
        )
        .unwrap();
        let d = differences(&planned, &got);
        assert_eq!(d.len(), 1, "{d:?}");
        assert!(d[0].contains("-16.0,-17.0 landed at Arclight at -19.0,-17.0"), "{d:?}");
    }
}
