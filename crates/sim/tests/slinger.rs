//! The Slinger in its two forms (`factions/colonists/units/slinger_missile.md`,
//! `factions/colonists/units/slinger_rifle.md`, `factions/colonists/units/weapon_conversion.md > Slinger (Missile ↔
//! Rifle)`): the Bio Portal trains it once an Exophysics Engine stands; the
//! Missile form's salvo of homing missiles hits aircraft only (an enemy Dragonfly, PointArmor 1, is the aircraft); the
//! Rifle form shoots ground units as the Legionnaire (Rifle) does; and each weapon keeps its own reload across a
//! conversion.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, AttackPhase, Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId,
    ProductionCommand, SimEvent, SpawnAt, Tick, TilePos, Vec2, toggle,
};

use ObjectKind::{BioPortal, Dragonfly, EgressNode, ExophysicsEngine, Peacekeeper, RifleLegionnaire};
use ObjectKind::{SlingerMissile, SlingerRifle};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

/// A flat map, player 1 the Colonists' and player 2 the GDO's, whose Dragonfly is the aircraft and whose Peacekeeper
/// the ground unit.
fn field() -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(30); 20].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Gdo)
}

/// Slinger (Missile) 1 at (400, 400) and a Dragonfly 2, 160 su east.
fn anti_air() -> TestSim {
    field()
        .spawn(SlingerMissile, Some(P1), point(400.0, 400.0))
        .spawn(Dragonfly, Some(P2), point(560.0, 400.0))
        .start()
}

fn launches(t: &TestSim, shooter: u32) -> Vec<Tick> {
    (t.events().iter())
        .filter_map(|(tick, e)| match e {
            SimEvent::ProjectileLaunched { shooter: s, .. } if *s == id(shooter) => Some(*tick),
            _ => None,
        })
        .collect()
}

fn hits_by(t: &TestSim, attacker: u32) -> Vec<(Tick, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match e {
            SimEvent::Hit {
                attacker: a, damage, ..
            } if *a == id(attacker) => Some((*tick, *damage)),
            _ => None,
        })
        .collect()
}

fn train() -> Command {
    Command::Production {
        objects: vec![id(1)],
        command: ProductionCommand::Train(SlingerMissile),
    }
}

/// A finished Bio Portal 1 (and an Egress Node for Beacon Capacity), with an Exophysics Engine if `engine`.
fn portal(engine: bool) -> TestSim {
    let mut b = field()
        .spawn(BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)));
    if engine {
        b = b.spawn(ExophysicsEngine, Some(P1), SpawnAt::Tile(TilePos::new(20, 12)));
    }
    let mut t = b.start();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 500,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t
}

/// Without an Exophysics Engine the Bio Portal refuses the Slinger; with one, it trains a Slinger (Missile) for 100
/// Space Crystals over 240 frames, as its Legionnaire (`factions/colonists/structures/bio_portal.md > Produces`):
/// queued in tick 2, it comes out at the end of tick 241, its 240th.
#[test]
fn the_bio_portal_trains_a_slinger_only_with_an_exophysics_engine() {
    let mut t = portal(false);
    t.step().step();
    let refused = t.sim().validate(&PlayerCommand {
        player: P1,
        command: train(),
    });
    assert!(refused.is_err(), "no Exophysics Engine");

    let mut t = portal(true);
    t.at(2, P1, train());
    t.step().step().step();
    assert_eq!(t.sim().player(P1).unwrap().crystals, 500 - 100);
    let slingers = |t: &TestSim| t.sim().objects().filter(|o| o.kind == SlingerMissile).count();
    t.run_until(480);
    assert_eq!(slingers(&t), 0, "not yet");
    t.run_until(481);
    assert_eq!(slingers(&t), 1, "trained");
}

