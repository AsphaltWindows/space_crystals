//! What an attack reaches (`systems/combat.md > AttackAttributes`, `systems/combat.md > ValidTarget`): Range measured
//! from the attacker's centre to the target's shape (`systems/combat.md > Range Measurement`), MinRange, TargetDomain,
//! and the ElevationModifier (`core/vision.md > ElevationModifier`) at the exact edge of a level.
//!
//! Both units stand on Hold Position, so neither moves: the attacker engages what its weapon reaches from where it
//! stands (`systems/controls/command_behaviors.md > HoldingPosition`), which is the range check alone.

use sc_sim::combat;
use sc_sim::defs::{AttackType, Domain, FullyConnectedSubtype, TargetDomain};
use sc_sim::elevation::Elevation;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{ObjectId, ObjectKind, OrderKind, PlayerId, Shape, SimEvent, Tech, Tick, Vec2, gu};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const ATTACKER: ObjectId = ObjectId(1);
const TARGET: ObjectId = ObjectId(2);
/// A Guard's and a Peacekeeper's radii: infantry are round (`systems/units.md > Unit > Silhouette`).
const GUARD_RADIUS: f32 = sc_sim::defs::HEAVY_INFANTRY_DIAMETER / 2.0;
const PK_RADIUS: f32 = sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;

/// 12 × 3 tiles. Level 0 up to x = 448 su; tile 7 ramps from 0 to 1 eastwards, so the height reaches level 1
/// exactly at x = 512, one level per 64 su; level 1 from there on.
const RAMP: &str = "
    ............
    ............
    ............

    0000000011111
    0000000011111
    0000000011111
    0000000011111
";

/// `attacker` (player 1, id 1) at `attacker_at` and `target` (player 2, id 2) at `target_at`, spawned in tick 1;
/// both are ordered to hold their position in tick 2, and the game runs to tick 20. The ticks of the attacker's
/// attacks.
fn attacks(map: &str, attacker: (ObjectKind, Vec2), target: (ObjectKind, Vec2)) -> (TestSim, Vec<Tick>) {
    let mut t = ScenarioBuilder::new(map).start();
    t.spawn_unit_at(1, attacker.0, P1, attacker.1)
        .spawn_unit_at(1, target.0, P2, target.1)
        .order_at(2, P1, &[ATTACKER], OrderKind::Hold, false)
        .order_at(2, P2, &[TARGET], OrderKind::Hold, false)
        .run_until(20);
    assert!(t.sim().object(TARGET).is_some(), "both spawned");
    let ticks = t
        .events()
        .iter()
        .filter(|(_, e)| matches!(e, SimEvent::Attacked { attacker, .. } if *attacker == ATTACKER))
        .map(|&(tick, _)| tick)
        .collect();
    (t, ticks)
}

fn can_attack_now(t: &TestSim) -> bool {
    let sim = t.sim();
    combat::can_attack_now(
        sim.map(),
        sim.vision(),
        sim.object(ATTACKER).unwrap(),
        sim.object(TARGET).unwrap(),
    )
}

/// Range runs from the attacker's centre to the target's shape. A Peacekeeper (Range 3 grid units, 192 su) reaches a
/// Guard (round) whose edge is exactly 192 su from its centre, and not 1 su further.
#[test]
fn range_runs_from_the_attackers_centre_to_the_targets_edge() {
    let flat = RAMP.split("\n\n").next().unwrap();
    let pk = (ObjectKind::Peacekeeper, Vec2::new(100.0, 96.0));
    let guard_at = |reach: f32| (ObjectKind::Guard, Vec2::new(100.0 + reach + GUARD_RADIUS, 96.0));
    // The Guard on Hold fires back (Range 4), which changes nothing here.
    let (t, ticks) = attacks(flat, pk, guard_at(192.0));
    assert!(can_attack_now(&t));
    assert_eq!(ticks, [7]);
    let (t, ticks) = attacks(flat, pk, guard_at(193.0));
    assert!(!can_attack_now(&t));
    assert_eq!(ticks, [] as [Tick; 0]);
    // Diagonally, to the Guard's nearest point: 3-4-5.
    let shape = |(kind, at): (ObjectKind, Vec2)| Shape::silhouette(kind, at, 0.0);
    let diagonal = (ObjectKind::Guard, pk.1 + Vec2::new(0.6, 0.8) * (192.0 + GUARD_RADIUS));
    assert!((shape(pk).range_to(&shape(diagonal)) - 192.0).abs() < 1e-3);
}

