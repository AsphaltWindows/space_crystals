//! The Shadebringer's numbers in play (`factions/syndicate/units/shadebringer.md > Placeholder stats`, `> Trail rules`,
//! `> Cover (toggle)`): its speeds from a standstill and its turn, a one-tile gap between two buildings, its HP and its
//! armour by the area rule, its two trails' width, its smoke's life, and how long a full tank lasts parked and at its
//! top speed, one toggle on or both.

use std::f32::consts::PI;

use sc_sim::defs::TargetType;
use sc_sim::mover::MoveStatus;

use super::trail::{ends, key};
use super::*;

/// Each piece of smoke's life in ticks, 15 s.
const SMOKE_LIFE: Tick = 480;

/// Unit `id`'s speed now, su a tick (`Mover::momentum`).
fn momentum(t: &TestSim, id: ObjectId) -> f32 {
    t.mover(id.0).momentum.length()
}

/// The ticks from tick `from` on, that one counted, until unit `id`'s speed is as `done` wants it.
fn ticks_to(t: &mut TestSim, id: ObjectId, from: Tick, done: impl Fn(f32) -> bool) -> Tick {
    for tick in from..from + 200 {
        run_until(t, tick);
        if done(momentum(t, id)) {
            return tick - from + 1;
        }
    }
    panic!("not within 200 ticks of tick {from}");
}

/// From a standstill on open ground, in ticks from the speed over the acceleration (`> Placeholder stats`, at 32 ticks
/// a second): it reaches its ForwardMaxSpeed of 240 su/s (7.5 su a tick at 300 su/s², 0.29296875 su a tick²: 25.6, so
/// 26 ticks, about 0.8 s), holds it, and stops from it in 0.5 s (at 480 su/s², 0.46875: 16 ticks); from a standstill
/// it backs up at its ReverseMaxSpeed of 160 su/s (5 su a tick at 320 su/s², 0.3125: 16 ticks), never faster.
#[test]
fn from_a_standstill_it_reaches_240_su_s_in_about_0_8_s_stops_in_0_5_s_and_backs_up_at_160_su_s() {
    let mut t = started(field().spawn(SHADEBRINGER, Some(P1), point(200.0, 800.0)));
    let sb = id(1);
    t.at(2, P1, order(&[sb], move_to(3800.0, 800.0)));
    assert_eq!(ticks_to(&mut t, sb, 2, |v| v >= TOP - 1e-4), 26, "240 su/s");
    run_until(&mut t, 60);
    assert!((momentum(&t, sb) - TOP).abs() < 1e-4, "held");
    t.at(61, P1, order(&[sb], OrderKind::Stop));
    assert_eq!(ticks_to(&mut t, sb, 61, |v| v == 0.0), 16, "stopped");
    let back = object(&t, sb).pos - Vec2::new(1200.0, 0.0);
    t.at(100, P1, order(&[sb], OrderKind::Reverse(back)));
    run_until(&mut t, 99);
    assert_eq!(momentum(&t, sb), 0.0, "at rest");
    let reverse = ticks_to(&mut t, sb, 100, |v| v >= REVERSE_TOP - 1e-4);
    assert_eq!(reverse, 16, "160 su/s backing up");
    for _ in 0..40 {
        t.step();
        assert!(momentum(&t, sb) <= REVERSE_TOP + 1e-4, "never faster");
        assert!(object(&t, sb).pos.x < object(&t, sb).prev_pos.x, "backing up");
    }
}

/// The MinimumTurnRadius of `kind`'s FixedTurnRadius movement, its def's.
fn turn_radius(kind: ObjectKind) -> f32 {
    match kind.def().unit.as_ref().expect("a unit").movement {
        MovementAttrs::FixedTurnRadius {
            minimum_turn_radius, ..
        } => minimum_turn_radius,
        _ => panic!("{kind:?} turns on a fixed radius"),
    }
}

