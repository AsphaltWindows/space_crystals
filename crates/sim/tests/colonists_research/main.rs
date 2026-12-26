//! The Colonists' research with the real data (`factions/colonists/structures/README.md > Upgrade Layout`,
//! `core/tech_and_research.md > Research`), through the gate: a level queued at its building, paid and completed; each
//! level behind the one before it with no building required; and the lines' effects on units made before and after
//! a level alike (the Adaptive armour lines, Energy Weapons on the Demolisher and the Lancer, Antimatter Generators on
//! the Warden's torpedoes: `factions/colonists/units/*.md > Upgrades per level`).
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly, auto-targeting is off.

mod drone_mining;
mod low_latency;
mod one_offs;
mod shield_generators;

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    Reject, SimEvent, SpawnAt, Tech, Tick, TilePos, Vec2,
};

use ObjectKind::{
    Demolisher, Drone, EgressNode, ExophysicsEngine, FusionCore, Lancer, Recruit, StructuralAnalyzer, Warden,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const ANALYZER: ObjectId = ObjectId(2);
const FUSION_CORE: ObjectId = ObjectId(3);
const EXOPHYSICS: ObjectId = ObjectId(4);

const BANK: u32 = 2000;

fn flat() -> String {
    vec![".".repeat(40); 20].join("\n")
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// Player 1: an Egress Node (1) and a Structural Analyzer (2), a Fusion Core (3) and an Exophysics Engine (4), with
/// [`BANK`] Space Crystals; player 2 a Recruitment Hall (5, 1000 HP) far off in the south-east. Auto-targeting off.
fn colonists() -> TestSim {
    let mut t = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(EgressNode, Some(P1), tile(1, 1))
        .spawn(StructuralAnalyzer, Some(P1), tile(12, 2))
        .spawn(FusionCore, Some(P1), tile(18, 2))
        .spawn(ExophysicsEngine, Some(P1), tile(24, 2))
        .spawn(ObjectKind::RecruitmentHall, Some(P2), tile(34, 15))
        .start();
    t.without_auto_targeting();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: BANK,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.run_until(2);
    t
}

fn research(building: ObjectId, tech: Tech) -> Command {
    Command::Production {
        objects: vec![building],
        command: ProductionCommand::Research(tech),
    }
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).expect("in the game").crystals
}

fn techs(t: &TestSim) -> Vec<Tech> {
    t.sim().player(P1).expect("in the game").techs.iter().copied().collect()
}

fn completed(t: &TestSim) -> Vec<(Tick, ObjectId, Tech)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ResearchCompleted { producer, tech } => Some((*tick, producer, tech)),
            _ => None,
        })
        .collect()
}

/// Queues `tech` at `building` in the next tick and runs until it completes, within `frames` ticks: the ticks it took,
/// from the tick it was queued to the tick it completed, both counted.
fn research_to_completion(t: &mut TestSim, building: ObjectId, tech: Tech, frames: Tick) -> Tick {
    let start = t.sim().tick() + 1;
    let before = completed(t).len();
    t.at(start, P1, research(building, tech));
    t.run_until(start);
    while completed(t).len() == before {
        assert!(t.sim().tick() < start + frames, "{tech:?} not done in {frames} ticks");
        t.step();
    }
    let (done, producer, done_tech) = *completed(t).last().expect("completed");
    assert_eq!((producer, done_tech), (building, tech));
    done - start + 1
}

/// Spawns a unit of `kind` of `owner`'s at `at` in the next tick: its id.
fn spawn(t: &mut TestSim, kind: ObjectKind, owner: PlayerId, at: Vec2) -> ObjectId {
    let now = t.sim().tick() + 1;
    t.spawn_unit_at(now, kind, owner, at);
    t.run_until(now);
    (t.sim().objects())
        .filter(|o| o.kind == kind && o.owner == Some(owner))
        .map(|o| o.id)
        .max()
        .expect("spawned")
}

fn armor(t: &TestSim, id: ObjectId) -> f32 {
    t.sim()
        .object(id)
        .expect("on the map")
        .armor_with(t.sim().research())
        .point
}

/// Every hit on `target` so far: its tick and the HP and Shields it took together.
fn hits_on(t: &TestSim, target: ObjectId) -> Vec<(Tick, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                target: hit,
                damage,
                shield_damage,
                ..
            } if hit == target => Some((*tick, damage + shield_damage)),
            _ => None,
        })
        .collect()
}

