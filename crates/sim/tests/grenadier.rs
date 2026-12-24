//! The Grenadier in play (`factions/syndicate/units/grenadier.md`), with its own numbers, through the gate (the
//! mechanics, with a test thrower of fixed numbers, are `sc_sim::combat`'s tests): its grenade visibly arcs about
//! 2 s to a target 4 GU away, and a target that keeps walking escapes; its rate of fire; and a blast of 75 over a
//! hidden 2x2 expansion with PointArmor 6 deals its area minimum, and what its thrower's owner learns of the expansion:
//! nothing; and the Tunnel Network, which it walks into and is ejected from as infantry. Its training at the Hideout,
//! behind a Chemical Plant, is in `tests/prerequisites/`.
//!
//! Every test runs under the invariants of `TestSim`.

use std::f32::consts::PI;

use sc_sim::combat::flight_ticks;
use sc_sim::defs::TRANSIT_DELAY_TICKS;
use sc_sim::network::{Place, admits};
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, SimEvent,
    SpawnAt, TICKS_PER_SECOND, Tech, Tick, TilePos, TunnelCommand, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const GRENADIER: ObjectKind = ObjectKind::Grenadier;
/// `> AttackAttributes`.
const RADIUS: f32 = 48.0;
/// `> AttackAttributes`.
const CYCLE: Tick = 48;

/// 16 × 10 open tiles.
fn open() -> String {
    "................\n".repeat(10)
}

fn validate(t: &TestSim, player: PlayerId, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player, command })
}

fn order(unit: ObjectId, kind: OrderKind) -> Command {
    Command::Order {
        units: vec![unit],
        kind,
        queue: false,
    }
}

/// The launches of the run so far: (tick, shooter, from, to, lands_at).
fn launches(t: &TestSim) -> Vec<(Tick, ObjectId, Vec2, Vec2, Tick)> {
    let launch = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::ProjectileLaunched {
            shooter,
            from,
            to,
            lands_at,
            ..
        } => Some((*tick, shooter, from, to, lands_at)),
        _ => None,
    };
    t.events().iter().filter_map(launch).collect()
}

/// The blasts of the run so far: (tick, centre, radius).
fn blasts(t: &TestSim) -> Vec<(Tick, Vec2, f32)> {
    let blast = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Blast { at, radius, .. } => Some((*tick, at, radius)),
        _ => None,
    };
    t.events().iter().filter_map(blast).collect()
}

/// The HP damage `id` took in each hit of the run so far: (tick, damage).
fn hits_on(t: &TestSim, id: ObjectId) -> Vec<(Tick, f32)> {
    let hit = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Hit { target, damage, .. } if target == id => Some((*tick, damage)),
        _ => None,
    };
    t.events().iter().filter_map(hit).collect()
}

/// Runs until the first launch, and returns its tick.
fn until_launched(t: &mut TestSim) -> Tick {
    while launches(t).is_empty() {
        assert!(t.sim().tick() < 200, "nothing was thrown\n{}", t.ascii(None));
        t.step();
    }
    t.sim().tick()
}

/// A Grenadier's grenade arcs 0.5 s to a target 4 GU away and 0.625 s to one 5 GU away (`> AttackAttributes`;
/// `systems/units.md > Infantry relationships > Projectile speeds`), with the real kind on both sides: player 1's
/// Grenadier attacks player 2's, 4 grid units east.
/// The grenade leaves at the end of the thrower's Firing for where the target stood at the end of its Aiming, and lands
/// 16 ticks later. A target that stands takes its share of the blast (its FullArmor is 0), the whole of it inside the
/// 48 su circle.
#[test]
fn a_grenade_takes_half_a_second_over_four_grid_units() {
    let from = Vec2::new(200.0, 320.0);
    let stood = from + Vec2::new(256.0, 0.0);
    let (thrower, target) = (ObjectId(1), ObjectId(2));
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, GRENADIER, P1, from)
        .spawn_unit_at(1, GRENADIER, P2, stood)
        .order_at(2, P1, &[thrower], OrderKind::Attack(target), false);
    let launched = until_launched(&mut t);
    let lands_at = launched + 16;
    assert_eq!(launches(&t), [(launched, thrower, from, stood, lands_at)], "16 ticks");
    assert_eq!(
        flight_ticks(from, from + Vec2::new(320.0, 0.0), Some(16.0)),
        20,
        "5 grid units: 0.625 s"
    );
    t.run_until(lands_at - 1);
    assert_eq!(blasts(&t), [], "in the air");
    t.step();
    assert_eq!(blasts(&t), [(lands_at, stood, RADIUS)]);
    let share = 75.0 * (GRENADIER.def().area() / (PI * RADIUS * RADIUS));
    assert_eq!(share.round(), 14.0, "about 14");
    let [(tick, taken)] = hits_on(&t, target)[..] else {
        panic!("one hit: {:?}", hits_on(&t, target));
    };
    assert_eq!(tick, lands_at);
    assert!((taken - share).abs() < 1e-4, "{taken}");
}