/// A Slinger (Missile) at an aircraft launches three homing missiles a tick apart, a salvo every 32 ticks; each does
/// 5 less the Dragonfly's PointArmor 1.
#[test]
fn a_salvo_is_three_missiles_two_frames_apart_every_24_frames() {
    let mut t = anti_air();
    t.order_at(2, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t.run(240);
    let l = launches(&t, 1);
    assert!(l.len() >= 6, "{l:?}");
    assert_eq!(
        [l[1] - l[0], l[2] - l[1], l[4] - l[3], l[5] - l[4]],
        [1, 1, 1, 1],
        "{l:?}"
    );
    assert_eq!(l[3] - l[0], 32, "{l:?}");
    let hits = hits_by(&t, 1);
    assert!(hits.len() >= 6);
    assert!(hits.iter().all(|&(_, damage)| damage == 4.0), "{hits:?}");
    let homing = t
        .events()
        .iter()
        .all(|(_, e)| !matches!(e, SimEvent::ProjectileLaunched { homing: false, .. }));
    assert!(homing);
}

/// A Dragonfly's 100 HP take 25 missiles of 4: the 25th, the first of the ninth salvo, kills it, and the rest of
/// that salvo is wasted, so exactly 25 hit.
#[test]
fn the_rest_of_a_salvo_is_wasted_on_a_dead_target() {
    let mut t = anti_air();
    t.order_at(2, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t.run(600);
    assert!(t.sim().object(id(2)).is_none(), "down");
    assert_eq!(hits_by(&t, 1).len(), 25, "no hit after it fell");
}

/// A Slinger (Missile) doesn't take a ground unit as a target, by order or by itself; a Slinger (Rifle) doesn't take an
/// aircraft.
#[test]
fn each_form_takes_only_its_own_targets() {
    let mut t = field()
        .spawn(SlingerMissile, Some(P1), point(400.0, 400.0))
        .spawn(Peacekeeper, Some(P2), point(480.0, 400.0))
        .spawn(SlingerRifle, Some(P1), point(400.0, 1100.0))
        .spawn(Dragonfly, Some(P2), point(480.0, 1100.0))
        .start();
    let attack = |who: u32, target: u32| PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![id(who)],
            kind: OrderKind::Attack(id(target)),
            queue: false,
        },
    };
    t.step().step();
    assert!(t.sim().validate(&attack(1, 2)).is_err(), "missiles at a ground unit");
    assert!(t.sim().validate(&attack(3, 4)).is_err(), "a rifle at an aircraft");
    t.run(240);
    assert!(
        t.events()
            .iter()
            .all(|(_, e)| !matches!(e, SimEvent::Hit { attacker, .. } if *attacker == id(1) || *attacker == id(3))),
        "neither fires by itself"
    );
    assert!(launches(&t, 1).is_empty() && launches(&t, 3).is_empty());
}

/// R: after 4 frames a Slinger (Rifle), shooting ground units for 10 a hit, at the Legionnaire (Rifle)'s rate.
#[test]
fn a_converted_slinger_shoots_like_a_rifle_legionnaire() {
    let mut t = field()
        .spawn(SlingerMissile, Some(P1), point(400.0, 400.0))
        .spawn(Peacekeeper, Some(P2), point(480.0, 400.0))
        .spawn(RifleLegionnaire, Some(P1), point(400.0, 700.0))
        .spawn(Peacekeeper, Some(P2), point(480.0, 700.0))
        .start();
    t.ability_at(2, P1, &[id(1)], Ability::Convert);
    t.run_until(2 + 8);
    assert_eq!(toggle::form(t.sim().object(id(1)).unwrap()), SlingerRifle, "8 ticks");
    t.order_at(16, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t.order_at(16, P1, &[id(3)], OrderKind::Attack(id(4)), false);
    t.run(200);
    let (slinger, legionnaire) = (hits_by(&t, 1), hits_by(&t, 3));
    assert!(slinger.len() >= 5, "{slinger:?}");
    let shape =
        |h: &[(Tick, f32)]| -> Vec<(Tick, f32)> { h.iter().take(5).map(|&(tick, d)| (tick - h[0].0, d)).collect() };
    assert_eq!(shape(&slinger), shape(&legionnaire), "the same damage at the same rate");
    assert!(slinger.iter().all(|&(_, d)| (9.0..=10.0).contains(&d)), "{slinger:?}");
}

/// A salvo, then R twice quickly: back in Missile form it doesn't fire before the salvo's reload (22 ticks) and its Aim
/// (3) are over.
#[test]
fn each_weapon_keeps_its_own_reload() {
    let mut t = anti_air();
    t.order_at(2, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    let phase = |t: &TestSim| t.sim().object(id(1)).unwrap().attack.as_ref().and_then(|a| a.phase);
    while !matches!(phase(&t), Some(AttackPhase::Reloading)) {
        assert!(t.sim().tick() < 120, "a salvo");
        t.step();
    }
    let began = t.sim().tick();
    let first = launches(&t, 1).len();
    t.ability_at(began + 1, P1, &[id(1)], Ability::Convert);
    t.ability_at(began + 2, P1, &[id(1)], Ability::Convert);
    t.run(160);
    let l = launches(&t, 1);
    assert!(l.len() > first, "it fires again");
    assert!(
        l[first] >= began + 25,
        "launch {} against a reload that began at {began}",
        l[first]
    );
    assert_eq!(toggle::form(t.sim().object(id(1)).unwrap()), SlingerMissile);
}