/// Adaptive Suits Level 1 at the Structural Analyzer: queued, 100 Space Crystals paid, complete in 1920 frames at 32 a second.
#[test]
fn adaptive_suits_1_costs_100_and_takes_960_frames_at_a_structural_analyzer() {
    let mut t = colonists();
    let before = crystals(&t);
    let frames = research_to_completion(&mut t, ANALYZER, Tech::AdaptiveSuitsL1, 2000);
    assert_eq!(frames, 1920);
    assert_eq!(crystals(&t), before - 100);
    assert_eq!(techs(&t), [Tech::AdaptiveSuitsL1]);
}

/// Level 2 is refused until Level 1 completes (`Reject::RequiresTech`), and then needs no other building: the
/// Structural Analyzer alone takes it, at its price of 100 Space Crystals and 100 Alloys, charged as 200 Space Crystals
/// (`sc_sim::defs::ColonistsRules::refined_as_crystals`).
#[test]
fn level_2_is_refused_until_level_1_completes_and_needs_no_building() {
    let mut t = colonists();
    let level_2 = || research(ANALYZER, Tech::AdaptiveSuitsL2);
    assert_eq!(
        validate(&t, level_2()),
        Err(Reject::RequiresTech(Tech::AdaptiveSuitsL1))
    );
    research_to_completion(&mut t, ANALYZER, Tech::AdaptiveSuitsL1, 2000);
    assert_eq!(validate(&t, level_2()), Ok(()));
    let before = crystals(&t);
    assert_eq!(
        research_to_completion(&mut t, ANALYZER, Tech::AdaptiveSuitsL2, 2600),
        2400
    );
    assert_eq!(crystals(&t), before - 200);
}

/// After Adaptive Plating 1 a Drone's armour is +1/+1 and a Demolisher's +1/+2, the units made before it and those
/// made after alike.
#[test]
fn adaptive_plating_1_raises_the_drones_and_the_demolishers_point_armour_by_1() {
    let mut t = colonists();
    let at = |n: f32| Vec2::new(400.0 + 100.0 * n, 800.0);
    let (drone, demolisher) = (
        spawn(&mut t, Drone, P1, at(0.0)),
        spawn(&mut t, Demolisher, P1, at(1.0)),
    );
    let (d0, m0) = (armor(&t, drone), armor(&t, demolisher));
    research_to_completion(&mut t, ANALYZER, Tech::AdaptivePlatingL1, 2000);
    let (new_drone, new_demolisher) = (
        spawn(&mut t, Drone, P1, at(2.0)),
        spawn(&mut t, Demolisher, P1, at(3.0)),
    );
    for (unit, base) in [(drone, d0), (new_drone, d0), (demolisher, m0), (new_demolisher, m0)] {
        assert_eq!(armor(&t, unit), base + 1.0, "{unit:?}");
    }
}

/// The Demolisher's beam at `target` for 800 frames from now: (its first hit, its greatest) of the new hits.
fn demolisher_beam(t: &mut TestSim, demolisher: ObjectId, target: ObjectId) -> (f32, f32) {
    let seen = hits_on(t, target).len();
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[demolisher], OrderKind::Attack(target), false);
    t.run_until(now + 800);
    let hits = &hits_on(t, target)[seen..];
    (hits[0].1, hits.iter().map(|h| h.1).fold(0.0, f32::max))
}

/// A Demolisher's hits at a Recruitment Hall (less its armour), with Energy Weapons 1: 7 at first, 1 more than its 6,
/// the ramp still stopping at its cap of 18 (`systems/mechanics/damage_ramp.md > Rules`), for the one made before the
/// level as for the one made after it.
#[test]
fn energy_weapons_1_gives_a_demolisher_7_a_hit_and_still_18_at_full_ramp() {
    let mut t = colonists();
    let target = ObjectId(5);
    let at = Vec2::new(34.0 * 64.0 - 400.0, 15.0 * 64.0 + 64.0);
    let point = armor(&t, target);
    let old = spawn(&mut t, Demolisher, P1, at);
    let before = demolisher_beam(&mut t, old, target);
    // The Hall's PointArmor comes off each hit: 6 and 18 raw.
    assert_eq!(before, (6.0 - point, 18.0 - point), "before the level");
    t.order_at(t.sim().tick() + 1, P1, &[old], OrderKind::Stop, false);
    research_to_completion(&mut t, FUSION_CORE, Tech::EnergyWeaponsL1, 2000);
    let after = demolisher_beam(&mut t, old, target);
    assert_eq!(after, (7.0 - point, 18.0 - point), "the Demolisher made before it");
}

