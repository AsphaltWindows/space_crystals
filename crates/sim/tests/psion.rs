//! The Psion (`factions/colonists/units/psion.md`): heavy infantry trained at the Bio Portal once a Psionic Amplifier
//! stands, with a strong ground-only melee attack (`systems/combat.md > Melee`).
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    Reject, SimEvent, SpawnAt, Tick, TilePos, Vec2,
};

use ObjectKind::{BioPortal, EgressNode, Militant, Psion, PsionicAmplifier, SabreLegionnaire, Sparrow};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn flat() -> String {
    vec![".".repeat(40); 14].join("\n")
}

fn field() -> ScenarioBuilder {
    ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
}

fn train_command() -> Command {
    Command::Production {
        objects: vec![id(1)],
        command: ProductionCommand::Train(Psion),
    }
}

/// A Bio Portal (1) and an Egress Node (2, Beacon Capacity) of player 1, with 1000 Space Crystals, and a Psionic
/// Amplifier (3) if `amplifier`.
fn portal(amplifier: bool) -> TestSim {
    let mut b = field()
        .spawn(BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)));
    if amplifier {
        b = b.spawn(PsionicAmplifier, Some(P1), SpawnAt::Tile(TilePos::new(20, 6)));
    }
    let mut t = b.start();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 1000,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.step().step();
    t
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).unwrap().crystals
}

/// Every hit so far: its tick, its attacker, its target and the HP and Shields it took together.
fn hits(t: &TestSim) -> Vec<(Tick, u32, u32, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                attacker,
                target,
                damage,
                shield_damage,
            } => Some((*tick, attacker.0, target.0, damage + shield_damage)),
            _ => None,
        })
        .collect()
}

/// The Bio Portal's E trains a Psion for 150 Space Crystals in 400 frames, with a Psionic Amplifier standing; without
/// one the order is refused.
#[test]
fn the_bio_portal_trains_it_for_150_crystals_in_400_frames_needing_a_psionic_amplifier() {
    let t = portal(false);
    let command = PlayerCommand {
        player: P1,
        command: train_command(),
    };
    assert_eq!(t.sim().validate(&command), Err(Reject::Requires(PsionicAmplifier)));
    let mut t = portal(true);
    assert_eq!(t.sim().validate(&command), Ok(()));
    let before = crystals(&t);
    t.at(t.sim().tick() + 1, P1, train_command());
    t.step();
    let start = t.sim().tick();
    assert_eq!(crystals(&t), before - 150);
    let count = |t: &TestSim| t.sim().objects().filter(|o| o.kind == Psion).count();
    t.run_until(start + 390);
    assert_eq!(count(&t), 0, "not yet");
    t.run_until(start + 420);
    assert_eq!(count(&t), 1);
}

/// The placeholder stats, as the sim holds a spawned one.
#[test]
fn a_psion_has_the_designs_stats() {
    let t = field().spawn(Psion, Some(P1), point(600.0, 400.0)).start();
    let o = t.sim().object(id(1)).unwrap();
    assert_eq!((o.max_hp(), o.max_shields()), (Some(50.0), Some(50.0)));
    let def = Psion.def();
    assert_eq!((def.groupable, def.sight_range), (false, 7.0));
    let attack = def.unit.as_ref().unwrap().attack.unwrap();
    let sabre = SabreLegionnaire.def().unit.as_ref().unwrap().attack.unwrap();
    assert_eq!((attack.damage, attack.range), (30.0, sabre.range));
}

/// A `kind` of player 1 (1) ordered to attack a Militant (2) of player 2 some way off, which it walks up to and
/// strikes.
fn duel(kind: ObjectKind) -> TestSim {
    let mut t = field()
        .spawn(kind, Some(P1), point(400.0, 448.0))
        .spawn(Militant, Some(P2), point(700.0, 448.0))
        .start();
    t.order_at(10, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

fn strikes(t: &TestSim) -> Vec<(Tick, u32, u32, f32)> {
    hits(t).into_iter().filter(|&(_, a, tg, _)| (a, tg) == (1, 2)).collect()
}

/// Ordered to attack an enemy ground unit, it walks up and strikes in melee: one hit every 16 frames, each of the
/// attack's damage less armour (the Militant's), and none until it is in reach.
#[test]
fn it_walks_up_and_strikes_once_every_16_frames() {
    let mut t = duel(Psion);
    t.run(200);
    let shots = strikes(&t);
    assert!(shots.len() >= 2, "{shots:?}");
    assert!(shots[0].0 > 40, "it had to walk: {shots:?}");
    for pair in shots.windows(2) {
        assert_eq!(pair[1].0 - pair[0].0, 16, "{shots:?}");
    }
    let armour = Militant.def().armor;
    assert_eq!(shots[0].3, 30.0 - armour.point, "30 less the Militant's point armour");
}

/// Beside a Legionnaire (Sabre) it hits harder and slower: 30 every 16 frames against 15 every 12.
#[test]
fn it_is_slower_but_harder_hitting_than_the_sabre_legionnaire() {
    let mut psion = duel(Psion);
    let mut sabre = duel(SabreLegionnaire);
    psion.run(200);
    sabre.run(200);
    let shape = |t: &TestSim| {
        let shots = strikes(t);
        (shots[1].0 - shots[0].0, shots[0].3)
    };
    let ((psion_gap, psion_hit), (sabre_gap, sabre_hit)) = (shape(&psion), shape(&sabre));
    assert_eq!((psion_gap, sabre_gap), (16, 12));
    assert!(psion_hit > sabre_hit, "{psion_hit} {sabre_hit}");
}

/// Its attack is ground-only: ordered to attack a Sparrow in reach, it never strikes it.
#[test]
fn it_cannot_attack_aircraft() {
    let mut t = field()
        .spawn(Psion, Some(P1), point(400.0, 448.0))
        .spawn(Sparrow, Some(P2), point(430.0, 448.0))
        .start();
    t.order_at(10, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t.run(120);
    assert_eq!(hits(&t).iter().filter(|&&(_, a, tg, _)| (a, tg) == (1, 2)).count(), 0);
}
