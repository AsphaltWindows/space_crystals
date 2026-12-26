//! Firing at a building 12 tiles away: it aims for 2 s, launches, and can drive off at once; the missile lands 3 s
//! later; a unit inside 3 tiles can't be targeted. And a lone Hand of Heaven ordered to attack an enemy 2 GU away
//! backs off to about 4 GU, keeps the target in sight, and fires. The verification scenes of
//! `factions/cults/units/hand_of_heaven.md > Placeholder stats`: the fixed flight at MinRange and full Range, the hull
//! turned onto a target out of its arc, the missile's rate, the launcher's crossing, and what kills one.

use sc_sim::gu;
use sc_sim::math::{self, PI};

use super::*;
use sc_sim::units::secs;

/// Player 1's Hand of Heaven (1) at the centre of tile (6, 12), facing east, and player 2's Junkyard (2) on tiles (17,
/// 11) to (19, 13), whose centre is 12 tiles due east of the Hand of Heaven's: from the Hand of Heaven's centre to the
/// Junkyard's edge, what its Range is measured over, is 768 − 96 = 672 su, 10.5 grid units, within its Range of 11.
/// Player 1's Recruit (3) north of the Junkyard is its spotter, as the Hand of Heaven sees only 7 grid units; player
/// 2's Storage (4) in the far corner keeps it in the game.
pub(super) fn shooting_range() -> TestSim {
    let mut t = cults(40, 24)
        .spawn(HAND, Some(P1), point(centre(6, 12)))
        .spawn(ObjectKind::Junkyard, Some(P2), tile(17, 11))
        .spawn(ObjectKind::Recruit, Some(P1), point(centre(18, 8)))
        .spawn(ObjectKind::Storage, Some(P2), tile(36, 1))
        .start();
    t.without_auto_targeting();
    t
}

/// Fire at a building 12 tiles away: it aims for 2 s, launches, and can drive off at once. The missile lands 3 s
/// later. Facing it, the Hand of Heaven aims at the Junkyard from the order's tick for its AimDuration, 64 ticks (2
/// s), and fires for its FiringDuration, 4: the missile leaves at the end of tick 1 + 64 + 4 − 1, from its centre to
/// the Junkyard's, where it lands its fixed 96 ticks (3 s) later. A Move given in the next tick turns it at once, its
/// attack's Cooldown of 8 and Reload of 84 running on to their ends; it is driving while its Reload still runs, and
/// then aims at nothing.
#[test]
fn fired_at_a_building_12_tiles_away_it_aims_2_s_launches_and_drives_off_at_once() {
    let mut t = shooting_range();
    let (from, at) = (t.pos(1), t.pos(2));
    assert_eq!(at - from, Vec2::new(TWELVE_TILES, 0.0));
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    t.run_until(1);
    assert_eq!(
        phase(&t, 1),
        Some(AttackPhase::Aiming { target: id(2) }),
        "aiming at once"
    );
    let launch_tick = 1 + AIM + FIRING - 1;
    until(&mut t, 160, "the launch", |t| !launches(t).is_empty());
    let [launch] = launches(&t)[..] else {
        panic!("one missile: {:?}", launches(&t));
    };
    assert_eq!(
        launch,
        Launch {
            tick: launch_tick,
            shooter: id(1),
            target: Some(id(2)),
            from,
            to: at,
            lands_at: launch_tick + FLIGHT,
        },
        "2 s aimed and 0.125 s fired; a fixed 3 s flight"
    );
    assert_eq!(phase(&t, 1), Some(AttackPhase::Cooldown));
    assert_eq!(t.pos(1), from, "it stood to fire");

    // Drive off at once: a Move north, a quarter turn from its heading, in the first tick of its Cooldown.
    let off = centre(6, 3);
    let was = facing(&t, 1);
    order(
        &mut t,
        launch_tick + 1,
        P1,
        &[1],
        OrderKind::Move(sc_sim::Target::Point(off)),
    );
    t.step();
    assert!(facing(&t, 1) != was, "it turns in the Move's first tick");
    assert_eq!(phase(&t, 1), Some(AttackPhase::Cooldown), "in its Cooldown");
    let mut moving = None;
    let reload_ends = launch_tick + COOLDOWN + RELOAD;
    while t.sim().tick() < reload_ends - 1 {
        t.step();
        let tick = t.sim().tick();
        if moving.is_none() && t.pos(1) != from {
            moving = Some(tick);
        }
        // Each phase lasts its duration: the Cooldown takes the first COOLDOWN ticks after the launch, then the Reload.
        let expected = if tick < launch_tick + COOLDOWN {
            AttackPhase::Cooldown
        } else {
            AttackPhase::Reloading
        };
        assert_eq!(phase(&t, 1), Some(expected), "tick {tick}");
    }
    let moving = moving.expect("it drove off");
    // A quarter turn at its SpinRate first, 24 ticks.
    assert!(moving <= launch_tick + 28, "driving from tick {moving}, a spin first");
    assert!(t.pos(1).y < from.y - 128.0, "well on its way north: {}", t.pos(1));
    t.step();
    assert_eq!(
        phase(&t, 1),
        None,
        "tick {}: the Reload over, nothing to aim at",
        t.sim().tick()
    );

    until(&mut t, 100, "the landing", |t| !blasts(t).is_empty());
    assert_eq!(blasts(&t), [(launch_tick + FLIGHT, Some(id(1)), at)]);
    let [(tick, attacker, _)] = hits_on(&t, 2)[..] else {
        panic!("one hit: {:?}", hits_on(&t, 2));
    };
    assert_eq!((tick, attacker), (launch_tick + FLIGHT, id(1)), "3 s after the launch");
}

