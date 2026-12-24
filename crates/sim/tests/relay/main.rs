//! The Relay (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`, `crate::relay`), through
//! the gate, with the real units: two deployed Laser Batteries, a chain of three Prisms 7.5 grid units apart, a Prism
//! off it, and a Peacekeeper 5 grid units past the chain's end.
//! - the gate: the chain's end can be targeted, the Prism off it can't, and nothing can with a Battery out of reach;
//! - the armed Prism hits the Peacekeeper, each surge the sum of the Batteries' own, each Battery's charge falling;
//!   the Batteries never fire on their own, and take no order but Stop and Relay;
//! - Amplify while relaying, with an active target and without one;
//! - a broken chain, by a Prism destroyed or a link out of range, ends the relay;
//! - directing: an Attack on an armed Prism holds over its picks, and a Prism that isn't armed refuses one.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject,
    SimConfig, SimEvent, SpawnAt, Tech, Tick, Vec2, energy, gu, relay,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const A: ObjectId = ObjectId(1);
const B: ObjectId = ObjectId(2);
const PRISM_1: ObjectId = ObjectId(3);
const PRISM_2: ObjectId = ObjectId(4);
const PRISM_3: ObjectId = ObjectId(5);
const OFF: ObjectId = ObjectId(6);
const PK: ObjectId = ObjectId(7);
const FAR: ObjectId = ObjectId(8);
const Y: f32 = 960.0;

fn field() -> TestSim {
    let flat = vec![".".repeat(60); 30].join("\n");
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let prism = |b: ScenarioBuilder, x: f32, y: f32| b.spawn(ObjectKind::Prism, Some(P1), at(x, y));
    let mut b = ScenarioBuilder::new(&flat)
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .config(SimConfig::DEBUG)
        .spawn(ObjectKind::LaserBatteryDeployed, Some(P1), at(640.0, Y))
        .spawn(ObjectKind::LaserBatteryDeployed, Some(P1), at(640.0, Y + 128.0));
    for x in [960.0, 1440.0, 1920.0] {
        b = prism(b, x, Y);
    }
    b = prism(b, 3200.0, 300.0);
    b = b.spawn(ObjectKind::Peacekeeper, Some(P2), at(1920.0 + gu(5.0), Y));
    b = b.spawn(ObjectKind::LaserBatteryDeployed, Some(P1), at(640.0, 1800.0));
    let mut t = b.start();
    t.run_until(1);
    t
}

fn gate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn give(t: &mut TestSim, command: Command) {
    assert_eq!(gate(t, command.clone()), Ok(()), "{command:?}");
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, command);
    t.step();
}

fn order(units: &[ObjectId], kind: OrderKind) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind,
        queue: false,
    }
}

fn relay_to(prism: ObjectId) -> Command {
    order(&[A, B], OrderKind::Relay { prism })
}

fn amplify() -> Command {
    Command::Ability {
        units: vec![A, B],
        ability: Ability::Amplify,
    }
}

fn charge(t: &TestSim, id: ObjectId) -> f32 {
    energy::of(t.sim().object(id).unwrap()).unwrap().0
}

fn lock(t: &TestSim, id: ObjectId) -> Option<relay::Relay> {
    t.sim().object(id).and_then(|o| o.relay.clone())
}

/// The hits of the tick just run, as (attacker, target, damage).
fn hits(t: &TestSim) -> Vec<(ObjectId, ObjectId, f32)> {
    (t.sim().events().iter())
        .filter_map(|e| match *e {
            SimEvent::Hit {
                attacker,
                target,
                damage,
                ..
            } => Some((attacker, target, damage)),
            _ => None,
        })
        .collect()
}