/// At its top speed, turning at full lock, it follows a circle of its MinimumTurnRadius, 128 su, 4 grid units across:
/// wider than a Raptor's and tighter than an Assault Bike's (their defs' MinimumTurnRadius; `systems/units.md >
/// Non-treaded vehicle relationships`). Driving east, it is sent
/// to a point 1200 su north of it and a radius east: on the line north from where a quarter turn on that circle ends,
/// so that it turns at full lock for the quarter, within 2.5 su of the circle.
#[test]
fn at_top_speed_it_turns_on_a_circle_4_grid_units_across_wider_than_a_raptor_s_tighter_than_a_bike_s() {
    let radius = turn_radius(SHADEBRINGER);
    assert_eq!(2.0 * radius / 64.0, 4.0, "4 grid units across");
    assert!(turn_radius(ObjectKind::Raptor) < radius, "wider than a Raptor's");
    assert!(radius < turn_radius(ObjectKind::AssaultBike), "tighter than a bike's");
    let mut t = started(field().spawn(SHADEBRINGER, Some(P1), point(200.0, 1400.0)));
    let sb = id(1);
    t.at(2, P1, order(&[sb], move_to(3800.0, 1400.0)));
    run_until(&mut t, 60);
    assert!((momentum(&t, sb) - TOP).abs() < 1e-4, "at top speed");
    let at = object(&t, sb).pos;
    let centre = at + Vec2::new(0.0, -radius);
    t.at(61, P1, order(&[sb], move_to(at.x + radius, at.y - 1200.0)));
    let mut turned = 0.0_f32;
    for tick in 62..140 {
        let was = object(&t, sb).facing;
        run_until(&mut t, tick);
        turned += sc_sim::math::wrap_angle(object(&t, sb).facing - was);
        let off = (object(&t, sb).pos.distance(centre) - radius).abs();
        assert!(off <= 2.5, "tick {tick}: {off} su off its circle");
        if turned < -PI / 2.0 + 1e-3 {
            break;
        }
    }
    assert!(turned < -1.5, "it turned a quarter: {turned}");
}

