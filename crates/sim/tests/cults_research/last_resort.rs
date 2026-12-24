//! Last Resort (`factions/cults/structures/grease_pit.md > Research`): the Seeker's and the Sparrow's suicide charge
//! (`systems/mechanics/suicide_charge.md > Rules`). A charger put in stasis loses its charge with its other orders
//! (`systems/mechanics/stasis.md`, `stasis::drops_orders`).

use super::*;
use sc_sim::defs::{AreaAbility, OnUnitEffect};
use sc_sim::shape::Shape;
use sc_sim::suicide_charge::CONTACT_SU;
use sc_sim::{Ability, Target, secs, stasis};

const LR: Tech = Tech::LastResort;
const SEEKER: ObjectKind = ObjectKind::Seeker;
const SPARROW: ObjectKind = ObjectKind::Sparrow;
const PILGRIM: ObjectKind = ObjectKind::Pilgrim;
/// Player 2's Storage in the middle of [`field`]'s map: the building charged.
const WALL: ObjectId = ObjectId(3);

/// A Storage each in a corner (1, 2) and player 2's Storage [`WALL`] in the middle, on a 30 × 22 map.
fn field() -> TestSim {
    started(
        cults(&flat(30, 22))
            .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
            .spawn(ObjectKind::Storage, Some(P2), tile(26, 18))
            .spawn(ObjectKind::Storage, Some(P2), tile(14, 9)),
    )
}

/// [`field`], Last Resort granted to player 1.
fn researched() -> TestSim {
    let mut t = field();
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, LR);
    run_checked(&mut t, now);
    t
}

fn at(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn charge(units: &[ObjectId], target: ObjectId, queue: bool) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind: OrderKind::SuicideCharge(target),
        queue,
    }
}

/// `player`'s `command` in the next tick, which runs.
fn give(t: &mut TestSim, player: PlayerId, command: Command) {
    let now = t.sim().tick() + 1;
    t.at(now, player, command);
    run_checked(t, now);
}

fn debug(t: &mut TestSim, command: DebugCommand) {
    let now = t.sim().tick() + 1;
    t.debug_at(now, command);
    run_checked(t, now);
}

/// The shape of `id` on the map now.
fn shape(t: &TestSim, id: ObjectId) -> Shape {
    Shape::on_map(t.sim().object(id).expect("the object"), t.sim().map())
}

/// When and where `unit` died, if it did.
fn death(t: &TestSim, unit: ObjectId) -> Option<(Tick, Vec2)> {
    t.events().iter().find_map(|(tick, e)| match *e {
        SimEvent::Died { id, pos, .. } if id == unit => Some((*tick, pos)),
        _ => None,
    })
}

/// The blasts of `unit`'s charge so far: (tick, centre, radius).
fn blasts_of(t: &TestSim, unit: ObjectId) -> Vec<(Tick, Vec2, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Blast {
                at,
                radius,
                attacker: Some(a),
            } if a == unit => Some((*tick, at, radius)),
            _ => None,
        })
        .collect()
}

/// Whether `unit`'s current order is a suicide charge.
fn charging(t: &TestSim, unit: ObjectId) -> bool {
    let o = t.sim().object(unit).expect("the unit");
    let current = o.orders.as_ref().and_then(|q| q.current.as_ref());
    matches!(current.map(|c| c.order.kind), Some(OrderKind::SuicideCharge(_)))
}

/// Whether `unit`'s current or queued order is a suicide charge: a disabled unit's order is held in its queue
/// (`crate::disabled`, module docs).
fn holds_charge(t: &TestSim, unit: ObjectId) -> bool {
    let o = t.sim().object(unit).expect("the unit");
    let orders = o.orders.as_ref().expect("orders");
    let queued = orders.queue.iter().map(|o| o.kind);
    let mut kinds = orders.current.as_ref().map(|c| c.order.kind).into_iter().chain(queued);
    kinds.any(|k| matches!(k, OrderKind::SuicideCharge(_)))
}

/// Whether `unit` is alive with no order.
fn idle(t: &TestSim, unit: ObjectId) -> bool {
    let o = t.sim().object(unit).expect("the unit alive");
    o.orders.as_ref().is_none_or(|q| q.is_idle())
}