/// Player 1's Hand of Heaven (1) at the centre of tile (10, 6), facing east, and player 2's Militant (2) `off` grid
/// units off its edge, inside its MinRange; with `spotter`, player 1's Recruit (3) 3 tiles north of the Militant, out
/// of the blast's circle, which keeps it in sight.
fn hugged(off: f32, spotter: bool) -> TestSim {
    let at = centre(10, 6);
    let militant = at + Vec2::new(gu(off) + sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0, 0.0);
    let mut scenario =
        cults(40, 12)
            .spawn(HAND, Some(P1), point(at))
            .spawn(ObjectKind::Militant, Some(P2), point(militant));
    if spotter {
        scenario = scenario.spawn(
            ObjectKind::Recruit,
            Some(P1),
            point(militant - Vec2::new(0.0, 3.0 * SU_PER_GU)),
        );
    }
    scenario.start()
}

/// The distance from the Hand of Heaven's centre `hand` to the round edge of the Militant at `target`
/// (`systems/combat.md > Range Measurement`).
fn gap(hand: Vec2, target: Vec2) -> f32 {
    hand.distance(target) - sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0
}

/// A unit inside 3 tiles can't be targeted (`factions/cults/units/hand_of_heaven.md`;
/// `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`), with a
/// spotter: ordered to attack the Militant 2 grid units off, the Hand of Heaven backs off to MinRange + 1 grid unit (4
/// grid units) first, and every missile of its twenty seconds leaves from beyond
/// MinRange. On its own, it never picks the Militant: with auto-targeting on, the Militant on Hold
/// firing at it, it fires at nothing in ten seconds (`systems/controls/behaviors.md > BaseAutoTargeting > Targets
/// inside MinRange`: auto-targeting skips enemies inside the weapon's MinRange).
#[test]
fn a_unit_inside_3_tiles_is_never_fired_at() {
    let mut t = hugged(2.0, true);
    t.without_auto_targeting();
    let target = t.pos(2);
    assert!(gap(t.pos(1), target) < gu(MIN_RANGE));
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    t.run_until(secs(20.0));
    let fired = launches(&t);
    assert!(!fired.is_empty(), "it fires once out of MinRange");
    for launch in &fired {
        assert_eq!(launch.target, Some(id(2)));
        let off = gap(launch.from, target);
        assert!(off >= gu(MIN_RANGE), "fired from {off} su off");
    }

    let mut t = hugged(2.0, false);
    order(&mut t, 1, P2, &[2], OrderKind::Hold);
    t.run_until(secs(10.0));
    assert!(!hits_on(&t, 1).is_empty(), "the Militant fires at it");
    assert_eq!(launches(&t), [], "it never fires at the Militant");
}

/// `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`
#[test]
fn alone_it_backs_off_to_4_grid_units_keeps_the_target_in_sight_and_fires() {
    let mut t = hugged(2.0, false);
    t.without_auto_targeting();
    let target = t.pos(2);
    assert!((gap(t.pos(1), target) - gu(2.0)).abs() < 1e-3);
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    while launches(&t).is_empty() {
        assert!(t.sim().tick() < secs(20.0), "it fires");
        t.step();
        let o = t.sim().object(id(1)).expect("the Hand of Heaven");
        let current = o.orders.as_ref().and_then(|orders| orders.current.as_ref());
        assert!(current.is_some(), "tick {}: the Attack goes on", t.sim().tick());
    }
    let [launch] = launches(&t)[..] else {
        panic!("one missile: {:?}", launches(&t));
    };
    assert_eq!((launch.target, launch.to), (Some(id(2)), target));
    let off = gap(launch.from, target);
    assert!((off - gu(MIN_RANGE + 1.0)).abs() < 2.0, "fired from {off} su off");
    assert!(off < gu(7.0), "within its own sight");
}

