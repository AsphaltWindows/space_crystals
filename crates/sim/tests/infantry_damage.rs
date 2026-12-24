//! The infantry's damage, attack phases and upgrades (`systems/units.md > Infantry relationships`: its Damage per shot,
//! Area damage per shot and Phase splits), each unit unupgraded unless a test says otherwise. A dummy is a unit with no
//! armour that doesn't fight back (a Field Engineer); the buildings are Arsenals, larger than the blasts that hit them.
//!
//! The design gives some figures as "about"; each such check asserts the exact value its rule gives
//! (`systems/combat.md > AoEDamage`), which the design's figure rounds.

use sc_sim::combat;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{DebugCommand, ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, SpawnAt, Tech, Tick, TilePos, Vec2};
use std::f32::consts::PI;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const ATTACKER: ObjectId = ObjectId(1);
const VICTIM: ObjectId = ObjectId(2);

/// Ticks in a second.
const SECOND: u32 = 32;

/// 16 x 8 tiles of open ground.
const MAP: &str = "
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
";

/// Where the attacker stands.
const FROM: Vec2 = Vec2::new(256.0, 256.0);
/// The centre of the Arsenal, the 2 x 2 tiles from tile (8, 3).
const ARSENAL_AT: Vec2 = Vec2::new(576.0, 256.0);
/// Where an area attack is aimed: in range of a Rocketman and a Grenadier alike.
const SPOT: Vec2 = Vec2::new(512.0, 256.0);

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// What one `Hit` did.
#[derive(Copy, Clone, Debug)]
struct Strike {
    tick: Tick,
    damage: f32,
    shield_damage: f32,
}

/// An attacker of player 1 (id 1) and a victim of player 2 (id 2) `apart` su east of it, with auto-targeting off so
/// that only the order acts; the attacker is ordered to attack the victim in tick 2.
fn duel(attacker: ObjectKind, victim: ObjectKind, apart: f32) -> TestSim {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, attacker, P1, FROM)
        .spawn_unit_at(1, victim, P2, FROM + Vec2::new(apart, 0.0))
        .order_at(2, P1, &[ATTACKER], OrderKind::Attack(VICTIM), false);
    t
}

/// The same against an Arsenal.
fn siege(attacker: ObjectKind) -> TestSim {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, attacker, P1, FROM)
        .debug_at(
            1,
            DebugCommand::Spawn {
                kind: ObjectKind::Arsenal,
                owner: Some(P2),
                at: SpawnAt::Tile(TilePos::new(8, 3)),
                orientation: Default::default(),
            },
        );
    t.order_at(2, P1, &[ATTACKER], OrderKind::Attack(VICTIM), false);
    t
}

/// An attacker aimed at the ground at `SPOT`, with the victims standing there (ids 2 on); or at the centre of an
/// Arsenal (id 2), the blast wholly inside it.
fn blast_at(attacker: ObjectKind, victims: &[(ObjectKind, Vec2)], research: &[Tech]) -> TestSim {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.without_auto_targeting().spawn_unit_at(1, attacker, P1, FROM);
    for tech in research {
        t.grant_at(1, P1, *tech);
    }
    for &(kind, at) in victims {
        if kind == ObjectKind::Arsenal {
            t.debug_at(
                1,
                DebugCommand::Spawn {
                    kind,
                    owner: Some(P2),
                    at: SpawnAt::Tile(TilePos::new(8, 3)),
                    orientation: Default::default(),
                },
            );
        } else {
            t.spawn_unit_at(1, kind, P2, at);
        }
    }
    let spot = if victims.iter().any(|v| v.0 == ObjectKind::Arsenal) {
        ARSENAL_AT
    } else {
        SPOT
    };
    t.order_at(2, P1, &[ATTACKER], OrderKind::AttackGround(spot), false);
    t
}

fn strikes(t: &TestSim, target: ObjectId) -> Vec<Strike> {
    t.events()
        .iter()
        .filter_map(|&(tick, ref e)| match *e {
            SimEvent::Hit {
                target: hit,
                damage,
                shield_damage,
                ..
            } if hit == target => Some(Strike {
                tick,
                damage,
                shield_damage,
            }),
            _ => None,
        })
        .collect()
}