/// `> AttackAttributes`. At a Peacekeeper of player 2's that stands 3 grid units off, player 1's Grenadier throws a
/// grenade every 48 ticks, each landing on it 12 ticks after it leaves (192 su at 16 su a tick).
#[test]
fn it_throws_a_grenade_every_48_ticks_at_a_target_that_stands() {
    let from = Vec2::new(200.0, 320.0);
    let at = from + Vec2::new(192.0, 0.0);
    let (thrower, target) = (ObjectId(1), ObjectId(2));
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, GRENADIER, P1, from)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, at)
        .order_at(2, P1, &[thrower], OrderKind::Attack(target), false);
    let first = until_launched(&mut t);
    assert_eq!(flight_ticks(from, at, Some(16.0)), 12);
    t.run_until(first + 3 * CYCLE + 12);
    let thrown: Vec<Tick> = launches(&t).iter().map(|launch| launch.0).collect();
    assert_eq!(thrown, [0, 1, 2, 3].map(|n| first + n * CYCLE));
    let landed: Vec<Tick> = hits_on(&t, target).iter().map(|hit| hit.0).collect();
    assert_eq!(landed, thrown.iter().map(|tick| tick + 12).collect::<Vec<_>>());
    assert_eq!(CYCLE as f32 / TICKS_PER_SECOND as f32, 1.5, "1.5 s");
    assert!(
        t.sim().object(target).is_some(),
        "4 grenades of about 6 leave its 50 HP standing"
    );
}

/// A blast of 75 over a hidden 2x2 expansion with PointArmor 6 deals its area minimum
/// (`factions/syndicate/structures/README.md > Tunnel Expansions > High armor underground`: a 2x2 expansion's
/// FullArmor is 24), and hidden information is kept (`factions/syndicate/structures/README.md > Tunnel Expansions`).
/// Player 2's Grenadier throws at the ground over player 1's Hideout, which player 2 can't see; it may
/// (`systems/combat.md > AttackType > CanTargetGround`). The blast, its whole circle inside the Hideout, does the
/// minimum 0.5 × 7238.2 / 16384, about 0.22, and reveals the thrower to player 1 when it lands. Player 2 learns
/// nothing of the Hideout: before the throw, after the blast and through the next grenade, player 2 neither sees nor
/// remembers it, nor can name it in an order.
#[test]
fn a_blast_over_a_hidden_hideout_does_its_minimum_and_tells_its_thrower_nothing() {
    let mut t = ScenarioBuilder::new(&open())
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Hideout, Some(P1), SpawnAt::Tile(TilePos::new(8, 4)))
        .start();
    let (hideout, thrower) = (ObjectId(1), ObjectId(2));
    let centre = t.sim().object(hideout).expect("the Hideout").pos;
    let from = centre - Vec2::new(64.0 + 180.0, 0.0);
    t.without_auto_targeting().spawn_unit_at(1, GRENADIER, P2, from);
    t.run_until(1);
    let unknown = |t: &TestSim| {
        let o = t.sim().object(hideout).expect("standing");
        assert!(t.sim().hidden_from(o, P2) && !t.sim().is_visible(P2, o));
        let vision = t.sim().vision().player(P2).expect("in the game");
        assert!(vision.record(hideout).is_none(), "unremembered");
        let attack = order(thrower, OrderKind::Attack(hideout));
        assert_eq!(validate(t, P2, attack), Err(Reject::NotVisible(hideout)));
    };
    unknown(&t);
    let throw = order(thrower, OrderKind::AttackGround(centre));
    assert_eq!(validate(&t, P2, throw.clone()), Ok(()));
    t.at(2, P2, throw);
    let launched = until_launched(&mut t);
    let lands_at = launched + flight_ticks(from, centre, Some(16.0));
    assert_eq!(launches(&t), [(launched, thrower, from, centre, lands_at)]);
    let revealed = |t: &TestSim| t.sim().vision().player(P1).unwrap().is_revealed(thrower);
    t.run_until(lands_at - 1);
    assert!(!revealed(&t), "not before the blast");
    unknown(&t);
    t.step();
    let [(tick, taken)] = hits_on(&t, hideout)[..] else {
        panic!("one hit on the Hideout: {:?}", hits_on(&t, hideout));
    };
    let expected = 0.5 * (PI * RADIUS * RADIUS) / (128.0 * 128.0);
    assert_eq!(tick, lands_at);
    assert!((taken - expected).abs() < 1e-3, "{taken}");
    let hp = t.sim().object(hideout).and_then(|o| o.hp).expect("standing");
    assert!((hp - (400.0 - taken)).abs() < 1e-3, "{hp}");
    assert!(revealed(&t), "the thrower, to the Hideout's owner");
    unknown(&t);
    t.run_until(launched + CYCLE + 1);
    assert_eq!(launches(&t).len(), 2, "an Attack Ground keeps throwing");
    unknown(&t);
}

