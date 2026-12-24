//! Golden hashes (`docs/architecture/replays-and-golden-hashes.md > Replays and golden hashes`): sixty-eight small
//! games, defined below and in
//! `colonists.rs`, `syndicate.rs`, `cults.rs` and the others and recorded as replays in `tests/golden/`, each with the
//! state hash at tick 0, every 32 ticks and at its end (`harness.rs`). A run must give the blessed hashes: a change
//! that alters how any of these games plays out fails here, at the first checkpoint that differs. Each game is
//! checked by the invariants after every step, as a `TestSim` game is (`sc_sim::testing::invariants`). The replays
//! play in the client too (`cargo run -- --replay crates/sim/tests/golden/<name>.json`).
//!
//! When the change is intended, re-bless the files and review the diff (the checkpoint hashes) before committing:
//!
//! ```sh
//! SC_BLESS=1 cargo test -p sc_sim golden
//! ```
//!
//! The games are defined in `units.rs` (small games of units on test maps: a duel, an AttackMove battle, a group move
//! through a choke, a patrol and a chase into the fog), `gdo.rs` (the GDO opening on `dev_skirmish`), `colonists.rs`
//! (the Colonists' sixteen), `syndicate.rs` (the Syndicate's two), `cults.rs` (the Cults' two), `cults_bastion.rs` (a
//! Bastion built, boarded, driven and brought down), `garrison.rs` (a Garrison's four against Agents and Grenadiers),
//! `bunker.rs` (a Bunker built by a Field Engineer, its four Peacekeepers firing on Agents, one of them with its shield
//! lowered, and out alive as it falls), `altar.rs` (three Militants augmented at an Altar, against Agents), `temple.rs`
//! (a Temple's research completing while Militants fight Agents), `shroud.rs` (three Disciples' clouds over Militants
//! under fire, joining and splitting), `shrine.rs` (a manned Shrine's heal over Militants mid-fight and its boost of a
//! Disciple's energy), `air.rs` (an Airstrip's three Sparrows taking off and strafing a Militant and a Guard),
//! `anti_air.rs` (an Arsenal placed, three Rocketmen trained and two circling Sparrows shot down by Target Locks),
//! `vehicles.rs` (a Junkyard's two Seekers driving out and fighting two Militants and two Guards), `hand_of_heaven.rs`
//! (a Junkyard's Hand of Heaven shelling a Deployment Center from beyond its own sight, a Recruit spotting, and driving
//! off as its last missile flies), `prayer_mobile.rs` (a Prayer-mobile's Inspire on a group of Recruits, and another's
//! Suppress over a fight), `syndicate_vehicles.rs` (a Vehicle Assembly's three Assault Bikes out of the Tunnel Network,
//! shelling a group of Guards), `drones.rs` (a Drone Operator trained for a Supply, and its four drones' four ends),
//! `defense.rs` (a Radar Station's scans, and a Defense System's two Missile Turrets against a Sparrow raid, at low
//! Power and then full), `factory.rs` (a Factory's two Raptors and two Twisters parking round its rally point, then
//! fighting Recruits and Sparrows), `mines.rs` (a Twister's mine laid, set off by a Recruit and blasting), `outpost.rs`
//! (a Prospector's deploy into an Outpost, and a Generator placed in its build area), `syndicate_air.rs` (an Aerospace
//! Assembly's three Phantoms out of a Tier 3 Tunnel's air exit door, rising, fighting a Sparrow and two Peacekeepers,
//! and back in by its air entry door), `artillery.rs` (a Factory's Artillery Rig deploying where its Move ends, holding
//! an Attack given meanwhile and dropping a Shift-Move, shelling Militants a Peacekeeper spots, and undeploying),
//! `syndicate_null_chamber.rs` (a Null Chamber built while five Guards wait inside, their turns four at a time, and
//! their buff against three Peacekeepers' hits), `mirage.rs` (a Disciple's illusions dying of double damage under two
//! Guards' fire, a recast, and the Disciple's death taking its new set along), `airfield.rs` (an Airfield's four
//! Hornets landed on its slots, raiding a block of Recruits with their bursts, flying home by themselves to land and
//! rearm, and raiding again), `syndicate_sludge.rs` (two Shadebringers' trails slowing four Peacekeepers across them,
//! one backing up over its own, and a Vault refilling both tanks at once in the network), `syndicate_smoke.rs` (a
//! Shadebringer's wall of smoke hiding a Guard from a Peacekeeper until it clears), `syndicate_lasers.rs` (a Vehicle
//! Assembly's Laser Battery surging at a Factory until its battery is empty, Amplifying, deploying and shooting down a
//! Sparrow), `syndicate_relay.rs` (two deployed Laser Batteries relaying through a chain of three Prisms, the armed
//! Prism shooting a Peacekeeper down, and the chain broken by a Prism destroyed), `syndicate_transport.rs` (a Vehicle
//! Assembly's Subterranean Transport boarding four Guards, crushing a line of Peacekeepers, unloading them in a ring,
//! into the Tunnel and out loaded, and dying with its two passengers), `syndicate_burrow.rs` (a loaded Transport
//! burrowing, driving under a Factory and through cliffs unseen by their owner, and surfacing on a plateau to unload),
//! `syndicate_specter.rs` (a Specter bombing a Militant that a Guard has shot down, flying its queued Move unarmed,
//! then home through a Tier 3 Tunnel's air door to re-arm inside, and out again armed), `labs.rs` (the Propulsion Labs'
//! Automated Rearming halving a Hornet's rearm and Expanded Cargo Bay doubling a Supply Chopper's infantry),
//! `grenade.rs` (two Guards' Sonic Grenades slowing a clump of Grenadiers but not the vehicle among them, and one
//! rearmed at a Vault to throw again), `dragonflies.rs` (Propulsion Labs constructed and the Airfield's Dragonfly
//! trained, four Dragonflies landing on its slots by their landing approach, a raid on four Sparrows with a missile
//! each, home by themselves to land and rearm, and a sortie), `supplies.rs` (a Supply Tower's free chopper on its
//! schedule, a trained one attached to a Tower without one, sharing a station with a Syndicate Agent, and the GDO's
//! Supplies spent), `start_jitter.rs` (twelve Peacekeepers sent across a small map with the start jitter on,
//! setting off over three ticks, and redirected while walking, each walking on for its wait) and below (the Riot
//! Shield game), and every test is below.