fn attack_ticks(t: &TestSim) -> Vec<Tick> {
    t.events()
        .iter()
        .filter(|(_, e)| match e {
            SimEvent::Attacked { attacker, .. } => *attacker == ATTACKER,
            SimEvent::ProjectileLaunched { shooter, .. } => *shooter == ATTACKER,
            _ => false,
        })
        .map(|&(tick, _)| tick)
        .collect()
}

fn died(t: &TestSim, id: ObjectId) -> bool {
    t.events()
        .iter()
        .any(|(_, e)| matches!(e, SimEvent::Died { id: dead, .. } if *dead == id))
}

/// The first hit of `attacker` on `victim`, standing 200 su apart.
fn first_hit(attacker: ObjectKind, victim: ObjectKind) -> Strike {
    let mut t = duel(attacker, victim, 200.0);
    t.run_until(300);
    strikes(&t, VICTIM)
        .first()
        .copied()
        .unwrap_or_else(|| panic!("{attacker:?} hits {victim:?}"))
}

/// The hits of `attacker` on a dummy 256 su off, a Field Engineer, until it dies or 400 ticks pass.
fn on_a_dummy(attacker: ObjectKind, research: &[Tech]) -> Vec<Strike> {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, attacker, P1, FROM)
        .spawn_unit_at(1, ObjectKind::FieldEngineer, P2, FROM + Vec2::new(256.0, 0.0))
        .order_at(2, P1, &[ATTACKER], OrderKind::Attack(VICTIM), false);
    for tech in research {
        t.grant_at(1, P1, *tech);
    }
    t.run_until(400);
    strikes(&t, VICTIM)
}

/// The ticks between a unit's consecutive hits on a dummy, and the damage of each.
fn rhythm(attacker: ObjectKind) -> (Vec<u32>, Vec<f32>) {
    let hits = on_a_dummy(attacker, &[]);
    assert!(hits.len() >= 2, "{attacker:?} hits a dummy at least twice: {hits:?}");
    (
        hits.windows(2).map(|w| w[1].tick - w[0].tick).collect(),
        hits.iter().map(|h| h.damage).collect(),
    )
}

/// `systems/units.md > Infantry relationships > Damage per shot`: a single hit, after the target's armour. A
/// Peacekeeper (8) kills a Militant (45 HP, no armour) in 6 hits.
#[test]
fn single_hits_take_the_targets_armour() {
    let hit = |a, v| {
        let h = first_hit(a, v);
        (h.damage, h.shield_damage)
    };
    use ObjectKind::*;
    assert_eq!(hit(Peacekeeper, Militant), (8.0, 0.0));
    assert_eq!(hit(Militant, Peacekeeper), (3.0, 0.0));
    assert_eq!(hit(Gunner, Guard), (13.0, 0.0));
    assert_eq!(hit(Guard, Militant), (8.0, 0.0));
    assert_eq!(hit(Guard, Peacekeeper), (7.0, 0.0));
    // A Rifle Legionnaire's 15 Shields take the 8 whole (`systems/combat.md > Shields`).
    assert_eq!(hit(Guard, RifleLegionnaire), (0.0, 8.0));
    assert_eq!(hit(SabreLegionnaire, Militant), (12.0, 0.0));
    assert_eq!(hit(SabreLegionnaire, Peacekeeper), (11.0, 0.0));
    assert_eq!(hit(SabreLegionnaire, Guard), (11.0, 0.0));

    let mut t = duel(Peacekeeper, Militant, 200.0);
    t.run_until(400);
    assert_eq!(strikes(&t, VICTIM).len(), 6, "45 HP over 8 a hit");
    assert!(died(&t, VICTIM));
}