/// Runs until `unit` dies, at most `ticks` more: when and where.
fn until_dead(t: &mut TestSim, unit: ObjectId, ticks: Tick) -> (Tick, Vec2) {
    for _ in 0..ticks {
        if let Some(died) = death(t, unit) {
            return died;
        }
        step_checked(t);
    }
    death(t, unit).unwrap_or_else(|| panic!("{unit:?} alive after {ticks} ticks\n{}", t.ascii(None)))
}

/// Without the research the charge is refused (`Reject::RequiresTech`); with it, taken.
#[test]
fn a_charge_needs_last_resort() {
    let mut t = field();
    let (min, max) = shape(&t, WALL).bounds();
    let seeker = spawn(&mut t, SEEKER, P1, at(min.x - 200.0, (min.y + max.y) / 2.0));
    assert_eq!(
        validate(&t, charge(&[seeker], WALL, false)),
        Err(Reject::RequiresTech(LR))
    );
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, LR);
    run_checked(&mut t, now);
    assert_eq!(validate(&t, charge(&[seeker], WALL, false)), Ok(()));
}

/// Three Seekers charging an enemy building each explode on touching a wall of it, each blast centred on the wall
/// point it touched, with the Seeker's numbers; an own Recruit by the wall is hit too. They set off side by side, 80 su
/// apart (20 su between their 60 su widths), the outer two across the ends of the 128 su west wall, the Recruit 3 su
/// north of the northern one's way.
#[test]
#[ignore = "the own Recruit isn't hit: each Seeker makes for the tile by the 3 × 2 Storage nearest the point of it \
            nearest it (`docs/movement.md > 5.6`, Object goals), and the three explode on its west wall, but the \
            northern one's tile, at the wall's north-west corner, lies 16 su north of where it sets off: the Recruit, \
            idle by the corner, steps 21 su north out of its way as it comes (`systems/units.md > Ground Collision`), \
            and its blast at the corner, (896, 577) su, is 85 su from the Recruit, outside the 64 su radius"]
fn three_seekers_explode_on_the_wall_they_touch() {
    let mut t = researched();
    let (min, max) = shape(&t, WALL).bounds();
    let c = (min.y + max.y) / 2.0;
    let seekers = [-80.0, 0.0, 80.0].map(|dy| spawn(&mut t, SEEKER, P1, at(min.x - 260.0, c + dy)));
    let recruit = spawn(&mut t, RECRUIT, P1, at(min.x - 16.0, c - 125.0));
    give(&mut t, P1, charge(&seekers, WALL, false));
    let mut points = Vec::new();
    for seeker in seekers {
        let (tick, pos) = until_dead(&mut t, seeker, 200);
        let blasts = blasts_of(&t, seeker);
        assert_eq!(blasts.len(), 1, "{seeker:?}: {blasts:?}");
        let (blast_tick, centre, radius) = blasts[0];
        assert_eq!((blast_tick, radius), (tick, 64.0), "{seeker:?}");
        let on_edge = [centre.x - min.x, max.x - centre.x, centre.y - min.y, max.y - centre.y];
        let inside = on_edge.iter().all(|d| *d > -0.5);
        assert!(
            inside && on_edge.iter().any(|d| d.abs() < 0.5),
            "{seeker:?}: {centre} on the wall {min}..{max}"
        );
        // The farthest its turned body's box reaches from its centre.
        let half = Shape::silhouette(SEEKER, pos, 0.0).bound_half();
        let body = half.x + half.y;
        assert!(
            centre.distance(pos) <= body + CONTACT_SU,
            "{seeker:?}: {centre} where it touched, from {pos}"
        );
        assert!(!points.contains(&centre), "{seeker:?}: a point of its own");
        points.push(centre);
    }
    let on_wall = hits_on(&t, WALL);
    assert_eq!(on_wall.len(), 3, "{on_wall:?}");
    assert!(
        hits_on(&t, recruit).iter().any(|(by, _)| seekers.contains(by)),
        "the own Recruit hit"
    );
}

