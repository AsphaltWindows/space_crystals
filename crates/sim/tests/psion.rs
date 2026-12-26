//! The Psion (`factions/colonists/units/psion.md`): heavy infantry trained at the Bio Portal once a Psionic Amplifier
//! stands, with a strong ground-only melee attack (`systems/combat.md > Melee`).
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly.

use sc_sim::defs::{OnSelfEffect, OnUnitEffect};
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId,
    ProductionCommand, Reject, SimEvent, SpawnAt, TICKS_PER_SECOND, Tech, Tick, TilePos, Vec2, energy,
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

fn train_command(kind: ObjectKind) -> Command {
    Command::Production {
        objects: vec![id(1)],
        command: ProductionCommand::Train(kind),
    }
}

/// A Bio Portal (1) and an Egress Node (2, Beacon Capacity) of player 1, with `crystals` Space Crystals and `flux` Flux
/// (refining isn't built: `DebugCommand::SetResources` sets it), and a Psionic Amplifier (3) if `amplifier`.
fn portal(amplifier: bool, crystals: u32, flux: u32) -> TestSim {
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
            crystals,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux,
        },
    );
    t.step().step();
    t
}

/// Player 1's Space Crystals and Flux.
fn bank(t: &TestSim) -> (u32, u32) {
    let p = t.sim().player(P1).unwrap();
    (p.crystals, p.flux)
}