mod air;
mod airfield;
mod altar;
mod anti_air;
mod artillery;
mod bunker;
mod colonists;
mod colonists_research;
mod cults;
mod cults_bastion;
mod cults_pilgrim;
mod cults_research;
mod defense;
mod dragonflies;
mod drones;
mod factory;
mod garrison;
mod gdo;
mod gdo_airlift;
mod grenade;
mod hand_of_heaven;
mod harness;
mod labs;
mod mines;
mod mirage;
mod outpost;
mod prayer_mobile;
mod research;
mod shrine;
mod shroud;
mod start_jitter;
mod supplies;
mod syndicate;
mod syndicate_air;
mod syndicate_burrow;
mod syndicate_lasers;
mod syndicate_null_chamber;
mod syndicate_relay;
mod syndicate_research;
mod syndicate_sludge;
mod syndicate_smoke;
mod syndicate_specter;
mod syndicate_transport;
mod syndicate_vehicles;
mod temple;
mod units;
mod vehicles;

use std::collections::BTreeMap;

use sc_sim::testing::ScenarioBuilder;
use sc_sim::testing::build_order::{Books, BuildOrder, Order};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId,
    ProductionCommand, SU_PER_GU, Scenario, ShieldMode, Sim, SimConfig, SimEvent, SpawnAt, Target, Tech, Tick, TilePos,
    Vec2, riot_shield, scenarios, secs,
};

use gdo::gdo_opening;
use harness::{Game, Script, golden, play};
use units::{attack_move_battle, choke_group_move, duel_3v3, fog_chase, patrol};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const PK: ObjectKind = ObjectKind::Peacekeeper;
const GUARD: ObjectKind = ObjectKind::Guard;

/// Open Plane ground, `w` × `h` tiles.
fn open(w: usize, h: usize) -> String {
    format!("{}\n", ".".repeat(w)).repeat(h)
}

/// A unit's spawn at the centre of tile `(x, y)`.
fn at(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Point(TilePos::new(x, y).center())
}