/// An attacker's own size doesn't change its range, which runs from its centre: the wide Guard (Range 4) starts
/// firing when the target's edge comes within 256 su of its centre, as the narrower Peacekeeper (Range 3) does
/// at 192 su (above). (The Guard aims for 3 ticks: its first hit lands in tick 6.)
#[test]
fn an_attackers_own_size_doesnt_change_its_range() {
    let flat = RAMP.split("\n\n").next().unwrap();
    // The Guard attacks; the Peacekeeper on Hold doesn't reach it (Range 3).
    let guard = (ObjectKind::Guard, Vec2::new(100.0, 96.0));
    let pk_at = |reach: f32| (ObjectKind::Peacekeeper, Vec2::new(100.0 + reach + PK_RADIUS, 96.0));
    let (_, ticks) = attacks(flat, guard, pk_at(256.0));
    assert_eq!(ticks, [6], "Range 4 from its centre");
    let (_, ticks) = attacks(flat, guard, pk_at(257.0));
    assert_eq!(ticks, [] as [Tick; 0]);
}

/// `systems/controls/command_behaviors.md > AttackingObject` 2: the target must be beyond MinRange. No M1 unit has one,
/// so this checks the rule on a Peacekeeper's attack given a MinRange of 2 grid units. The ElevationModifier changes
/// the Range only.
#[test]
fn min_range() {
    let mut attrs = ObjectKind::Peacekeeper.def().unit.as_ref().unwrap().attack.unwrap();
    attrs.min_range = 2.0;
    let level = Elevation::Level(0);
    let high = Elevation::Level(1);
    assert!(!combat::within_range(&attrs, gu(2.0) - 0.5, level, level));
    assert!(combat::within_range(&attrs, gu(2.0), level, level));
    assert!(combat::within_range(&attrs, gu(3.0), level, level));
    assert!(!combat::within_range(&attrs, gu(3.0) + 0.5, level, level));
    assert!(
        !combat::within_range(&attrs, gu(2.0) - 0.5, high, level),
        "MinRange keeps its value"
    );
    assert!(combat::within_range(&attrs, gu(4.0), high, level));
}

/// `systems/combat.md > ValidTarget` 3. Every M1 unit is a ground unit; the Peacekeeper's attack is Ground, the Guard's
/// laser rifle Universal.
#[test]
fn target_domain() {
    use Domain::{Air, Ground, Underground};
    let table = [
        (TargetDomain::Ground, [true, false, false]),
        (TargetDomain::Air, [false, true, false]),
        (TargetDomain::Universal, [true, true, true]),
    ];
    for (attack, allowed) in table {
        let got = [Ground, Air, Underground].map(|d| combat::domain_allows(attack, d));
        assert_eq!(got, allowed, "{attack:?}");
    }
    for (kind, domain) in [
        (ObjectKind::Peacekeeper, TargetDomain::Ground),
        (ObjectKind::Guard, TargetDomain::Universal),
    ] {
        let unit = kind.def().unit.as_ref().unwrap();
        assert_eq!(unit.attack.as_ref().unwrap().target_domain, domain, "{kind:?}");
        assert_eq!(unit.base_def().domain, Ground);
    }
}