/// `factions/syndicate/tunnels.md > Tunnel Network > Transit Tier Requirements`, which the Grenadier is. On a 30 × 22
/// map, player 1's Tier 1 Tunnel on tiles (12, 10) to (15, 13), unturned, its Side A north (y = 640), its entry path's
/// spot at (864, 640), its exit path's at (928, 640). The Grenadier, just north of Side A, takes an Enter, walks in and
/// is held in the Tunnel Network, off the map; an Eject is refused for the transit delay (`Reject::InTransit`), and
/// then brings it out on the exit path's spot, its box against the wall, from where it walks 1 grid unit straight out.
#[test]
fn it_walks_into_a_tier_1_tunnel_and_is_ejected_as_infantry() {
    let map = vec![".".repeat(30); 22].join("\n");
    let mut t = ScenarioBuilder::new(&map)
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .start();
    let (tunnel, grenadier) = (ObjectId(1), ObjectId(2));
    t.without_auto_targeting()
        .spawn_unit_at(1, GRENADIER, P1, Vec2::new(866.0, 580.0));
    t.run_until(1);
    assert_eq!(admits(t.sim().object(tunnel).unwrap(), GRENADIER), Ok(()));
    let enter = order(grenadier, OrderKind::Enter(tunnel));
    assert_eq!(validate(&t, P1, enter.clone()), Ok(()));
    t.at(2, P1, enter);
    while t.sim().held_unit(grenadier).is_none() {
        assert!(t.sim().tick() < 100, "it walks in\n{}", t.ascii(None));
        t.step();
    }
    let entered = t.sim().tick();
    let held = t.sim().held_unit(grenadier).unwrap();
    assert_eq!(
        (held.place, held.since, held.object.kind),
        (Place::Network, entered, GRENADIER)
    );
    assert!(t.sim().object(grenadier).is_none(), "off the map");
    let eject = Command::Tunnel {
        tunnel,
        command: TunnelCommand::Eject { kind: GRENADIER },
    };
    t.run_until(entered + TRANSIT_DELAY_TICKS - 1);
    assert_eq!(validate(&t, P1, eject.clone()), Err(Reject::InTransit(GRENADIER)));
    t.at(entered + TRANSIT_DELAY_TICKS, P1, eject)
        .run_until(entered + TRANSIT_DELAY_TICKS);
    let exit = Vec2::new(928.0, 640.0 - GRENADIER.def().radius().expect("round") - 1.0 / 64.0);
    assert_eq!(t.pos(grenadier.0), exit, "out on the exit path's spot");
    assert!(t.sim().held_unit(grenadier).is_none());
    t.run(30);
    assert_eq!(
        t.pos(grenadier.0),
        exit - Vec2::new(0.0, 64.0),
        "1 grid unit straight out"
    );
}

/// Concussive Charges widens the two ability grenades only
/// (`factions/syndicate/structures/chemical_plant.md > Research`): with it complete, the Grenadier's normal grenade
/// still blasts in the same 40 su circle.
#[test]
fn concussive_charges_leave_the_normal_grenade_as_it_was() {
    let from = Vec2::new(200.0, 320.0);
    let stood = from + Vec2::new(256.0, 0.0);
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, GRENADIER, P1, from)
        .spawn_unit_at(1, GRENADIER, P2, stood)
        .debug_at(
            1,
            DebugCommand::CompleteResearch {
                player: P1,
                tech: Tech::ConcussiveCharges,
            },
        )
        .order_at(2, P1, &[ObjectId(1)], OrderKind::Attack(ObjectId(2)), false);
    let launched = until_launched(&mut t);
    t.run_until(launched + 16);
    assert_eq!(blasts(&t), [(launched + 16, stood, RADIUS)]);
}