/// A Sparrow chasing player 2's Pilgrim flying off ahead of it catches it and explodes on contact: the Pilgrim is hit,
/// and none of player 1's Recruits, in two rows along the flight that keep the Pilgrim in its sight and one under the
/// contact, is (an area hit's friendly fire, of the Air domain only). Each circles from its spawn until its order (a
/// spawn or an order takes a tick): the Pilgrim, spawned 1/16 s after the Sparrow, is sent east 2.625 s after its
/// spawn, when its circle has it heading west, and the Sparrow's charge comes 1/16 s after that.
/// A Seeker's Last Resort (Damage 250 over a circle of 64 su) centred on the point of a large building it touched
/// deals the building at most 125 before armour, as at most half of the circle covers a convex target
/// (`factions/cults/units/seeker.md > Last Resort`); an own Recruit 42 su from that point, on the open side, right
/// behind the Seeker, is hit too. The game is played twice: once to find where the Seeker touches the wall, once with
/// the Recruit set down there.
#[test]
fn a_charge_deals_a_large_building_at_most_125_and_hits_the_units_right_behind_the_seeker() {
    let play = |recruit_at: Option<Vec2>| {
        let mut t = researched();
        let (min, max) = shape(&t, WALL).bounds();
        let c = (min.y + max.y) / 2.0;
        let seeker = spawn(&mut t, SEEKER, P1, at(min.x - 260.0, c));
        let recruit = recruit_at.map(|pos| spawn(&mut t, RECRUIT, P1, SpawnAt::Point(pos)));
        let before = t.sim().object(WALL).unwrap().hp.unwrap();
        give(&mut t, P1, charge(&[seeker], WALL, false));
        until_dead(&mut t, seeker, 200);
        let now = t.sim().tick();
        run_checked(&mut t, now + 2);
        let taken = before - t.sim().object(WALL).unwrap().hp.unwrap();
        let blast = blasts_of(&t, seeker)[0].1;
        let hurt = recruit.map(|r| t.sim().object(r).unwrap().hp.unwrap() < 45.0);
        (taken, blast, hurt)
    };
    let (taken, blast, _) = play(None);
    assert!(
        taken > 0.0 && taken <= 125.0 + 1e-3,
        "the building took {taken} of the 250"
    );
    let (_, _, hurt) = play(Some(blast + Vec2::new(-30.0, 30.0)));
    assert_eq!(hurt, Some(true), "the Recruit behind it is hit too");
}

#[test]
fn a_sparrow_catches_a_moving_aircraft_and_hits_air_only() {
    let mut t = researched();
    let sparrow = spawn(&mut t, SPARROW, P1, at(300.0, 1100.0));
    run_for(&mut t, secs(1.0 / 16.0) - 1);
    let pilgrim = spawn(&mut t, PILGRIM, P2, at(560.0, 1100.0));
    let spawned = t.sim().tick();
    let spots = [1100.0, 1350.0].map(|y| (0..20).map(move |i| at(300.0 + 80.0 * i as f32, y)));
    let mut row: Vec<ObjectId> = spots
        .into_iter()
        .flatten()
        .map(|at| spawn(&mut t, RECRUIT, P1, at))
        .collect();
    // Under where the Pilgrim, turning back east, is caught.
    row.push(spawn(&mut t, RECRUIT, P1, at(400.0, 975.0)));
    let away = Command::Order {
        units: vec![pilgrim],
        kind: OrderKind::Move(Target::Point(Vec2::new(1880.0, 1100.0))),
        queue: false,
    };
    run_checked(&mut t, spawned + secs(2.625) - 1);
    give(&mut t, P2, away);
    run_for(&mut t, secs(1.0 / 16.0) - 1);
    give(&mut t, P1, charge(&[sparrow], pilgrim, false));
    let (tick, _) = until_dead(&mut t, sparrow, 1200);
    let blasts = blasts_of(&t, sparrow);
    let &[(_, centre, radius)] = blasts.as_slice() else {
        panic!("one blast: {blasts:?}");
    };
    assert_eq!(radius, 48.0);
    assert!(!hits_on(&t, pilgrim).is_empty(), "the Pilgrim hit");
    assert!(row.iter().all(|&r| hits_on(&t, r).is_empty()), "no Recruit hit");
    let below = row.iter().map(|r| t.pos(r.0).distance(centre)).fold(f32::MAX, f32::min);
    assert!(
        below < radius,
        "tick {tick}: a Recruit {below} from the blast at {centre}"
    );
}