fn point(x: i32, y: i32) -> Vec2 {
    TilePos::new(x, y).center()
}

fn order(player: PlayerId, units: impl IntoIterator<Item = u32>, kind: OrderKind) -> PlayerCommand {
    PlayerCommand {
        player,
        command: Command::Order {
            units: units.into_iter().map(ObjectId).collect(),
            kind,
            queue: false,
        },
    }
}

/// Player 2 plays the Syndicate, whose unit the Guard is.
fn syndicate_p2(builder: ScenarioBuilder) -> Scenario {
    let mut scenario = builder.build();
    scenario.setup.players[1].faction = Faction::Syndicate;
    scenario
}

/// Player 1's `units` raise (`raise`) or lower their Riot Shields.
fn shield(units: impl IntoIterator<Item = u32>, raise: bool) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: units.into_iter().map(ObjectId).collect(),
            ability: Ability::RiotShield { raise },
        },
    }
}

/// Player 1 gives `player` `tech` (`DebugCommand::CompleteResearch`).
fn grant(player: PlayerId, tech: Tech) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Debug(DebugCommand::CompleteResearch { player, tech }),
    }
}

fn units_of(sim: &Sim, player: PlayerId) -> Vec<&sc_sim::Object> {
    sim.objects().filter(|o| o.owner == Some(player)).collect()
}

/// Player 1, given Shield Training first (a debug command: the Riot Shield's Tech gate, `factions/gdo/units/
/// peacekeeper.md > Riot Shield`), raises the Riot Shields of three Peacekeepers (ids 1–3, `Command::Ability`) and
/// walks them, at half speed, up to a Guard (player 2, id 4), which shoots at them: behind their shields they don't
/// shoot back. On the way #3 lowers its shield and raises it again before it is down. At tick [`SHIELDS_DOWN`] all
/// three lower their shields, and then they kill the Guard; with its Range of 4 the Guard still shoots as they
/// come in, and takes #2 with it. With the Peacekeepers' damage and attack phases (`systems/units.md > Infantry
/// relationships`) the Guard takes longer to kill than it once did, so the game runs to 20 s.
fn riot_shield() -> Game {
    let mut builder = ScenarioBuilder::new(&open(16, 10)).config(SimConfig::DEBUG);
    for y in [4, 5, 6] {
        builder = builder.spawn(PK, Some(P1), at(3, y));
    }
    builder = builder.spawn(GUARD, Some(P2), SpawnAt::Point(point(10, 5) - Vec2::new(18.0, 0.0)));
    Game {
        scenario: syndicate_p2(builder),
        commands: vec![
            (1, grant(P1, Tech::ShieldTraining)),
            (1, shield(1..=3, true)),
            (1, order(P1, 1..=3, OrderKind::Move(Target::Point(point(8, 5))))),
            (secs(1.875), shield([3], false)),
            (secs(2.0), shield([3], true)),
            (SHIELDS_DOWN, shield(1..=3, false)),
        ],
        script: None,
        end: secs(20.0),
        during: |tick, sim| {
            if tick == SHIELDS_DOWN - 1 {
                let guard = sim.object(ObjectId(4)).expect("the Guard lives");
                assert_eq!(guard.hp, Some(120.0), "the shielded Peacekeepers didn't shoot");
                let units = units_of(sim, P1);
                assert!(units.iter().any(|u| u.hp < Some(75.0)), "the Guard shot at them");
                for unit in units {
                    assert_eq!(unit.kind, ObjectKind::PeacekeeperShielded, "#{}", unit.id.0);
                    assert_eq!(riot_shield::mode(unit), Some(ShieldMode::Raised), "#{}", unit.id.0);
                }
            }
        },
        expect: |sim| {
            assert!(sim.object(ObjectId(4)).is_none(), "the Guard is dead");
            let units = units_of(sim, P1);
            let ids: Vec<u32> = units.iter().map(|unit| unit.id.0).collect();
            assert_eq!(ids, [1, 3], "the Guard, with its Range of 4, killed #2 and no other");
            for unit in units {
                assert_eq!(unit.kind, PK, "#{}", unit.id.0);
                assert_eq!(riot_shield::mode(unit), Some(ShieldMode::Lowered), "#{}", unit.id.0);
            }
        },
    }
}