/// Runs until the Bio Portal (1) releases a unit, at most 600 ticks: its production's ticks, from the one of its
/// `ProductionQueued` to the one of its `UnitProduced`, both counted.
fn production_ticks(t: &mut TestSim) -> Tick {
    let tick_of = |t: &TestSim, produced: bool| {
        t.events().iter().find_map(|(tick, e)| match e {
            SimEvent::ProductionQueued { producer, .. } if !produced && *producer == id(1) => Some(*tick),
            SimEvent::UnitProduced { producer, .. } if produced && *producer == id(1) => Some(*tick),
            _ => None,
        })
    };
    for _ in 0..1200 {
        if let Some(out) = tick_of(t, true) {
            return out - tick_of(t, false).expect("its ProductionQueued") + 1;
        }
        t.step();
    }
    panic!("no unit out of the Bio Portal in 1200 ticks");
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

/// The Bio Portal's E trains a Psion for its 50 Essence and 150 Flux, charged as 200 Space Crystals
/// (`sc_sim::defs::ColonistsRules::refined_as_crystals`) and paid as it is queued, once a Psionic Amplifier stands;
/// without one the order is refused. It takes 240 frames, as the Bio Portal's Legionnaire does
/// (`factions/colonists/structures/bio_portal.md > Produces`).
#[test]
fn the_bio_portal_trains_it_for_200_crystals_in_240_frames_needing_a_psionic_amplifier() {
    let command = PlayerCommand {
        player: P1,
        command: train_command(Psion),
    };
    let t = portal(false, 200, 0);
    assert_eq!(t.sim().validate(&command), Err(Reject::Requires(PsionicAmplifier)));
    let mut t = portal(true, 200, 0);
    assert_eq!(t.sim().validate(&command), Ok(()));
    t.at(t.sim().tick() + 1, P1, train_command(Psion));
    t.step();
    assert_eq!(bank(&t), (0, 0));
    let psion = production_ticks(&mut t);
    assert_eq!(t.sim().objects().filter(|o| o.kind == Psion).count(), 1);
    let mut t = portal(false, 100, 0);
    t.at(t.sim().tick() + 1, P1, train_command(SabreLegionnaire));
    let legionnaire = production_ticks(&mut t);
    assert_eq!((psion, legionnaire), (480, 480));
}

/// With 199 Space Crystals the Bio Portal refuses the Psion (`Reject::InsufficientCrystals`), whatever Flux the bank
/// holds: nothing is queued or paid.
#[test]
fn with_199_crystals_the_psion_is_refused() {
    let mut t = portal(true, 199, 150);
    let command = PlayerCommand {
        player: P1,
        command: train_command(Psion),
    };
    assert_eq!(t.sim().validate(&command), Err(Reject::InsufficientCrystals));
    t.at(t.sim().tick() + 1, P1, train_command(Psion));
    t.run(10);
    assert_eq!(bank(&t), (199, 150));
    let queued = |e: &SimEvent| matches!(e, SimEvent::ProductionQueued { .. });
    assert!(!t.events().iter().any(|(_, e)| queued(e)));
}

/// Cancelling a queued Psion refunds the 200 Space Crystals it was charged.
#[test]
fn a_cancel_refunds_its_200_crystals() {
    let mut t = portal(true, 200, 0);
    let tick = t.sim().tick();
    t.at(tick + 1, P1, train_command(Psion));
    let cancel = Command::Production {
        objects: vec![id(1)],
        command: ProductionCommand::CancelProduction,
    };
    t.at(tick + 10, P1, cancel);
    t.run_until(tick + 9);
    assert_eq!(bank(&t), (0, 0));
    t.run_until(tick + 10);
    assert_eq!(bank(&t), (200, 0));
    let cancelled = |e: &SimEvent| {
        matches!(
            e,
            SimEvent::ProductionCancelled {
                kind: Psion,
                refund: 200,
                ..
            }
        )
    };
    assert!(t.events().iter().any(|(_, e)| cancelled(e)));
}

/// A Bio Portal destroyed with two Psions queued, one in production and one waiting, refunds both in full. A debug
/// removal stands for the destruction.
#[test]
fn a_destroyed_portal_refunds_its_queued_psions() {
    let mut t = portal(true, 400, 0);
    let tick = t.sim().tick();
    t.at(tick + 1, P1, train_command(Psion));
    t.at(tick + 1, P1, train_command(Psion));
    t.debug_at(tick + 10, DebugCommand::Remove { id: id(1) });
    t.run_until(tick + 9);
    assert_eq!(bank(&t), (0, 0));
    t.run_until(tick + 10);
    assert_eq!(bank(&t), (400, 0));
}

/// The placeholder stats, as the sim holds a spawned one.
#[test]
fn a_psion_has_the_designs_stats() {
    let t = field().spawn(Psion, Some(P1), point(600.0, 400.0)).start();
    let o = t.sim().object(id(1)).unwrap();
    assert_eq!((o.max_hp(), o.max_shields()), (Some(90.0), Some(25.0)));
    let def = Psion.def();
    assert_eq!((def.groupable, def.sight_range), (false, 7.0));
    let attack = def.unit.as_ref().unwrap().attack.unwrap();
    let sabre = SabreLegionnaire.def().unit.as_ref().unwrap().attack.unwrap();
    assert_eq!((attack.damage, attack.range), (25.0, sabre.range));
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
/// attack's damage less armour (the Militant's), and none until it is in reach. The Psion starts 300 su from the
/// Militant, which steps 32.4 su towards it; the Psion strikes from 37.2 su (centre to centre), so it walks 230.4
/// su, at 192 su a second (6 su a tick) in no fewer than 38.4 ticks.
#[test]
fn it_walks_up_and_strikes_once_every_16_frames() {
    let mut t = duel(Psion);
    t.run(400);
    let shots = strikes(&t);
    assert!(shots.len() >= 2, "{shots:?}");
    assert!(shots[0].0 > 38, "it had to walk: {shots:?}");
    for pair in shots.windows(2) {
        assert_eq!(pair[1].0 - pair[0].0, 32, "{shots:?}");
    }
    let armour = Militant.def().armor;
    assert_eq!(shots[0].3, 25.0 - armour.point, "25 less the Militant's point armour");
}

/// Beside a Legionnaire (Sabre) it hits harder and slower: 25 every 32 ticks against 12 every 28.
#[test]
fn it_is_slower_but_harder_hitting_than_the_sabre_legionnaire() {
    let mut psion = duel(Psion);
    let mut sabre = duel(SabreLegionnaire);
    psion.run(400);
    sabre.run(400);
    let shape = |t: &TestSim| {
        let shots = strikes(t);
        (shots[1].0 - shots[0].0, shots[0].3)
    };
    let ((psion_gap, psion_hit), (sabre_gap, sabre_hit)) = (shape(&psion), shape(&sabre));
    assert_eq!((psion_gap, sabre_gap), (32, 28));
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
    t.run(240);
    assert_eq!(hits(&t).iter().filter(|&&(_, a, tg, _)| (a, tg) == (1, 2)).count(), 0);
}

/// A Psion (1) of player 1 with two Raptors (2, 3) of player 2 (Gdo) within Disable's reach, 70 su apart: the energy
/// tests' field.
fn caster() -> TestSim {
    let mut t = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Gdo)
        .spawn(Psion, Some(P1), point(600.0, 400.0))
        .spawn(ObjectKind::Raptor, Some(P2), point(680.0, 400.0))
        .spawn(ObjectKind::Raptor, Some(P2), point(680.0, 470.0))
        .start();
    t.without_auto_targeting();
    t
}

fn disable(target: u32) -> PlayerCommand {
    player(Command::Ability {
        units: vec![id(1)],
        ability: Ability::CastOn {
            spell: OnUnitEffect::Disable,
            target: id(target),
        },
    })
}

fn preservation() -> PlayerCommand {
    player(Command::Ability {
        units: vec![id(1)],
        ability: Ability::CastSelf {
            spell: OnSelfEffect::Stasis,
        },
    })
}

fn player(command: Command) -> PlayerCommand {
    PlayerCommand { player: P1, command }
}

fn energy_of(t: &TestSim, n: u32) -> (f32, f32) {
    energy::of(t.sim().object(id(n)).unwrap()).expect("a pool")
}

/// `command` of player 1's, an ability, at `tick`.
fn command_at(t: &mut TestSim, tick: Tick, command: PlayerCommand) {
    let Command::Ability { units, ability } = command.command else {
        unreachable!()
    };
    t.ability_at(tick, P1, &units, ability);
}

/// A new Psion reads 50 of 200 and casts Disable at once, which empties it; a second Disable is refused for energy,
/// not for a cooldown, until it has regenerated 50 at 0.75 a second (about 67 s).
#[test]
fn disable_costs_50_energy_and_has_no_cooldown() {
    let mut t = caster();
    assert_eq!(energy_of(&t, 1), (50.0, 200.0));
    assert_eq!(t.sim().validate(&disable(2)), Ok(()));
    command_at(&mut t, 2, disable(2));
    t.run_until(3);
    assert!(energy_of(&t, 1).0 < 1.0, "spent: {:?}", energy_of(&t, 1));
    assert!(t.events().iter().any(|(_, e)| matches!(e, SimEvent::Disabled { .. })));
    assert_eq!(t.sim().validate(&disable(3)), Err(Reject::NotEnoughEnergy));
    t.run_until(3 + 60 * TICKS_PER_SECOND as Tick);
    assert_eq!(
        t.sim().validate(&disable(3)),
        Err(Reject::NotEnoughEnergy),
        "60 s: 45 energy"
    );
    t.run_until(3 + 68 * TICKS_PER_SECOND as Tick);
    assert_eq!(
        t.sim().validate(&disable(3)),
        Ok(()),
        "68 s: 51 energy, and no cooldown"
    );
}

/// Preservation is refused until researched, then costs 75, and no energy regenerates in its 3 s stasis.
#[test]
fn preservation_needs_its_research_costs_75_and_pauses_energy_in_stasis() {
    let mut t = caster();
    assert_eq!(
        t.sim().validate(&preservation()),
        Err(Reject::RequiresTech(Tech::Preservation))
    );
    t.grant_at(2, P1, Tech::Preservation);
    t.run_until(2);
    assert_eq!(
        t.sim().validate(&preservation()),
        Err(Reject::NotEnoughEnergy),
        "50 of 75"
    );
    t.run_until(2 + 36 * TICKS_PER_SECOND as Tick);
    assert_eq!(t.sim().validate(&preservation()), Ok(()), "77 energy");
    let at = t.sim().tick() + 1;
    command_at(&mut t, at, preservation());
    t.run_until(at);
    let after_cast = energy_of(&t, 1).0;
    assert!((1.0..=3.0).contains(&after_cast), "75 spent: {after_cast}");
    t.run_until(at + 2 * TICKS_PER_SECOND as Tick);
    assert_eq!(energy_of(&t, 1).0, after_cast, "none regenerated in stasis");
    t.run_until(at + 6 * TICKS_PER_SECOND as Tick);
    assert!(energy_of(&t, 1).0 > after_cast, "regenerating again after it");
}

/// Psionic Resonance: a Psion on the map reads 250 with the 50 empty, a new one 50 of 250.
#[test]
fn psionic_resonance_raises_the_psions_energy_to_250_empty() {
    let mut t = caster();
    t.grant_at(2, P1, Tech::PsionicResonance);
    t.run_until(2);
    let (now, max) = energy_of(&t, 1);
    assert_eq!(max, 250.0);
    assert!((50.0..51.0).contains(&now), "the 50 added empty: {now}");
    t.spawn_unit_at(3, Psion, P1, Vec2::new(600.0, 600.0));
    t.run_until(3);
    assert_eq!(energy_of(&t, 4), (50.0, 250.0), "a new one");
}

/// Psionic Resonance raises the Psion's regeneration with its maximum
/// (`systems/mechanics/energy_and_effects.md > Energy pools`): 0.75 a second before it, 0.9375 after, exactly in units
/// over a second.
#[test]
fn psionic_resonance_raises_the_psions_regeneration_to_0_9375() {
    let mut t = caster();
    let a_second = |t: &mut TestSim| {
        let level = |t: &TestSim| t.sim().object(id(1)).unwrap().energy.expect("a pool");
        let before = level(t);
        t.run_until(t.sim().tick() + TICKS_PER_SECOND as Tick);
        level(t) - before
    };
    assert_eq!(a_second(&mut t), energy::ONE * 3 / 4, "0.75 a second before it");
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, Tech::PsionicResonance);
    t.run_until(tick);
    assert_eq!(a_second(&mut t), energy::ONE * 15 / 16, "0.9375 a second after it");
}

/// A Shift-queued Disable that finds too little energy at its turn is dropped (`SimEvent::OrderDropped`).
#[test]
fn a_queued_disable_without_the_energy_at_its_turn_is_dropped() {
    let mut t = caster();
    command_at(&mut t, 2, disable(2));
    let to = OrderKind::Move(sc_sim::Target::Point(Vec2::new(620.0, 400.0)));
    t.order_at(3, P1, &[id(1)], to, false);
    let queued = OrderKind::CastOn {
        spell: OnUnitEffect::Disable,
        target: id(3),
    };
    t.order_at(3, P1, &[id(1)], queued, true);
    t.run_until(3 + 5 * TICKS_PER_SECOND as Tick);
    assert!(
        t.events()
            .iter()
            .any(|(_, e)| matches!(e, SimEvent::OrderDropped { unit, .. } if *unit == id(1))),
        "dropped"
    );
}