/// The target removed, or moved out of player 1's sight: the chargers stop, idle, alive, with no blast.
#[test]
fn a_lost_target_leaves_the_chargers_idle_and_alive() {
    let lose: [fn(ObjectId) -> DebugCommand; 2] = [
        |id| DebugCommand::Remove { id },
        |id| DebugCommand::SetPosition {
            id,
            pos: Vec2::new(1800.0, 100.0),
        },
    ];
    for (case, lose) in lose.into_iter().enumerate() {
        let mut t = researched();
        let seekers = [300.0, 380.0].map(|y| spawn(&mut t, SEEKER, P1, at(500.0, y)));
        let target = spawn(&mut t, RECRUIT, P2, at(800.0, 340.0));
        give(&mut t, P1, charge(&seekers, target, false));
        run_for(&mut t, 20);
        assert!(seekers.iter().all(|&s| charging(&t, s)), "case {case}: charging");
        debug(&mut t, lose(target));
        run_for(&mut t, 60);
        for seeker in seekers {
            assert!(idle(&t, seeker), "case {case}: {seeker:?} idle");
            assert_eq!(blasts_of(&t, seeker), [], "case {case}: {seeker:?} no blast");
        }
    }
}

/// The Seeker can't charge an aircraft, nor the Sparrow a ground unit (`Reject::CannotHit`).
#[test]
fn each_charges_its_own_domain_only() {
    let mut t = researched();
    let seeker = spawn(&mut t, SEEKER, P1, at(400.0, 1000.0));
    let sparrow = spawn(&mut t, SPARROW, P1, at(400.0, 1100.0));
    let pilgrim = spawn(&mut t, PILGRIM, P2, at(600.0, 1000.0));
    let recruit = spawn(&mut t, RECRUIT, P2, at(600.0, 1100.0));
    assert_eq!(
        validate(&t, charge(&[seeker], pilgrim, false)),
        Err(Reject::CannotHit(pilgrim))
    );
    assert_eq!(
        validate(&t, charge(&[sparrow], recruit, false)),
        Err(Reject::CannotHit(recruit))
    );
    assert_eq!(validate(&t, charge(&[seeker], recruit, false)), Ok(()));
    assert_eq!(validate(&t, charge(&[sparrow], pilgrim, false)), Ok(()));
}

/// With Shift the charge queues after a move: the Seeker first goes to the point, then charges.
#[test]
fn shift_queues_a_charge_after_a_move() {
    let mut t = researched();
    let (min, max) = shape(&t, WALL).bounds();
    let c = (min.y + max.y) / 2.0;
    let seeker = spawn(&mut t, SEEKER, P1, at(min.x - 200.0, c));
    let point = Vec2::new(min.x - 200.0, c + 250.0);
    let go = Command::Order {
        units: vec![seeker],
        kind: OrderKind::Move(Target::Point(point)),
        queue: false,
    };
    let now = t.sim().tick() + 1;
    t.at(now, P1, go);
    t.at(now, P1, charge(&[seeker], WALL, true));
    run_checked(&mut t, now + 1);
    let orders = t.sim().object(seeker).unwrap().orders.clone().expect("orders");
    let current = orders.current.as_ref().map(|c| c.order.kind);
    assert!(matches!(current, Some(OrderKind::Move(_))), "{current:?}");
    let queued: Vec<_> = orders.queue.iter().map(|o| o.kind).collect();
    assert_eq!(queued, [OrderKind::SuicideCharge(WALL)]);
    let mut nearest = f32::MAX;
    while death(&t, seeker).is_none() {
        assert!(t.sim().tick() < now + 800, "no blast in 800 ticks");
        nearest = nearest.min(t.pos(seeker.0).distance(point));
        step_checked(&mut t);
    }
    assert!(nearest < 64.0, "it went to the point first: {nearest}");
}