/// Runs until the armed chain's end hits, at most `ticks` ticks: the damage of its hit.
fn next_hit(t: &mut TestSim, ticks: Tick) -> f32 {
    for _ in 0..ticks {
        t.step();
        let all = hits(t);
        assert!(
            all.iter().all(|hit| hit.0 != A && hit.0 != B),
            "the Batteries never fire on their own: {all:?}"
        );
        if let Some(hit) = all.iter().find(|hit| hit.0 == PRISM_3) {
            assert_eq!(hit.1, PK);
            return hit.2;
        }
    }
    panic!("no hit in {ticks} ticks");
}

/// The surge of a Battery holding `charge`, its normal draw of 10 or less, by its own def.
fn surge(charge: f32) -> f32 {
    3.877_982_4 * libm::powf(charge.min(10.0), 2.0 / 3.0)
}

/// Player 1's deployed Battery (1) at (640, [`Y`]) and its Prisms (2 on) at `prisms`, on flat ground.
fn lone(prisms: &[Vec2]) -> TestSim {
    let flat = vec![".".repeat(60); 30].join("\n");
    let mut b = ScenarioBuilder::new(&flat)
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(
            ObjectKind::LaserBatteryDeployed,
            Some(P1),
            SpawnAt::Point(Vec2::new(640.0, Y)),
        );
    for &at in prisms {
        b = b.spawn(ObjectKind::Prism, Some(P1), SpawnAt::Point(at));
    }
    let mut t = b.start();
    t.run_until(1);
    t
}

/// A Battery reaches a Prism within its deployed weapon's Range, 7 grid units, from its centre to the Prism's shape
/// (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only) > The relay`; `systems/combat.md >
/// Range Measurement`). The Prism's Silhouette is 40x40: a Prism east of it whose centre is 7 GU and 14 su away has its
/// near edge within 7 GU of the Battery's centre; one south whose centre is 7 GU and 58 su away is beyond.
#[test]
fn a_prism_whose_edge_is_within_7_gu_of_the_battery_centre_is_in_reach_though_its_centre_is_farther() {
    let t = lone(&[
        Vec2::new(640.0 + gu(7.0) + 14.0, Y),
        Vec2::new(640.0, Y + gu(7.0) + 58.0),
    ]);
    let relay = |prism| order(&[A], OrderKind::Relay { prism });
    assert_eq!(
        gate(&t, relay(ObjectId(2))),
        Ok(()),
        "its edge within 7 GU of the centre"
    );
    let far = ObjectId(3);
    assert_eq!(gate(&t, relay(far)), Err(Reject::RelayUnreachable(far)), "beyond 7 GU");
}

/// Precision Collimators (`factions/syndicate/structures/optics_lab.md > Research`,
/// `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only) > Placeholder stats`): its researcher's
/// Prisms link at 9 grid units, centre to centre, at once, but a Battery's reach is its weapon's Range still. The first
/// Prism (2) 5 GU east of the Battery; one (3) 9 GU east of that, one (4) 9.5 GU south of it, and one (5) 9 GU and 22
/// su from the Battery's centre to its edge, north. The other player's research changes nothing.
#[test]
fn precision_collimators_link_prisms_at_9_gu_and_leave_the_battery_s_reach() {
    let first = Vec2::new(640.0 + gu(5.0), Y);
    let mut t = lone(&[
        first,
        first + Vec2::new(gu(9.0), 0.0),
        first + Vec2::new(0.0, gu(9.5)),
        Vec2::new(640.0, Y - gu(9.0) - 42.0),
    ]);
    let ids = |ids: &[u32]| ids.iter().map(|&n| ObjectId(n)).collect::<Vec<_>>();
    let targets = |t: &TestSim| t.sim().relay_targets(P1, &[A]);
    assert_eq!(targets(&t), ids(&[2]), "8 GU between Prisms");
    let grant = |t: &mut TestSim, player: PlayerId| {
        let tick = t.sim().tick() + 1;
        t.grant_at(tick, player, Tech::PrecisionCollimators);
        t.run_until(tick);
    };
    grant(&mut t, P2);
    assert_eq!(targets(&t), ids(&[2]), "not the other player's research");
    grant(&mut t, P1);
    assert_eq!(
        targets(&t),
        ids(&[2, 3]),
        "9 GU yes, 9.5 GU no, and the Battery's reach unchanged"
    );
    give(&mut t, order(&[A], OrderKind::Relay { prism: ObjectId(3) }));
    assert_eq!(
        lock(&t, A),
        Some(relay::Relay::Lock(ids(&[2, 3]))),
        "the chain locks at 9 GU"
    );
}