/// `systems/units.md > Infantry relationships > Phase splits` (the cycle of each unit's phases) with its Damage per
/// shot: the time between a unit's hits on a dummy, and what each does.
#[test]
fn the_rates_on_a_dummy() {
    use ObjectKind::*;
    // (attacker, damage, ticks between hits)
    let table = [
        (Peacekeeper, 8.0, SECOND),
        (Militant, 4.0, 20),
        (Guard, 8.0, 24),
        (SabreLegionnaire, 12.0, 28),
        (RifleLegionnaire, 10.0, 40),
        (SlingerRifle, 10.0, 40),
        (Gunner, 14.0, 48),
        (Agent, 5.0, 28),
        (Recruit, 3.0, 24),
        (Psion, 25.0, SECOND),
    ];
    for (kind, damage, cycle) in table {
        let (gaps, damages) = rhythm(kind);
        assert!(
            gaps.iter().all(|&g| g == cycle),
            "{kind:?} every {cycle} ticks: {gaps:?}"
        );
        assert!(
            damages.iter().all(|&d| d == damage),
            "{kind:?} for {damage}: {damages:?}"
        );
    }
    // A Peacekeeper's 8 a second is 1.25 times a Militant's 4 every 20 ticks.
    let (peacekeeper, militant) = (8.0 / SECOND as f32, 4.0 / 20.0);
    assert!(near(peacekeeper / militant, 1.25));
}

/// A Psion (25, armour 0 against a Peacekeeper's 1) hits a Peacekeeper (75 HP, armour 1) for 24: four hits kill it.
#[test]
fn a_psion_kills_a_peacekeeper_in_four_hits() {
    let mut t = duel(ObjectKind::Psion, ObjectKind::Peacekeeper, 200.0);
    t.run_until(400);
    let hits = strikes(&t, VICTIM);
    assert_eq!(hits.iter().map(|h| h.damage).collect::<Vec<_>>(), [24.0; 4]);
    assert!(died(&t, VICTIM));
}

/// The gaps between a unit's shots at an Arsenal: a Rocketman's missile every 2.5 s, a Grenadier's grenade every
/// 1.5 s.
#[test]
fn the_area_attackers_rates_on_a_building() {
    for (kind, cycle) in [(ObjectKind::Rocketman, 80), (ObjectKind::Grenadier, 48)] {
        let mut t = siege(kind);
        t.run_until(400);
        let ticks = attack_ticks(&t);
        assert!(ticks.len() >= 3, "{kind:?}: {ticks:?}");
        assert!(ticks.windows(2).all(|w| w[1] - w[0] == cycle), "{kind:?}: {ticks:?}");
    }
}

/// The silhouette's area of `kind` (`ObjectDef::area`: a round one's, its circle's).
fn area_of(kind: ObjectKind) -> f32 {
    kind.def().area()
}

/// `systems/combat.md > AoEDamage`: a unit's share of a blast is its Damage over the blast's area by the part of the
/// blast inside the unit; a unit wholly inside takes `Damage x its area / the blast's`. The design gives the Rocketman's
/// share of a light unit as about 18 and of a heavy one as about 41 (its 15 Shields and the rest in HP).
#[test]
fn a_rockets_blast_shares_by_area() {
    let blast = PI * 32.0 * 32.0;
    let mut t = blast_at(ObjectKind::Rocketman, &[(ObjectKind::Militant, SPOT)], &[]);
    t.run_until(60);
    let militant = strikes(&t, VICTIM)[0];
    assert!(
        near(militant.damage, 100.0 * area_of(ObjectKind::Militant) / blast),
        "{militant:?}"
    );
    assert_eq!(militant.damage.round(), 18.0, "the design's about 18");
    // A building larger than the blast takes 100 before armour: its armour is its PointArmor for each light infantry
    // area the blast covers of it (`systems/units.md > FullArmor`).
    let arsenal = ObjectKind::Arsenal.def().armor.point;
    let mut t = blast_at(ObjectKind::Rocketman, &[(ObjectKind::Arsenal, ARSENAL_AT)], &[]);
    t.run_until(60);
    let building = strikes(&t, VICTIM)[0];
    assert!(
        near(building.damage, 100.0 - arsenal * blast / combat::LIGHT_INFANTRY_AREA),
        "{building:?}"
    );

    let mut t = blast_at(ObjectKind::Rocketman, &[(ObjectKind::RifleLegionnaire, SPOT)], &[]);
    t.run_until(60);
    let legionnaire = strikes(&t, VICTIM)[0];
    let share = 100.0 * area_of(ObjectKind::RifleLegionnaire) / blast;
    assert_eq!(legionnaire.shield_damage, 15.0);
    assert!(near(legionnaire.damage, share - 15.0), "{legionnaire:?}: {share}");
    assert!(
        (share - 41.0).abs() < 1.5,
        "the design's about 41 to a heavy unit, 2.3 times a light one's: {share}"
    );

    // Three of the 17.8 kill a Militant (45 HP).
    let mut t = blast_at(ObjectKind::Rocketman, &[(ObjectKind::Militant, SPOT)], &[]);
    t.run_until(400);
    assert_eq!(strikes(&t, VICTIM).len(), 3);
    assert!(died(&t, VICTIM));
}