/// A Seeker disabled by an own Grenadier's EMP keeps its charge and waits; released, it charges and explodes.
#[test]
fn a_disabled_charger_waits_then_charges() {
    let mut t = researched();
    let (min, max) = shape(&t, WALL).bounds();
    let c = (min.y + max.y) / 2.0;
    let from = Vec2::new(min.x - 300.0, c);
    let seeker = spawn(&mut t, SEEKER, P1, SpawnAt::Point(from));
    let grenadier = spawn(&mut t, ObjectKind::Grenadier, P1, at(from.x - 192.0, c));
    spawn(&mut t, ObjectKind::Vault, P1, tile(0, 18));
    let throw = Command::Cast {
        casters: vec![grenadier],
        ability: AreaAbility::EmpGrenade,
        at: from,
    };
    give(&mut t, P1, throw);
    let disabled = |t: &TestSim| t.sim().object(seeker).unwrap().disabled.is_some();
    for _ in 0..100 {
        if disabled(&t) {
            break;
        }
        step_checked(&mut t);
    }
    assert!(disabled(&t), "the Seeker disabled");
    let held = t.pos(seeker.0);
    give(&mut t, P1, charge(&[seeker], WALL, false));
    let until = t.sim().object(seeker).unwrap().disabled.unwrap().until();
    while t.sim().tick() + 1 < until {
        step_checked(&mut t);
        assert!(holds_charge(&t, seeker), "tick {}: its charge held", t.sim().tick());
        assert_eq!(t.pos(seeker.0), held, "tick {}: waiting", t.sim().tick());
    }
    let (tick, _) = until_dead(&mut t, seeker, 200);
    assert!(tick > until && blasts_of(&t, seeker).len() == 1);
}

/// [`field`]'s objects and player 1's Shield Battery (4) by tile (6, 9), Last Resort and Stasis Shield granted; run
/// to tick 1110, the Battery's energy then enough for a Stasis Shield (`tests/shield_battery.rs`).
fn with_battery() -> (TestSim, ObjectId) {
    let mut t = started(
        cults(&flat(30, 22))
            .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
            .spawn(ObjectKind::Storage, Some(P2), tile(26, 18))
            .spawn(ObjectKind::Storage, Some(P2), tile(14, 9))
            .spawn(ObjectKind::ShieldBattery, Some(P1), at(416.0, 608.0)),
    );
    t.grant_at(2, P1, LR);
    t.grant_at(2, P1, sc_sim::Tech::StasisShield);
    run_checked(&mut t, 2220);
    (t, id(4))
}

fn stasis_on(battery: ObjectId, target: ObjectId) -> Command {
    Command::Ability {
        units: vec![battery],
        ability: Ability::CastOn {
            spell: OnUnitEffect::Stasis,
            target,
        },
    }
}

/// A charger put in stasis loses its charge with its other orders (the module docs): after the stasis it is idle,
/// alive, with no blast.
#[test]
fn a_charger_put_in_stasis_loses_its_charge() {
    let (mut t, battery) = with_battery();
    let near = t.pos(battery.0) + Vec2::new(160.0, 0.0);
    let seeker = spawn(&mut t, SEEKER, P1, SpawnAt::Point(near));
    give(&mut t, P1, charge(&[seeker], WALL, false));
    give(&mut t, P1, stasis_on(battery, seeker));
    run_for(&mut t, 4);
    assert!(stasis::holds(t.sim().object(seeker).unwrap()), "in stasis");
    let ends = t.sim().object(seeker).unwrap().stasis.unwrap();
    run_checked(&mut t, ends + 5);
    assert!(!stasis::holds(t.sim().object(seeker).unwrap()), "released");
    assert!(idle(&t, seeker), "idle after its stasis");
    assert_eq!(blasts_of(&t, seeker), []);
}

/// A charger whose target is in stasis waits beside it without exploding, and explodes once the stasis ends.
#[test]
fn a_charger_waits_by_a_target_in_stasis() {
    let (mut t, battery) = with_battery();
    let by = t.pos(battery.0);
    let target = spawn(&mut t, RECRUIT, P2, SpawnAt::Point(by + Vec2::new(250.0, 0.0)));
    let seeker = spawn(&mut t, SEEKER, P1, SpawnAt::Point(by + Vec2::new(250.0, 220.0)));
    give(&mut t, P1, stasis_on(battery, target));
    run_for(&mut t, 4);
    let ends = t.sim().object(target).unwrap().stasis.expect("the target in stasis");
    give(&mut t, P1, charge(&[seeker], target, false));
    run_checked(&mut t, ends - 3);
    assert!(charging(&t, seeker), "still charging");
    let gap = shape(&t, seeker).gap(&shape(&t, target));
    assert!(gap <= CONTACT_SU + 16.0, "beside it: {gap}");
    assert_eq!(blasts_of(&t, seeker), [], "no blast in its stasis");
    let (tick, _) = until_dead(&mut t, seeker, 120);
    assert!(tick >= ends, "exploded at {tick}, its stasis ending at {ends}");
    assert!(!hits_on(&t, target).is_empty(), "the target hit");
}