/// A Lancer's first hit, with its target touching its front (42 su from its centre to the target's edge, its half
/// length) and at its Range of 2 grid units, gains 1 with Energy Weapons 1 (the ramp starts at 2): 1 and 1 become 2 and
/// 2.
#[test]
fn energy_weapons_1_adds_1_to_a_lancers_hit_at_its_nearest_and_farthest_distances() {
    let mut hits = Vec::new();
    for researched in [false, true] {
        for gap in [42.0 / 64.0, 2.0] {
            let mut t = colonists();
            if researched {
                research_to_completion(&mut t, FUSION_CORE, Tech::EnergyWeaponsL1, 2000);
            }
            let lancer = spawn(&mut t, Lancer, P1, Vec2::new(200.0, 1000.0));
            let radius = sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;
            let victim = spawn(&mut t, Recruit, P2, Vec2::new(200.0 + radius + gap * 64.0, 1000.0));
            let now = t.sim().tick() + 1;
            t.order_at(now, P1, &[lancer], OrderKind::Attack(victim), false);
            t.run_until(now + 40);
            hits.push(hits_on(&t, victim).first().expect("a hit").1);
        }
    }
    assert_eq!(hits, [1.0, 1.0, 2.0, 2.0]);
}

/// A Warden's torpedo deals 15 more with each level of Antimatter Generators (the blast's hits on the target, in the
/// tick of the first one after each aim: a Recruitment Hall, which a few torpedoes do not kill), level by level.
#[test]
fn a_wardens_torpedo_gains_15_in_all_a_level() {
    let mut totals = Vec::new();
    let mut t = colonists();
    let target = ObjectId(5);
    let warden = spawn(&mut t, Warden, P1, Vec2::new(34.0 * 64.0 - 350.0, 15.0 * 64.0 + 64.0));
    let tiers = [
        Tech::AntimatterGeneratorsL1,
        Tech::AntimatterGeneratorsL2,
        Tech::AntimatterGeneratorsL3,
    ];
    for level in 0..4 {
        if level > 0 {
            research_to_completion(&mut t, EXOPHYSICS, tiers[level - 1], 4000);
        }
        let now = t.sim().tick() + 1;
        let seen = hits_on(&t, target).len();
        t.order_at(now, P1, &[warden], OrderKind::Attack(target), false);
        for _ in 0..400 {
            t.step();
            if hits_on(&t, target).len() > seen {
                break;
            }
        }
        assert!(hits_on(&t, target).len() > seen, "no hit at level {level}");
        t.order_at(t.sim().tick() + 1, P1, &[warden], OrderKind::Stop, false);
        t.run_until(t.sim().tick() + 2);
        let hits = &hits_on(&t, target)[seen..];
        let first = hits.first().expect("the torpedo hit").0;
        totals.push(hits.iter().filter(|h| h.0 == first).map(|h| h.1).sum::<f32>());
    }
    let gains: Vec<f32> = totals.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(gains.iter().all(|g| (g - 15.0).abs() < 0.01), "{totals:?}");
}

/// A Warden made before Antimatter Generators 1 and one made after it hit alike, each torpedo 15 more than the
/// level before: the research is read when the torpedo lands, not when its Warden was made.
#[test]
fn a_warden_made_before_antimatter_generators_1_hits_like_one_made_after() {
    let mut t = colonists();
    let target = ObjectId(5);
    let at = |dy: f32| Vec2::new(34.0 * 64.0 - 350.0, 15.0 * 64.0 + 64.0 + dy);
    let old = spawn(&mut t, Warden, P1, at(0.0));
    research_to_completion(&mut t, EXOPHYSICS, Tech::AntimatterGeneratorsL1, 4000);
    let new = spawn(&mut t, Warden, P1, at(10.0));
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[old, new], OrderKind::Attack(target), false);
    t.run_until(now + 300);
    let first = |warden: ObjectId| {
        (t.events().iter())
            .find_map(|(_, e)| match *e {
                SimEvent::Hit {
                    attacker,
                    target: hit,
                    damage,
                    shield_damage,
                    ..
                } if attacker == warden && hit == target => Some(damage + shield_damage),
                _ => None,
            })
            .expect("a hit")
    };
    assert_eq!(first(old), first(new));
    assert!(
        first(old)
            > 100.0 - armor(&t, target) * std::f32::consts::PI * 48.0 * 48.0 / sc_sim::combat::LIGHT_INFANTRY_AREA,
        "level 1 adds to the 100 base: {}",
        first(old)
    );
}