/// The angle off unit 1's heading of `at`, radians, signed.
fn bearing(t: &TestSim, at: Vec2) -> f32 {
    math::wrap_angle(math::vector_angle(at - t.pos(1)) - facing(t, 1))
}

/// Player 1's Hand of Heaven (1) at the centre of tile (6, 12), facing east, and player 2's Militant (2) due east, its
/// edge `off` grid units from the Hand of Heaven's centre; player 1's Recruit (3) 2 tiles north of the Militant, out of
/// the blast's circle, its spotter, and player 2's Storage (4) in the far corner.
fn militant_at(off: f32) -> TestSim {
    let hand = centre(6, 12);
    let militant = hand + Vec2::new(gu(off) + sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0, 0.0);
    let mut t = cults(40, 24)
        .spawn(HAND, Some(P1), point(hand))
        .spawn(ObjectKind::Militant, Some(P2), point(militant))
        .spawn(
            ObjectKind::Recruit,
            Some(P1),
            point(militant - Vec2::new(0.0, 2.0 * SU_PER_GU)),
        )
        .spawn(ObjectKind::Storage, Some(P2), tile(36, 1))
        .start();
    t.without_auto_targeting();
    t
}

/// `factions/cults/units/hand_of_heaven.md > AttackAttributes`; `systems/combat.md > ProjectileSpeed`: its missile
/// lands a fixed 96 ticks after its launch whatever the distance. Fired at a Militant at its MinRange, 3 grid units
/// from its centre to the Militant's edge, and at one at its full Range, 11, each missile lands 96 ticks on, where the
/// Militant stood.
#[test]
fn a_missile_at_min_range_and_one_at_full_range_both_land_96_ticks_after_launch() {
    for off in [MIN_RANGE, RANGE] {
        let mut t = militant_at(off);
        let (from, target) = (t.pos(1), t.pos(2));
        assert!((gap(from, target) - gu(off)).abs() < 1e-3);
        order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
        until(&mut t, 200, "the launch", |t| !launches(t).is_empty());
        let launch = launches(&t)[0];
        assert_eq!((launch.from, launch.to), (from, target), "at {off} grid units");
        assert_eq!(launch.lands_at - launch.tick, FLIGHT, "at {off} grid units");
        until(&mut t, FLIGHT + 1, "the landing", |t| !blasts(t).is_empty());
        assert_eq!(
            blasts(&t),
            [(launch.lands_at, Some(id(1)), target)],
            "at {off} grid units"
        );
    }
}

/// `factions/cults/units/hand_of_heaven.md > TurretAttributes`; `systems/controls/command_behaviors.md >
/// AttackingObject > Algorithm` 4: ordered to attack a Militant about 59° off its heading, outside its launcher's 20°,
/// it stands and turns its hull, by at most its SpinRate a tick, until the Militant is within 10° of straight ahead
/// (any part of it), then aims for its AimDuration and launches at it.
#[test]
fn out_of_its_front_20_degrees_it_turns_its_hull_until_the_target_is_within_10_degrees_then_aims_and_launches() {
    let hand = centre(10, 6);
    let mut t = cults(32, 16)
        .spawn(HAND, Some(P1), point(hand))
        .spawn(
            ObjectKind::Militant,
            Some(P2),
            point(hand + Vec2::new(gu(3.0), gu(5.0))),
        )
        .spawn(ObjectKind::Storage, Some(P2), tile(28, 1))
        .start();
    t.without_auto_targeting();
    let target = t.pos(2);
    let half_arc = 10.0 * PI / 180.0;
    // The Militant's half width seen from the Hand of Heaven, radians, a little over.
    let half_width = 1.1 * sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0 / target.distance(hand);
    assert!(bearing(&t, target).abs() > half_arc + half_width, "out of the arc");
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    let spin = sc_sim::units::per_sec(15.0 / 7.0);
    let mut aiming_from = None;
    while aiming_from.is_none() {
        assert!(t.sim().tick() < 60, "it aims");
        let was = facing(&t, 1);
        t.step();
        let turned = math::wrap_angle(facing(&t, 1) - was).abs();
        assert!(turned <= spin + 1e-5, "tick {}: turned {turned}", t.sim().tick());
        assert_eq!(t.pos(1), hand, "tick {}: on the spot", t.sim().tick());
        if matches!(phase(&t, 1), Some(AttackPhase::Aiming { .. })) {
            aiming_from = Some(t.sim().tick());
        }
    }
    let aiming_from = aiming_from.unwrap();
    let off = bearing(&t, target).abs();
    assert!(
        off <= half_arc + half_width,
        "within 10° as it aims: {}°",
        off * 180.0 / PI
    );
    let hull = math::wrap_angle(facing(&t, 1));
    assert!(
        hull.abs() > 40.0 * PI / 180.0,
        "its hull turned first: {}°",
        hull * 180.0 / PI
    );
    until(&mut t, AIM + FIRING + 1, "the launch", |t| !launches(t).is_empty());
    let launch = launches(&t)[0];
    assert_eq!(launch.tick, aiming_from + AIM + FIRING - 1, "2 s aimed, 0.125 s fired");
    assert_eq!((launch.target, launch.from, launch.to), (Some(id(2)), hand, target));
}