/// A Grenadier's grenade (75 over 48 su): about 6 to a Militant wholly inside, and to each of a clump; a building
/// larger than the blast takes 75 before armour.
#[test]
fn a_grenades_blast_shares_by_area() {
    let blast = PI * 48.0 * 48.0;
    let clump = [
        (ObjectKind::Militant, SPOT),
        (ObjectKind::Militant, SPOT + Vec2::new(-29.0, 0.0)),
        (ObjectKind::Militant, SPOT + Vec2::new(29.0, 0.0)),
    ];
    let mut t = blast_at(ObjectKind::Grenadier, &clump, &[]);
    t.run_until(80);
    for id in 2..=4 {
        let hit = strikes(&t, ObjectId(id))[0];
        assert!(
            near(hit.damage, 75.0 * area_of(ObjectKind::Militant) / blast),
            "{id}: {hit:?}"
        );
        assert_eq!(hit.damage.round(), 6.0, "the design's about 6");
    }
    let mut t = blast_at(ObjectKind::Grenadier, &[(ObjectKind::Arsenal, ARSENAL_AT)], &[]);
    t.run_until(80);
    let arsenal = ObjectKind::Arsenal.def().armor.point;
    let building = strikes(&t, VICTIM)[0];
    assert!(
        near(building.damage, 75.0 - arsenal * blast / combat::LIGHT_INFANTRY_AREA),
        "{building:?}"
    );
}

/// `factions/colonists/units/slinger_missile.md`: a salvo of three missiles on three consecutive ticks, 5 each: 15 on
/// an unarmoured aircraft (a Sparrow), 12 on one of PointArmor 1 (a Hornet); about 2.3 times a Militant's damage over
/// the same time on the unarmoured one.
#[test]
fn a_slingers_salvo() {
    let on = |victim| {
        let mut t = duel(ObjectKind::SlingerMissile, victim, 150.0);
        t.run_until(200);
        (strikes(&t, VICTIM), attack_ticks(&t))
    };
    let (sparrow, launches) = on(ObjectKind::Sparrow);
    assert!(sparrow.len() >= 6, "{sparrow:?}");
    assert_eq!(sparrow[1].tick, sparrow[0].tick + 1);
    assert_eq!(sparrow[2].tick, sparrow[1].tick + 1);
    assert_eq!(sparrow[..3].iter().map(|h| h.damage).sum::<f32>(), 15.0);
    // The salvos' launches, not their landings: a Slinger closes in between salvos, so flights shorten.
    assert_eq!(launches[1], launches[0] + 1);
    assert_eq!(launches[2], launches[1] + 1);
    let salvo_gap = launches[3] - launches[0];
    assert_eq!(salvo_gap, SECOND, "a salvo a second");
    let (hornet, _) = on(ObjectKind::Hornet);
    assert_eq!(hornet[..3].iter().map(|h| h.damage).sum::<f32>(), 12.0);

    let mut t = duel(ObjectKind::Militant, ObjectKind::Sparrow, 150.0);
    t.run_until(200);
    let militant = strikes(&t, VICTIM);
    let (damage, gap) = (militant[0].damage, (militant[1].tick - militant[0].tick) as f32);
    let ratio = (15.0 / salvo_gap as f32) / (damage / gap);
    assert!(
        near(ratio, 2.34375),
        "the exact ratio, which the design rounds to about 2.3: {ratio}"
    );
}