/// `core/vision.md > ElevationModifier`: +1 grid unit from higher ground, −1 from lower ground, by elevation level,
/// the height rounded down. A Peacekeeper one su below the top of the ramp (height 63/64, level 0) doesn't reach a
/// Guard on level 0 whose edge is 223 su from its centre (3.5 grid units); at the top (height exactly 1, level 1) it
/// does, and a step further too. (The Guard stands between the Peacekeeper's Range of 3 and its 4 from the higher
/// level; it fires back while the Peacekeeper is on level 0, which changes nothing here.)
#[test]
fn higher_ground_adds_one_grid_unit_from_the_exact_level() {
    let guard = (ObjectKind::Guard, Vec2::new(512.0 - 224.0 - GUARD_RADIUS, 96.0));
    let at = |x: f32| (ObjectKind::Peacekeeper, Vec2::new(x, 96.0));
    let (t, ticks) = attacks(RAMP, at(511.0), guard);
    assert_eq!(t.sim().map().elevation_level(Vec2::new(511.0, 96.0)), 0);
    assert_eq!(ticks, [] as [Tick; 0], "level 0: 3 grid units");
    let (t, ticks) = attacks(RAMP, at(512.0), guard);
    assert_eq!(t.sim().map().elevation_level(Vec2::new(512.0, 96.0)), 1);
    assert!(can_attack_now(&t));
    assert_eq!(ticks, [7], "level 1: 4 grid units");
    let (_, ticks) = attacks(RAMP, at(513.0), guard);
    assert_eq!(ticks, [7]);
}

/// The other way round: a Guard (Range 4) on level 0 reaches a Peacekeeper on the ramp, its edge 223 su (3.5 grid
/// units) from the Guard's centre, while it is on level 0, and not once it stands on level 1 (3 grid units). (Its hit
/// lands after its Aim of 3 ticks.)
#[test]
fn lower_ground_takes_one_grid_unit_off_from_the_exact_level() {
    let guard = (ObjectKind::Guard, Vec2::new(512.0 - PK_RADIUS - 224.0, 96.0));
    let at = |x: f32| (ObjectKind::Peacekeeper, Vec2::new(x, 96.0));
    let (_, ticks) = attacks(RAMP, guard, at(511.0));
    assert_eq!(ticks, [6], "equal levels: 4 grid units");
    let (t, ticks) = attacks(RAMP, guard, at(512.0));
    assert!(!can_attack_now(&t));
    assert_eq!(ticks, [] as [Tick; 0], "uphill: 3 grid units");
}

/// `systems/combat.md > FullyConnected > Melee`: melee attacks don't take the modifier (no M1 unit has one).
#[test]
fn melee_ignores_elevation() {
    let mut attrs = ObjectKind::Guard.def().unit.as_ref().unwrap().attack.unwrap();
    let (high, low) = (Elevation::Level(2), Elevation::Level(0));
    assert_eq!(combat::max_range(&attrs, high, low), gu(5.0));
    attrs.attack_type = AttackType::FullyConnected(FullyConnectedSubtype::Melee);
    assert_eq!(combat::max_range(&attrs, high, low), gu(4.0));
    assert_eq!(combat::max_range(&attrs, low, high), gu(4.0));
    // Air units are exempt, as attackers and as targets.
    attrs.attack_type = AttackType::FullyConnected(FullyConnectedSubtype::Ranged);
    assert_eq!(combat::max_range(&attrs, Elevation::Exempt, low), gu(4.0));
    assert_eq!(combat::max_range(&attrs, high, Elevation::Exempt), gu(4.0));
}