/// Player 1's Hand of Heaven (1) at the centre of tile (10, 6), facing east, and its Storage (2) in a corner; player 2,
/// the GDO, has `kind` (3) at `at`.
fn gdo_against(kind: ObjectKind, at: Vec2) -> TestSim {
    let mut t = ScenarioBuilder::new(&flat(32, 16))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Gdo)
        .spawn(HAND, Some(P1), point(centre(10, 6)))
        .spawn(ObjectKind::Storage, Some(P1), tile(1, 12))
        .spawn(kind, Some(P2), point(at))
        .start();
    t.without_auto_targeting();
    t
}

/// A direct shell of player 2's deployed Artillery Rig (3), with Barrel Weapons Level 1 if `barrel_weapons`, on the
/// Hand of Heaven of [`gdo_against`]: the game after it lands, and the HP it took.
fn direct_shell(barrel_weapons: bool) -> (TestSim, f32) {
    let mut t = gdo_against(ObjectKind::ArtilleryRigDeployed, centre(18, 6));
    if barrel_weapons {
        t.grant_at(1, P2, sc_sim::Tech::BarrelWeaponsL1);
    }
    order(&mut t, 1, P2, &[3], OrderKind::Attack(id(1)));
    until(&mut t, 400, "the shell", |t| !hits_on(t, 1).is_empty());
    let [(_, attacker, taken)] = hits_on(&t, 1)[..] else {
        panic!("one hit: {:?}", hits_on(&t, 1));
    };
    assert_eq!(attacker, id(3));
    (t, taken)
}

/// `factions/cults/units/hand_of_heaven.md > Placeholder stats`, its MaxHP: a direct shell of a deployed Artillery
/// Rig, its circle of 96 su centred on the Hand of Heaven and holding all of it, deals its share of its total over the
/// hull's 128 × 68 su, side-on (`systems/combat.md > DirectionalArmor`) and past a FullArmor of 0. Unupgraded, 750 ×
/// 8704 / (π × 96²), about 225.5, leaves a fresh one at about 14.5 HP; with Barrel Weapons Level 1, 800 in all
/// (`factions/gdo/units/artillery_rig.md > Placeholder stats`), about 240.5 kills it.
#[test]
fn a_direct_artillery_rig_shell_leaves_a_fresh_one_at_14_5_hp_and_with_barrel_weapons_1_kills_it() {
    let share = 128.0 * 68.0 / (PI * 96.0 * 96.0);
    let (t, taken) = direct_shell(false);
    assert!((taken - 750.0 * share).abs() < 0.05, "{taken} for {}", 750.0 * share);
    let hp = t.sim().object(id(1)).and_then(|o| o.hp).expect("it stands");
    assert!((hp - 14.5).abs() < 0.1, "{hp} HP left");
    let (t, taken) = direct_shell(true);
    assert!((taken - 800.0 * share).abs() < 0.05, "{taken} for {}", 800.0 * share);
    assert!(taken > 240.0);
    assert!(t.sim().object(id(1)).is_none(), "240 HP: it died");
}

/// The Rocketman missiles' hits on unit 1 until it dies, within 600 ticks: their HP each.
fn hits_until_dead(t: &mut TestSim) -> Vec<f32> {
    until(t, 600, "its death", |t| t.sim().object(id(1)).is_none());
    hits_on(t, 1).iter().map(|&(_, _, taken)| taken).collect()
}