/// What a unit does while attacking an Arsenal, over its second cycle: the ticks from a shot to the next, how many
/// of them it can move in, and how many from the shot it can't.
fn mobility(kind: ObjectKind) -> (u32, u32, u32) {
    let mut t = siege(kind);
    let mut free = vec![false; 1];
    while attack_ticks(&t).len() < 3 {
        assert!(t.sim().tick() < 500, "{kind:?} shoots three times");
        t.step();
        free.push(combat::may_move(t.sim().object(ATTACKER).expect("alive")));
    }
    let ticks = attack_ticks(&t);
    let (a, b) = (ticks[1] as usize, ticks[2] as usize);
    let movable = free[a..b].iter().filter(|&&f| f).count() as u32;
    let still_after_the_hit = free[a..b].iter().take_while(|&&f| !f).count() as u32;
    ((b - a) as u32, movable, still_after_the_hit)
}

/// `systems/units.md > Infantry relationships > Phase splits`, with `systems/combat.md > UnitBaseSource` (a unit
/// moves only while it reloads, and from a shot to the Cooldown's end it can't). The movement step runs before the
/// attack's, so a unit also moves in the tick its next Aiming begins: it moves in its Reload's ticks and one more. A
/// Peacekeeper (Cooldown 4, Reload 22) moves 23 of each 32 ticks and stands still 4 after the hit; a Gunner (14, 14)
/// 15 of 48 and 14; a Sabre (14, 5) 6 of 28 and 14; a Recruit (12, 4) 5 of 24 and 12; a Psion (10, 13) 14 of 32 and
/// 10. A Grenadier's launch frees its base (`systems/combat.md > DoublyDisjointed`): it moves through its Cooldown
/// (17) and Reload (24) and the tick its Aiming begins, 42 of 48.
#[test]
fn the_phases_let_a_unit_move() {
    use ObjectKind::*;
    assert_eq!(mobility(Peacekeeper), (32, 23, 4));
    assert_eq!(mobility(Gunner), (48, 15, 14));
    assert_eq!(mobility(SabreLegionnaire), (28, 6, 14));
    assert_eq!(mobility(Recruit), (24, 5, 12));
    assert_eq!(mobility(Grenadier), (48, 42, 0));
    assert_eq!(mobility(Psion), (32, 14, 10));
}

/// A level of an upgrade line, each level a tech.
fn levels(three: [Tech; 3]) -> Vec<Tech> {
    three.to_vec()
}

/// The upgrades at level 3 (`factions/gdo/units/rocketman.md`, `factions/syndicate/units/grenadier.md`,
/// `factions/cults/units/gunner.md`, `factions/colonists/units/psion.md`): a Rocketman's missile does 160 in all over
/// its blast (about 28.5 to a Militant wholly inside), a Grenadier's grenade 120, a Gunner hits for 23, a Psion for 37.
#[test]
fn the_upgrades_at_level_three() {
    let missiles = levels([Tech::MissileWeaponsL1, Tech::MissileWeaponsL2, Tech::MissileWeaponsL3]);
    let mut t = blast_at(ObjectKind::Rocketman, &[(ObjectKind::Militant, SPOT)], &missiles);
    t.run_until(60);
    let share = strikes(&t, VICTIM)[0].damage;
    assert!(
        near(share, 160.0 * area_of(ObjectKind::Militant) / (PI * 32.0 * 32.0)),
        "{share}"
    );
    assert!((share - 28.48).abs() < 0.01, "about 28.5: {share}");

    let explosive = levels([
        Tech::ExplosiveWeaponsL1,
        Tech::ExplosiveWeaponsL2,
        Tech::ExplosiveWeaponsL3,
    ]);
    let mut t = blast_at(ObjectKind::Grenadier, &[(ObjectKind::Militant, SPOT)], &explosive);
    t.run_until(80);
    let share = strikes(&t, VICTIM)[0].damage;
    assert!(
        near(share, 120.0 * area_of(ObjectKind::Militant) / (PI * 48.0 * 48.0)),
        "{share}"
    );

    let tuning = levels([Tech::GunTuningL1, Tech::GunTuningL2, Tech::GunTuningL3]);
    assert_eq!(on_a_dummy(ObjectKind::Gunner, &tuning)[0].damage, 23.0);
    let energy = levels([Tech::EnergyWeaponsL1, Tech::EnergyWeaponsL2, Tech::EnergyWeaponsL3]);
    assert_eq!(on_a_dummy(ObjectKind::Psion, &energy)[0].damage, 37.0);
}