/// How often `attacker`, player 1's at (96, 96), a tile's centre, attacks or launches at `target`, player 2's, whose
/// edge is `reach` su east of that centre, in 128 ticks: both on Hold, each player of its unit's faction, and player 1
/// given `techs` in tick 1. Asserts that player 1 sees the target and that neither unit leaves its spot, so that only
/// the range decides.
fn opens_fire(attacker: ObjectKind, techs: &[Tech], target: ObjectKind, reach: f32) -> usize {
    let flat = RAMP.split("\n\n").next().unwrap();
    let mut builder = ScenarioBuilder::new(flat);
    for (player, kind) in [(P1, attacker), (P2, target)] {
        if let Some(faction) = kind.def().faction {
            builder = builder.faction(player, faction);
        }
    }
    // Half its box's width: an unturned Silhouette's west side, or a turned square's west corner at facing east, less
    // a thousandth of a space unit for that corner's rounding.
    let half = target
        .def()
        .half_extents()
        .unwrap_or_else(|| panic!("{target:?} is a unit"))
        .x;
    let at = Vec2::new(96.0, 96.0);
    let target_at = at + Vec2::new(reach + half - 1e-3, 0.0);
    let mut t = builder.start();
    for &tech in techs {
        t.grant_at(1, P1, tech);
    }
    t.spawn_unit_at(1, attacker, P1, at)
        .spawn_unit_at(1, target, P2, target_at)
        .order_at(2, P1, &[ATTACKER], OrderKind::Hold, false)
        .order_at(2, P2, &[TARGET], OrderKind::Hold, false)
        .run_until(2);
    let target_now = t.sim().object(TARGET).expect("the target");
    assert!(
        t.sim().vision().sees(P1, target_now),
        "{attacker:?} sees the {target:?} {reach} su away"
    );
    while t.sim().tick() < 128 {
        t.step();
        for (id, spot) in [(ATTACKER, at), (TARGET, target_at)] {
            if let Some(unit) = t.sim().object(id) {
                let tick = t.sim().tick();
                assert_eq!(
                    unit.pos, spot,
                    "{attacker:?} on a {target:?}: {id:?} stays put, tick {tick}"
                );
            }
        }
    }
    (t.events().iter())
        .filter(|(_, e)| {
            matches!(e, SimEvent::Attacked { attacker: shooter, .. } | SimEvent::ProjectileLaunched { shooter, .. }
                if *shooter == ATTACKER)
        })
        .count()
}

/// The range ladder (`systems/units.md > Infantry relationships > Base range and speed tiers`; the AttackAttributes of
/// each unit's doc; `factions/gdo/units/peacekeeper.md > Research upgrades`;
/// `factions/cults/structures/gunworks.md > Long Barrels`): each attacker opens fire on a target whose edge is its
/// Range away, and not on one 1 su further ([`opens_fire`]). The target is an unarmed Drone, or an unarmed Transporter
/// for the Slinger's missiles, which hit aircraft only: a HoverCraft, which holds still on Hold where a Glider circles.
/// Then the ladder, on the rows' own Ranges, each verified by its own run: the Rocketman out-ranges the Slinger
/// (Missile) by 1 grid unit and the Grenadier by 2.
#[test]
fn each_unit_opens_fire_at_its_range_and_not_further() {
    use ObjectKind::{
        Agent, AssaultBike, Demolisher, Drone, Grenadier, Guard, Gunner, Militant, Peacekeeper, RifleLegionnaire,
        Rocketman, SlingerMissile, SlingerRifle, Transporter,
    };
    let rows: [(ObjectKind, &[Tech], ObjectKind, f32); 14] = [
        (Peacekeeper, &[], Drone, 3.0),
        (Peacekeeper, &[Tech::ReinforcedBarrels], Drone, 4.0),
        (Rocketman, &[], Drone, 7.0),
        (Guard, &[], Drone, 4.0),
        (Agent, &[], Drone, 2.0),
        (Grenadier, &[], Drone, 5.0),
        (Militant, &[], Drone, 3.0),
        (Gunner, &[], Drone, 5.0),
        (Gunner, &[Tech::LongBarrels], Drone, 6.0),
        (RifleLegionnaire, &[], Drone, 4.0),
        (SlingerMissile, &[], Transporter, 6.0),
        (SlingerRifle, &[], Drone, 4.0),
        (AssaultBike, &[], Drone, 6.0),
        (Demolisher, &[], Drone, 8.0),
    ];
    let failures: Vec<String> = (rows.iter())
        .filter_map(|&(attacker, techs, target, range)| {
            let at = opens_fire(attacker, techs, target, gu(range));
            let beyond = opens_fire(attacker, techs, target, gu(range) + 1.0);
            let row =
                format!("{attacker:?} {techs:?} on a {target:?}, Range {range}: {at} at it, {beyond} 1 su further");
            (at == 0 || beyond > 0).then_some(row)
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
    let range = |attacker: ObjectKind| {
        let row = (rows.iter()).find(|&&(a, techs, ..)| a == attacker && techs.is_empty());
        row.expect("a row").3
    };
    assert_eq!(range(Rocketman) - range(SlingerMissile), 1.0);
    assert_eq!(range(Rocketman) - range(Grenadier), 2.0);
}