/// Each Battery picks the farther Prism that leads to the target over a nearer one off the chain (`> The relay`).
#[test]
fn the_battery_locks_onto_its_nearest_prism_that_leads_to_the_target() {
    let (on, end) = (ObjectId(3), ObjectId(4));
    let prisms = [-3.0, 6.0, 12.0].map(|x| Vec2::new(640.0 + gu(x), Y));
    let mut t = lone(&prisms);
    give(&mut t, order(&[A], OrderKind::Relay { prism: end }));
    assert_eq!(lock(&t, A), Some(relay::Relay::Lock(vec![on, end])));
}

#[test]
fn the_end_of_the_chain_can_be_targeted_and_a_prism_off_it_cannot() {
    let t = field();
    for prism in [PRISM_1, PRISM_2, PRISM_3] {
        assert_eq!(gate(&t, relay_to(prism)), Ok(()), "every Prism of the chain");
    }
    assert_eq!(gate(&t, relay_to(PRISM_3)), Ok(()));
    assert_eq!(gate(&t, relay_to(OFF)), Err(Reject::RelayUnreachable(OFF)));
    assert_eq!(gate(&t, relay_to(PK)), Err(Reject::RelayUnreachable(PK)));
    let with_far = order(&[A, FAR], OrderKind::Relay { prism: PRISM_1 });
    assert_eq!(
        gate(&t, with_far),
        Err(Reject::RelayUnreachable(PRISM_1)),
        "a Battery with no Prism in reach"
    );
    let prisms = order(&[PRISM_1], OrderKind::Relay { prism: PRISM_3 });
    assert_eq!(gate(&t, prisms), Err(Reject::LacksAbility));
}

#[test]
fn the_armed_prism_fires_the_sum_of_the_batteries_surges() {
    let mut t = field();
    give(&mut t, relay_to(PRISM_3));
    assert_eq!(lock(&t, A), Some(relay::Relay::Lock(vec![PRISM_1, PRISM_2, PRISM_3])));
    assert_eq!(lock(&t, PRISM_3), Some(relay::Relay::Armed(vec![A, B])));
    // Locked in: no other order but Stop and Relay.
    assert_eq!(gate(&t, order(&[A, B], OrderKind::Hold)), Err(Reject::Relaying));
    assert_eq!(gate(&t, relay_to(PRISM_2)), Ok(()));
    let (a, b) = (charge(&t, A), charge(&t, B));
    let damage = next_hit(&mut t, 80);
    let armor = 1.0;
    assert!((damage - (surge(a) + surge(b) - armor)).abs() < 0.05, "{damage}");
    assert!(charge(&t, A) < a && charge(&t, B) < b, "each Battery's charge falls");
    let first = t.sim().tick();
    let damage = next_hit(&mut t, 40);
    assert!(
        (damage - (2.0 * surge(10.0) - armor)).abs() < 0.05,
        "the next surge, 32 frames on: {damage}"
    );
    assert_eq!(
        t.sim().tick() - first,
        32,
        "the Batteries' cycle, a surge every 32 frames"
    );
    give(&mut t, order(&[A, B], OrderKind::Stop));
    t.step();
    assert_eq!((lock(&t, A), lock(&t, PRISM_3)), (None, None), "Stop ends the relay");
    assert!(t.sim().object(PRISM_3).unwrap().attack.is_none(), "disarmed");
}