/// [`riot_shield`]: the Peacekeepers lower their shields in this tick.
const SHIELDS_DOWN: Tick = secs(7.5);

#[test]
fn golden_gdo_opening() {
    golden("gdo_opening", gdo_opening);
}

#[test]
fn golden_duel_3v3() {
    golden("duel_3v3", duel_3v3);
}

#[test]
fn golden_attack_move_battle() {
    golden("attack_move_battle", attack_move_battle);
}

#[test]
fn golden_choke_group_move() {
    golden("choke_group_move", choke_group_move);
}

#[test]
fn golden_patrol() {
    golden("patrol", patrol);
}

#[test]
fn golden_fog_chase() {
    golden("fog_chase", fog_chase);
}

#[test]
fn golden_riot_shield() {
    golden("riot_shield", riot_shield);
}

#[test]
fn golden_colonists_opening() {
    golden("colonists_opening", colonists::opening);
}

#[test]
fn golden_colonists_vs_gdo() {
    golden("colonists_vs_gdo", colonists::versus_gdo);
}

#[test]
fn golden_colonists_tech_buildings() {
    golden("colonists_tech_buildings", colonists::tech_buildings);
}

#[test]
fn golden_colonists_slinger() {
    golden("colonists_slinger", colonists::slinger);
}

#[test]
fn golden_colonists_skysling() {
    golden("colonists_skysling", colonists::skysling);
}

#[test]
fn golden_colonists_observer() {
    golden("colonists_observer", colonists::observer);
}

#[test]
fn golden_syndicate_opening() {
    golden("syndicate_opening", syndicate::opening);
}

#[test]
fn golden_syndicate_vs_gdo() {
    golden("syndicate_vs_gdo", syndicate::versus_gdo);
}

#[test]
fn golden_cults_opening() {
    golden("cults_opening", cults::opening);
}

#[test]
fn golden_cults_vs_syndicate() {
    golden("cults_vs_syndicate", cults::versus_syndicate);
}

#[test]
fn golden_cults_bastion() {
    golden("cults_bastion", cults_bastion::cults_bastion);
}

#[test]
fn golden_cults_garrison() {
    golden("cults_garrison", garrison::cults_garrison);
}

#[test]
fn golden_cults_altar() {
    golden("cults_altar", altar::cults_altar);
}

#[test]
fn golden_cults_temple() {
    golden("cults_temple", temple::cults_temple);
}

#[test]
fn golden_cults_shroud() {
    golden("cults_shroud", shroud::cults_shroud);
}

#[test]
fn golden_cults_shrine() {
    golden("cults_shrine", shrine::cults_shrine);
}

#[test]
fn golden_cults_pilgrim() {
    golden("cults_pilgrim", cults_pilgrim::cults_pilgrim);
}

#[test]
fn golden_cults_air() {
    golden("cults_air", air::cults_air);
}

#[test]
fn golden_gdo_anti_air() {
    golden("gdo_anti_air", anti_air::gdo_anti_air);
}

#[test]
fn golden_cults_vehicles() {
    golden("cults_vehicles", vehicles::cults_vehicles);
}

#[test]
fn golden_hand_of_heaven() {
    golden("hand_of_heaven", hand_of_heaven::hand_of_heaven);
}

#[test]
fn golden_cults_prayer_mobile() {
    golden("cults_prayer_mobile", prayer_mobile::cults_prayer_mobile);
}

#[test]
fn golden_syndicate_vehicles() {
    golden("syndicate_vehicles", syndicate_vehicles::syndicate_vehicles);
}

#[test]
fn golden_gdo_drones() {
    golden("gdo_drones", drones::gdo_drones);
}

#[test]
fn golden_gdo_defense() {
    golden("gdo_defense", defense::gdo_defense);
}

#[test]
fn golden_gdo_vehicles() {
    golden("gdo_vehicles", factory::gdo_vehicles);
}

#[test]
#[ignore = "from tick 2800 to 3120 Raptor 12 at (2009, 564) facing 58°, coming round to its Recruit, has its nose \
            on the standing Twister 13's rear left corner: pushed clear each tick and going on from rest, it makes \
            some 0.14 su and 0.2° a tick, and Recruits 5 and 7 stand at the end"]
fn golden_gdo_vehicles_all_fall() {
    play(factory::gdo_vehicles_all_fall);
}