/// `factions/cults/units/hand_of_heaven.md > Placeholder stats`, its MaxHP: a Rocketman's missile on its centre covers
/// its 32 su circle with the hull and deals all 100, side-on (`systems/combat.md > DirectionalArmor`), so three kill
/// it; one landing behind its centre, the circle still all on the hull, comes from its rear arc, × 1.25, 125, so two
/// kill it.
#[test]
fn three_centred_rocketman_missiles_kill_it_and_two_from_behind() {
    let hand = centre(10, 6);
    let mut t = gdo_against(ObjectKind::Rocketman, hand + Vec2::new(5.0 * SU_PER_GU, 0.0));
    order(&mut t, 1, P2, &[3], OrderKind::Attack(id(1)));
    let hits = hits_until_dead(&mut t);
    assert_eq!(hits.len(), 3, "{hits:?}");
    assert!(hits.iter().all(|&hp| (hp - 100.0).abs() < 1e-3), "{hits:?}");

    let mut t = gdo_against(ObjectKind::Rocketman, hand - Vec2::new(5.0 * SU_PER_GU, 0.0));
    let behind = hand - Vec2::new(24.0, 0.0);
    order(&mut t, 1, P2, &[3], OrderKind::AttackGround(behind));
    let hits = hits_until_dead(&mut t);
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!(hits.iter().all(|&hp| (hp - 125.0).abs() < 1e-3), "{hits:?}");
}

/// `factions/cults/units/hand_of_heaven.md > Placeholder stats`, its whole cycle: at a Recruitment Hall of player 2
/// that stays in its Range, its 1000 HP outlasting the missiles, it launches one every 160 ticks (5 s): 64 aimed, 4
/// fired, 8 cooled and 84 reloaded.
#[test]
fn a_missile_every_160_ticks_while_a_target_stays_in_range() {
    let mut t = cults(40, 24)
        .spawn(HAND, Some(P1), point(centre(6, 12)))
        .spawn(ObjectKind::RecruitmentHall, Some(P2), tile(12, 10))
        .start();
    t.without_auto_targeting();
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    until(&mut t, 4 * 160 + 8, "four launches", |t| launches(t).len() >= 4);
    let ticks: Vec<Tick> = launches(&t).iter().map(|launch| launch.tick).collect();
    assert_eq!(AIM + FIRING + COOLDOWN + RELOAD, 160);
    assert_eq!(ticks[0], 1 + AIM + FIRING - 1, "{ticks:?}");
    assert!(ticks.windows(2).all(|pair| pair[1] - pair[0] == 160), "{ticks:?}");
    assert!(t.sim().object(id(2)).is_some(), "it stands");
}

/// `factions/cults/units/hand_of_heaven.md > Placeholder stats`, its Turret: its launcher crosses its 20° in about
/// 0.11 s. Aimed at a point on the ground about 9.5° to one side of its heading, then at one as far to the other, its
/// launcher turns 5.625° a tick (180° a second) across, its hull still, and is on the second in its 4th tick: the
/// whole 20° takes 20 / 5.625, about 3.6 ticks, 0.11 s.
#[test]
fn its_launcher_crosses_its_20_degrees_in_about_0_11_s() {
    let at = centre(10, 6);
    let mut t = cults(32, 12).spawn(HAND, Some(P1), point(at)).start();
    t.without_auto_targeting();
    let (left, right) = (at + Vec2::new(gu(6.0), -gu(1.0)), at + Vec2::new(gu(6.0), gu(1.0)));
    let launcher = |t: &TestSim| {
        let o = t.sim().object(id(1)).expect("on the map");
        sc_sim::combat::turret_facing(o).expect("a launcher")
    };
    let rate = sc_sim::units::per_sec(PI);
    order(&mut t, 1, P1, &[1], OrderKind::AttackGround(left));
    until(&mut t, 10, "the launcher on the first point", |t| {
        (launcher(t) - bearing(t, left)).abs() < 1e-5
    });
    let hull = facing(&t, 1);
    let next = t.sim().tick() + 1;
    order(&mut t, next, P1, &[1], OrderKind::AttackGround(right));
    let mut turns = Vec::new();
    while (launcher(&t) - bearing(&t, right)).abs() >= 1e-5 {
        assert!(turns.len() < 10, "on the second point: {turns:?}");
        let was = launcher(&t);
        t.step();
        turns.push(math::wrap_angle(launcher(&t) - was));
        assert_eq!(facing(&t, 1), hull, "its hull still");
    }
    let (last, full) = turns.split_last().unwrap();
    assert!(full.iter().all(|turn| (turn - rate).abs() < 1e-5), "{turns:?}");
    assert!(*last > 0.0 && *last <= rate + 1e-5, "{turns:?}");
    assert_eq!(turns.len(), 4, "{turns:?}");
    let crossing = 20.0 * PI / 180.0 / rate / 32.0;
    assert!((crossing - 0.11).abs() < 0.005, "the whole 20° in {crossing} s");
}