/// The armed Prism carries its Batteries' Laser Weapons (`factions/syndicate/units/laser_battery.md > Relay (ability,
/// deployed only)`, `crate::surge`): its surge is the sum of theirs at their owner's level. Another player's levels
/// count for none of them: their sum as without research; then at their owner's level 1, 3 more each.
#[test]
fn the_armed_prism_carries_its_batteries_laser_weapons() {
    let mut t = field();
    let grant = |t: &mut TestSim, player: PlayerId, tech: Tech| {
        let tick = t.sim().tick() + 1;
        t.grant_at(tick, player, tech);
        t.run_until(tick);
    };
    for tech in [Tech::LaserWeaponsL1, Tech::LaserWeaponsL2, Tech::LaserWeaponsL3] {
        grant(&mut t, P2, tech);
    }
    give(&mut t, relay_to(PRISM_3));
    let armor = 1.0;
    let full = 18.0;
    let damage = next_hit(&mut t, 80);
    assert!(
        (damage - (2.0 * full - armor)).abs() < 1e-4,
        "as without research: {damage}"
    );
    grant(&mut t, P1, Tech::LaserWeaponsL1);
    let damage = next_hit(&mut t, 40);
    assert!(
        (damage - (2.0 * (full + 3.0) - armor)).abs() < 1e-4,
        "3 more each: {damage}"
    );
}

#[test]
fn amplify_needs_the_armed_prism_to_have_a_target() {
    let mut t = field();
    give(&mut t, relay_to(PRISM_2));
    assert_eq!(
        gate(&t, amplify()),
        Err(Reject::NoRelayTarget),
        "nothing within 6 GU of the middle Prism"
    );
    give(&mut t, relay_to(PRISM_3));
    next_hit(&mut t, 80);
    let (a, b) = (charge(&t, A), charge(&t, B));
    give(&mut t, amplify());
    let damage = next_hit(&mut t, 40);
    let whole = |charge: f32| 4.0 * libm::powf(charge, 2.0 / 3.0);
    assert!(
        damage > whole(a) + whole(b) - 3.0,
        "every Battery's whole charge: {damage}"
    );
    assert!(charge(&t, A) < 2.0 && charge(&t, B) < 2.0);
}

#[test]
fn a_broken_chain_ends_the_relay() {
    // A Prism on it destroyed.
    let mut t = field();
    give(&mut t, relay_to(PRISM_3));
    give(&mut t, Command::Debug(DebugCommand::Remove { id: PRISM_2 }));
    t.step();
    assert_eq!((lock(&t, A), lock(&t, B), lock(&t, PRISM_3)), (None, None, None));
    let current = |t: &TestSim, id| t.sim().object(id).unwrap().orders.as_ref().unwrap().current.clone();
    assert!(current(&t, A).is_none(), "the order ends");
    assert_eq!(
        gate(&t, order(&[A], OrderKind::Hold)),
        Ok(()),
        "back to its deployed behaviour"
    );
    // A link out of range: the middle Prism thrusts 3 GU north, 8.08 GU from both neighbours.
    let mut t = field();
    give(&mut t, relay_to(PRISM_3));
    let north = Vec2::new(1440.0, Y - gu(10.0));
    give(&mut t, order(&[PRISM_2], OrderKind::Thrust(north)));
    for _ in 0..40 {
        t.step();
    }
    assert_eq!((lock(&t, A), lock(&t, PRISM_3)), (None, None));
}

#[test]
fn an_attack_directs_the_armed_prism_and_one_unarmed_refuses_it() {
    let mut t = field();
    assert_eq!(
        gate(&t, order(&[PRISM_3], OrderKind::Attack(PK))),
        Err(Reject::CannotAttack)
    );
    give(&mut t, relay_to(PRISM_3));
    give(&mut t, order(&[PRISM_3], OrderKind::Attack(PK)));
    let current = t
        .sim()
        .object(PRISM_3)
        .unwrap()
        .orders
        .as_ref()
        .unwrap()
        .current
        .clone();
    assert_eq!(current.map(|active| active.order.kind), Some(OrderKind::Attack(PK)));
    assert!(next_hit(&mut t, 80) > 0.0, "it fires at the target it was given");
}