#[test]
fn golden_gdo_mines() {
    golden("gdo_mines", mines::gdo_mines);
}

#[test]
fn golden_gdo_outpost() {
    golden("gdo_outpost", outpost::gdo_outpost);
}

#[test]
fn golden_syndicate_air() {
    golden("syndicate_air", syndicate_air::syndicate_air);
}

#[test]
fn golden_gdo_artillery() {
    golden("gdo_artillery", artillery::gdo_artillery);
}

#[test]
fn golden_syndicate_null_chamber() {
    golden("syndicate_null_chamber", syndicate_null_chamber::syndicate_null_chamber);
}

#[test]
fn golden_cults_mirage() {
    golden("cults_mirage", mirage::cults_mirage);
}

#[test]
fn golden_gdo_air() {
    golden("gdo_air", airfield::gdo_air);
}

#[test]
fn golden_syndicate_smoke() {
    golden("syndicate_smoke", syndicate_smoke::syndicate_smoke);
}

#[test]
fn golden_syndicate_sludge() {
    golden("syndicate_sludge", syndicate_sludge::syndicate_sludge);
}

#[test]
fn golden_syndicate_lasers() {
    golden("syndicate_lasers", syndicate_lasers::syndicate_lasers);
}

#[test]
fn golden_syndicate_relay() {
    golden("syndicate_relay", syndicate_relay::syndicate_relay);
}

#[test]
fn golden_syndicate_transport() {
    golden("syndicate_transport", syndicate_transport::syndicate_transport);
}

#[test]
fn golden_syndicate_burrow() {
    golden("syndicate_burrow", syndicate_burrow::syndicate_burrow);
}

#[test]
fn golden_gdo_dragonflies() {
    golden("gdo_dragonflies", dragonflies::gdo_dragonflies);
}

#[test]
fn golden_gdo_airlift() {
    golden("gdo_airlift", gdo_airlift::gdo_airlift);
}

#[test]
fn golden_gdo_bunker() {
    golden("gdo_bunker", bunker::gdo_bunker);
}

#[test]
fn golden_gdo_supplies() {
    golden("gdo_supplies", supplies::gdo_supplies);
}

#[test]
fn golden_gdo_research() {
    golden("gdo_research", research::gdo_research);
}

#[test]
fn golden_gdo_labs() {
    golden("gdo_labs", labs::gdo_labs);
}

#[test]
fn golden_syndicate_research() {
    golden("syndicate_research", syndicate_research::syndicate_research);
}

#[test]
fn golden_cults_research() {
    golden("cults_research", cults_research::cults_research);
}

#[test]
fn golden_colonists_research() {
    golden("colonists_research", colonists_research::colonists_research);
}

#[test]
fn golden_syndicate_grenade() {
    golden("syndicate_grenade", grenade::syndicate_grenade);
}

#[test]
fn golden_syndicate_specter() {
    golden("syndicate_specter", syndicate_specter::syndicate_specter);
}

#[test]
fn golden_colonists_heavy_portal() {
    golden("colonists_heavy_portal", colonists::heavy_portal);
}

#[test]
fn golden_colonists_lancer() {
    golden("colonists_lancer", colonists::lancer);
}

#[test]
fn golden_colonists_transporter() {
    golden("colonists_transporter", colonists::transporter);
}

#[test]
fn golden_colonists_plasma_turret() {
    golden("colonists_plasma_turret", colonists::plasma_turret);
}

#[test]
fn golden_colonists_star_portal() {
    golden("colonists_star_portal", colonists::star_portal);
}

#[test]
fn golden_colonists_demolisher() {
    golden("colonists_demolisher", colonists::demolisher);
}

#[test]
fn golden_colonists_warden() {
    golden("colonists_warden", colonists::warden);
}

#[test]
fn golden_colonists_shield_battery() {
    golden("colonists_shield_battery", colonists::shield_battery);
}

#[test]
fn golden_colonists_psion() {
    golden("colonists_psion", colonists::psion);
}

#[test]
fn golden_colonists_carrier() {
    golden("colonists_carrier", colonists::carrier);
}

#[test]
fn golden_start_jitter() {
    golden("start_jitter", start_jitter::start_jitter);
}