/// A one-tile gap between two buildings (`systems/units.md > UnitCollision > Ground Collision`; `> Placeholder stats`:
/// its Silhouette 60 su wide): two Grease Pits, on tiles (12, 4) to (13, 5) and (12, 7) to (13, 8), leave row 6 open
/// between them, x 768 to 896 and y 384 to 448, the one way east through a ridge of Mountain down columns 12 and 13.
/// Sent from (400, 416) to (1300, 416), it drives through the gap, its centre in it, and arrives on its goal, within
/// twice the ticks its 900 su take at its top speed and 2 s.
#[test]
fn it_drives_through_a_one_tile_gap_between_two_buildings() {
    let ridge = |x: usize, y: usize| (12..=13).contains(&x) && !(4..=8).contains(&y);
    let map = (0..12)
        .map(|y| (0..24).map(|x| if ridge(x, y) { 'M' } else { '.' }).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    let mut t = started(
        ScenarioBuilder::new(&map)
            .spawn(SHADEBRINGER, Some(P1), point(400.0, 416.0))
            .spawn(ObjectKind::GreasePit, Some(P1), tile(12, 4))
            .spawn(ObjectKind::GreasePit, Some(P1), tile(12, 7)),
    );
    let sb = id(1);
    let goal = Vec2::new(1300.0, 416.0);
    t.at(2, P1, order(&[sb], move_to(goal.x, goal.y)));
    run_until(&mut t, 2);
    let bound = 2 + (2.0 * 900.0 / TOP) as Tick + 64;
    let in_gap = |p: Vec2| (768.0..=896.0).contains(&p.x) && (384.0..=448.0).contains(&p.y);
    let mut through = false;
    while t.status(sb.0) != MoveStatus::Arrived {
        let at = object(&t, sb).pos;
        assert!(t.sim().tick() < bound, "held up at {at}\n{}", t.ascii(Some(at)));
        t.step();
        through |= in_gap(object(&t, sb).pos);
    }
    assert!(through, "its centre through the gap");
    assert!(object(&t, sb).pos.distance(goal) <= 1e-3, "on its goal");
}

/// It shows its 150 HP (`> Placeholder stats`), and takes area damage after armour by the area rule (`systems/units.md
/// > FullArmor`, `systems/combat.md > AoEDamage`): its PointArmor of 1 for each light infantry area (a light infantry
/// unit's Silhouette) of the part of it a blast covers, 10.9 for the whole of its 104 × 60 su. Player 2's Grenadier, 3
/// grid units east of it, throws a grenade at the ground under its centre, the blast's circle there of the grenade's
/// AoERadius r, 48 su, wholly within its length: the part of it covered, a = 2 (30 √(r² − 30²) + r² asin(30 / r)),
/// about 5 359 su², and it loses the grenade's damage share D × a / (π r²) less PointArmor for each light infantry area
/// of a, from the front (a blast on its centre, `systems/combat.md > DirectionalArmor`): about 46.2 of its 150.
#[test]
fn it_shows_150_hp_and_takes_area_damage_after_its_armour_by_the_area_rule() {
    let mut t = started(
        field_with(Faction::Syndicate)
            .spawn(SHADEBRINGER, Some(P1), point(800.0, 800.0))
            .spawn(ObjectKind::Grenadier, Some(P2), point(992.0, 800.0)),
    );
    let sb = id(1);
    let hp = |t: &TestSim| object(t, sb).hp.expect("its HP");
    let def = object(&t, sb).def();
    assert_eq!((hp(&t), def.max_hp), (150.0, Some(150.0)), "150 HP");
    let size = def.silhouette().expect("its Silhouette");
    assert_eq!((size, def.armor.point), (Vec2::new(104.0, 60.0), 1.0));
    let full = sc_sim::combat::full_armor(def.armor.point, size.x * size.y);
    assert!((full - 10.90).abs() < 0.01, "FullArmor {full}");
    let attack = (ObjectKind::Grenadier.def().unit.as_ref())
        .and_then(|unit| unit.attack)
        .expect("its grenade");
    let TargetType::AoE { radius, .. } = attack.target_type else {
        panic!("an area attack: {:?}", attack.target_type);
    };
    let (r, half) = (radius * 64.0, size.y / 2.0);
    let a = 2.0 * (half * (r * r - half * half).sqrt() + r * r * sc_sim::math::asin(half / r));
    let side = sc_sim::rules().tuning.combat.directional_side;
    let rule = (attack.damage * a / (PI * r * r) - a / sc_sim::combat::LIGHT_INFANTRY_AREA) * side;
    assert!((rule - 46.17).abs() < 0.01, "{rule}");
    t.at(2, P2, order(&[id(2)], OrderKind::AttackGround(Vec2::new(800.0, 800.0))));
    step_until(&mut t, 200, "the grenade bursts", |t| hp(t) < 150.0);
    let lost = 150.0 - hp(&t);
    assert!((lost - rule).abs() < 0.01, "{lost} lost, {rule} by the rule");
}

/// A sludge trail and a smoke trail laid side by side are the same width, a grid unit (`> Placeholder stats`), about
/// the Shadebringer's own 60 su: two of them drive east from (300, 600) and (300, 800), one with its Sludge on and the
/// other its Cover, from tick 2; by tick 120 each has laid its trail on its line, of discs 64 su across, covering the
/// points 31.9 su off the line level with each disc's centre and none 32.1 su off it.
#[test]
fn a_sludge_and_a_smoke_trail_side_by_side_are_each_a_grid_unit_wide() {
    let mut t = started(field().spawn(SHADEBRINGER, Some(P1), point(300.0, 600.0)).spawn(
        SHADEBRINGER,
        Some(P1),
        point(300.0, 800.0),
    ));
    let width = object(&t, id(1)).def().silhouette().expect("its Silhouette").y;
    t.at(2, P1, press(&[id(1)], sludge(true)));
    t.at(2, P1, press(&[id(2)], Ability::Cover { on: true }));
    t.at(2, P1, order(&[id(1)], move_to(3000.0, 600.0)));
    t.at(2, P1, order(&[id(2)], move_to(3000.0, 800.0)));
    run_until(&mut t, 120);
    for (unit, kind, y) in [(id(1), PatchKind::Sludge, 600.0), (id(2), PatchKind::Smoke, 800.0)] {
        let pieces = laid_by(&t, unit);
        assert!(pieces.len() > 10, "{kind:?}: a trail of {}", pieces.len());
        for p in &pieces {
            assert_eq!((p.kind, p.centre.y, 2.0 * p.radius), (kind, y, 64.0), "{p:?}");
            let covers = |dy: f32| t.sim().patches().covers(kind, Vec2::new(p.centre.x, y + dy));
            assert!(covers(31.9) && covers(-31.9), "{p:?}: 31.9 su off its line");
            assert!(!covers(32.1) && !covers(-32.1), "{p:?}: not 32.1 su off it");
        }
    }
    assert!((64.0 - width).abs() <= 4.0, "about its own {width} su");
}

/// A short smoke trail (`> Placeholder stats`): driving east from (300, 800) with its Cover on from tick 2 to tick 40,
/// each piece of its smoke, laid or laid again, lasts 15 s from that tick and clears in the tick 480 ticks after, but
/// for the trail's head moving on as it is laid again (`sc_sim::patches::lay`); all of it gone 15 s after the last.
#[test]
fn each_piece_of_a_short_smoke_trail_clears_15_s_after_it_was_last_laid() {
    let mut t = started(field().spawn(SHADEBRINGER, Some(P1), point(300.0, 800.0)));
    let sb = id(1);
    t.at(2, P1, press(&[sb], Ability::Cover { on: true }));
    t.at(2, P1, order(&[sb], move_to(3000.0, 800.0)));
    t.at(40, P1, press(&[sb], Ability::Cover { on: false }));
    run_until(&mut t, 1);
    let (mut before, mut pieces) = (ends(&t, sb), 0);
    while t.sim().tick() < 40 + SMOKE_LIFE {
        let head = object(&t, sb).tanks.unwrap().smoke.laid;
        t.step();
        let tick = t.sim().tick();
        let now = ends(&t, sb);
        for (centre, until) in &before {
            match now.get(centre) {
                None => assert!(
                    tick == *until || head.is_some_and(|head| key(head) == *centre),
                    "tick {tick}: {centre:?} gone before its 15 s"
                ),
                Some(&again) => assert!(again == *until || again == tick + SMOKE_LIFE, "tick {tick}: {centre:?}"),
            }
        }
        for (centre, until) in &now {
            if !before.contains_key(centre) {
                assert_eq!(*until, tick + SMOKE_LIFE, "tick {tick}: {centre:?} laid");
                pieces += 1;
            }
        }
        before = now;
    }
    assert!(pieces > 5, "a short trail of {pieces}");
    assert!(t.sim().patches().is_empty(), "all cleared");
}

/// Parked with its Cover on from a full tank (`> Placeholder stats`), the tank empties in 16 s: it drains 12.5 a
/// second, a 512th of it a tick, and in the 512th tick, tick 513, the Cover goes off by itself. Its smoke, laid where
/// it stands every tick, clears 15 s after it was last laid: on the ground through tick 992, gone in tick 993.
#[test]
fn parked_with_cover_on_a_full_tank_empties_in_16_s_and_its_smoke_clears_15_s_after_it_was_last_laid() {
    let mut t = started(field().spawn(SHADEBRINGER, Some(P1), point(320.0, 800.0)));
    let sb = id(1);
    let spot = Vec2::new(320.0, 800.0);
    t.at(2, P1, press(&[sb], Ability::Cover { on: true }));
    run_until(&mut t, 1);
    let smoke = |t: &TestSim| {
        (laid_by(t, sb).iter())
            .map(|p| (p.kind, p.centre, p.until))
            .collect::<Vec<_>>()
    };
    for tick in 2..2 + FULL_USE {
        t.step();
        let tanks = object(&t, sb).tanks.unwrap();
        assert_eq!(
            (tanks.used, tanks.smoke.on),
            ((tick - 1) * DRAIN, tick < 1 + FULL_USE),
            "tick {tick}"
        );
        assert_eq!(smoke(&t), [(PatchKind::Smoke, spot, tick + SMOKE_LIFE)], "tick {tick}");
    }
    let off = 1 + FULL_USE;
    assert_eq!(
        (t.sim().tick(), object(&t, sb).tanks.unwrap().used),
        (off, CAPACITY),
        "16 s"
    );
    run_until(&mut t, off + SMOKE_LIFE - 1);
    assert_eq!(
        smoke(&t),
        [(PatchKind::Smoke, spot, off + SMOKE_LIFE)],
        "on the ground through tick 992"
    );
    t.step();
    assert_eq!(smoke(&t), [], "gone in tick 993");
}

/// Driving at its top speed from a full tank (`> Placeholder stats`), a toggle drains 12.5 a second and as much again
/// for each grid unit it moves, 28 600 of the tank's 13 107 200 a tick at 7.5 su a tick (`sc_sim::patches::drain`):
/// with its Cover on, the tank empties in the toggle's 459th tick, about 14.3 s, and the Cover goes off by itself, its
/// wall behind it with no gap over the way it drove; with both toggles on, twice as fast, in their 230th tick, about
/// 7.2 s, half as long, each trail with no gap. Driving east from (200, 800) to (4000, 800), it is at its top speed
/// from its 26th tick; the toggles go on in tick 40, and it holds its top speed until the tank is empty.
#[test]
fn at_top_speed_cover_empties_a_full_tank_in_about_14_3_s_with_no_gap_and_both_toggles_in_half_that() {
    let cover = [PatchKind::Smoke];
    let both = [PatchKind::Smoke, PatchKind::Sludge];
    for (kinds, ticks) in [(&cover[..], 459), (&both[..], 230)] {
        let mut t = started(field().spawn(SHADEBRINGER, Some(P1), point(200.0, 800.0)));
        let sb = id(1);
        t.at(2, P1, order(&[sb], move_to(4000.0, 800.0)));
        for &kind in kinds {
            let on = match kind {
                PatchKind::Smoke => Ability::Cover { on: true },
                _ => sludge(true),
            };
            t.at(40, P1, press(&[sb], on));
        }
        run_until(&mut t, 39);
        let mut on: Tick = 0;
        loop {
            t.step();
            let tick = t.sim().tick();
            assert!(
                (momentum(&t, sb) - TOP).abs() < 1e-4,
                "{kinds:?}, tick {tick}: at top speed"
            );
            on += 1;
            if !object(&t, sb).tanks.unwrap().any_on() {
                break;
            }
            assert!(on < 600, "{kinds:?}: its tank empties");
        }
        assert_eq!((on, object(&t, sb).tanks.unwrap().used), (ticks, CAPACITY), "{kinds:?}");
        for &kind in kinds {
            let xs = (laid_by(&t, sb).iter())
                .filter(|p| p.kind == kind)
                .map(|p| p.centre.x)
                .collect::<Vec<_>>();
            let first = xs.iter().copied().fold(f32::INFINITY, f32::min);
            let last = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            assert!(
                last - first >= (ticks - 2) as f32 * TOP,
                "{kind:?}: over its drive, {first} to {last}"
            );
            for su in 0..=((last - first) as u32) {
                let at = Vec2::new(first + su as f32, 800.0);
                assert!(t.sim().patches().covers(kind, at), "{kinds:?}: {kind:?} at {at}");
            }
        }
    }
}
