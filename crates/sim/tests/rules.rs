//! Games on other rules than the built-in ones (`DebugCommand::SetRules`, `sim/rules.rs`),
//! in a test program of their own: the rules a game reads are the process's (`sc_sim::ruleset`, the current
//! generation), and the `sim_*` programs' tests all play at once on the built-in ones. Each test here holds
//! [`one_at_a_time`] for all of its games, so that no two games on different rules step at once.
//!
//! One duel throughout, `combat_duel.rs`'s: a Peacekeeper (id 1, player 1) and a Guard (id 2, player 2), 160 su apart,
//! ordered to attack each other in tick 2. On the built-in rules the Guard wins, taking the Peacekeeper's 75 HP in
//! five hits of 17, the last in tick 102, while the Peacekeeper lands six hits of 9 (its Damage 10, the Guard's
//! Armor 1). And a Tunnel's air doors tuned past the map's edge, which the built-in numbers never put there, and a
//! technology priced in Supplies, which the built-in numbers price in Space Crystals alone. And a mode toggle gated
//! by a technology (`rules/tech_gate.rs`), which no built-in toggle is; and the Sonic Grenade's gate
//! (`rules/sonic_grenade.rs`), off in the built-in rules.

#[path = "rules/refined_costs.rs"]
mod refined_costs;
#[path = "rules/sonic_grenade.rs"]
mod sonic_grenade;
#[path = "rules/tech_gate.rs"]
mod tech_gate;

use std::sync::{Mutex, MutexGuard, PoisonError};

use sc_sim::defs::{AttackAttrs, MovementAttrs, UnitBase};
use sc_sim::ruleset::RuleField;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, Footprint, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId,
    ProductionCommand, Reject, Replay, Ruleset, SU_PER_GU, Sim, SimConfig, SimEvent, SpawnAt, Tech, Tick, TickInputs,
    TilePos, TunnelCommand, Vec2, energy, network,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const PEACEKEEPER: ObjectId = ObjectId(1);
const GUARD: ObjectId = ObjectId(2);

/// The ticks a game here runs: past the end of the duel on the built-in rules.
const TICKS: Tick = 260;

/// 12 × 8 tiles of open ground.
const MAP: &str = "
    ............
    ............
    ............
    ............
    ............
    ............
    ............
    ............
";

/// Held by each test for all of its games (module docs). A test that failed holding it leaves it to the next.
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The duel (module docs), with a SetRules of `rules` in tick `at` if given.
fn duel(set: Option<(Tick, &Ruleset)>) -> TestSim {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.spawn_unit_at(1, ObjectKind::Peacekeeper, P1, Vec2::new(300.0, 250.0))
        .spawn_unit_at(1, ObjectKind::Guard, P2, Vec2::new(460.0, 250.0))
        .order_at(2, P1, &[PEACEKEEPER], OrderKind::Attack(GUARD), false)
        .order_at(2, P2, &[GUARD], OrderKind::Attack(PEACEKEEPER), false);
    if let Some((at, rules)) = set {
        t.debug_at(at, set_rules(rules));
    }
    t
}

fn set_rules(rules: &Ruleset) -> DebugCommand {
    DebugCommand::SetRules(Box::new(rules.clone()))
}

/// `t` run [`TICKS`] ticks, with the state hash after each.
fn run(mut t: TestSim) -> (TestSim, Vec<u64>) {
    let hashes = (0..TICKS).map(|_| t.step().sim().state_hash()).collect();
    (t, hashes)
}

/// The built-in rules with the Peacekeeper's Damage 130: hits of 129 against the Guard, more than its 120 HP.
fn deadly_peacekeeper() -> Ruleset {
    let mut rules = Ruleset::builtin();
    attack(&mut rules, ObjectKind::Peacekeeper).damage = 130.0;
    rules
}

fn attack(rules: &mut Ruleset, kind: ObjectKind) -> &mut AttackAttrs {
    let unit = rules.defs.get_mut(kind).unit.as_mut().expect("a unit");
    unit.attack.as_mut().expect("an attack")
}

/// The hits `attacker` landed: their ticks and the HP each took.
fn hits(t: &TestSim, attacker: ObjectId) -> Vec<(Tick, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                attacker: a, damage, ..
            } if a == attacker => Some((*tick, damage)),
            _ => None,
        })
        .collect()
}

/// The deaths: their ticks, and who died.
fn died(t: &TestSim) -> Vec<(Tick, ObjectId)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match e {
            SimEvent::Died { id, .. } => Some((*tick, *id)),
            _ => None,
        })
        .collect()
}

/// The ticks whose rules changed (`SimEvent::RulesChanged`).
fn changed(t: &TestSim) -> Vec<Tick> {
    (t.events().iter())
        .filter(|(_, e)| *e == SimEvent::RulesChanged)
        .map(|&(tick, _)| tick)
        .collect()
}

/// Whether `sim` plays by the built-in rules: generation 0's (`Ruleset::BUILTIN`).
fn on_builtin(sim: &Sim) -> bool {
    std::ptr::eq(sim.rules(), Ruleset::builtin_ref())
}

/// The gate's answer to a SetRules of `rules` in `sim`.
fn check(sim: &Sim, rules: &Ruleset) -> Result<(), Reject> {
    sim.validate(&PlayerCommand {
        player: P1,
        command: Command::Debug(set_rules(rules)),
    })
}

/// A Peacekeeper's Damage of 130 counts from the tick after its SetRules: given in the tick before the Peacekeeper's
/// second hit, it makes that hit kill the Guard; given in the tick of the second hit, it leaves that hit at 7, the tick
/// playing out on the rules it started on, and the third kills. Up to the first hit by the new rules, the game is the
/// built-in one's, tick by tick: the state hash leaves the rules out, and the change touches nothing else. The rules
/// change once, in the tick after the command, and the game plays on by them.
#[test]
fn a_new_damage_counts_from_the_tick_after_the_command() {
    let _one = one_at_a_time();
    let (builtin, builtin_hashes) = run(duel(None));
    let landed = hits(&builtin, PEACEKEEPER);
    assert_eq!(landed.iter().map(|&(_, hp)| hp).collect::<Vec<f32>>(), [7.0; 8]);
    assert_eq!(died(&builtin), [(247, PEACEKEEPER)]);
    assert!(landed[2].0 < 247, "{landed:?}");
    assert!(changed(&builtin).is_empty());

    let rules = deadly_peacekeeper();
    for (at, killing) in [(landed[1].0 - 1, 1), (landed[1].0, 2)] {
        let (tuned, hashes) = run(duel(Some((at, &rules))));
        let kill = landed[killing].0;
        assert_eq!(changed(&tuned), [at + 1], "given in tick {at}");
        assert_eq!(
            hits(&tuned, PEACEKEEPER)[..killing],
            landed[..killing],
            "given in tick {at}"
        );
        assert_eq!(died(&tuned), [(kill, GUARD)], "given in tick {at}");
        let same = kill as usize - 1;
        assert_eq!(hashes[..same], builtin_hashes[..same], "given in tick {at}");
        assert_ne!(hashes[same], builtin_hashes[same], "given in tick {at}");
        assert_eq!(*tuned.sim().rules(), rules);
        assert_eq!(*sc_sim::rules(), rules);
    }
}

/// HP follows a MaxHP the rules change, the damage taken staying (`transform::follow_max`). Given in the tick after
/// the duel's first hits, the Peacekeeper's MaxHP of 60 (from 75) takes its 68 HP, 7 taken, to 53, and the Guard's
/// of 150 (from 120) its 113, 7 taken, to 143; a Peacekeeper out of the fight, unhurt, stays full at 60. Shields follow
/// theirs the same way: a Sabre Legionnaire's MaxShields of 5, from 10, leaves it full at 5. Energy stays within its
/// MaxEnergy: a Disciple's 50 and a little, of 200, comes down to a MaxEnergy of 30. The tick of the command plays out
/// as it started; the next hits take from what the change left: the Guard's second leaves the Peacekeeper at 46.
#[test]
fn hp_follows_a_new_max_hp_with_the_damage_kept() {
    let _one = one_at_a_time();
    let mut t = duel(None);
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P1, Vec2::new(64.0, 64.0))
        .spawn_unit_at(1, ObjectKind::SabreLegionnaire, P1, Vec2::new(64.0, 448.0))
        .spawn_unit_at(1, ObjectKind::Disciple, P2, Vec2::new(704.0, 448.0));
    let hp = |t: &TestSim, id: u32| t.sim().object(ObjectId(id)).and_then(|o| o.hp);
    t.run_until(1);
    while hp(&t, 1) == Some(75.0) || hp(&t, 2) == Some(120.0) {
        t.step();
    }
    assert_eq!((hp(&t, 1), hp(&t, 2), hp(&t, 3)), (Some(68.0), Some(113.0), Some(75.0)));

    let mut rules = Ruleset::builtin();
    rules.defs.get_mut(ObjectKind::Peacekeeper).max_hp = Some(60.0);
    rules.defs.get_mut(ObjectKind::Guard).max_hp = Some(150.0);
    rules.defs.get_mut(ObjectKind::SabreLegionnaire).max_shields = Some(5.0);
    (rules.defs.get_mut(ObjectKind::Disciple).energy.as_mut())
        .expect("a pool")
        .max = 30.0;
    let at = t.sim().tick() + 1;
    t.debug_at(at, set_rules(&rules)).step();
    assert_eq!((hp(&t, 1), hp(&t, 2), hp(&t, 3)), (Some(68.0), Some(113.0), Some(75.0)));
    let disciple = |t: &TestSim| energy::of(t.sim().object(ObjectId(5)).expect("the Disciple")).expect("a pool");
    assert!(disciple(&t).0 > 50.0 && disciple(&t).1 == 200.0, "{:?}", disciple(&t));

    t.step();
    assert_eq!((hp(&t, 1), hp(&t, 2), hp(&t, 3)), (Some(53.0), Some(143.0), Some(60.0)));
    let shields = t.sim().object(ObjectId(4)).and_then(|o| o.shields);
    assert_eq!(shields, Some(5.0));
    assert_eq!(disciple(&t), (30.0, 30.0));
    let max_hp = |t: &TestSim, id: u32| (t.sim().object(ObjectId(id))).and_then(|o| o.max_hp_with(t.sim().research()));
    assert_eq!((max_hp(&t, 1), max_hp(&t, 2)), (Some(60.0), Some(150.0)));

    while hp(&t, 1) == Some(53.0) {
        t.step();
    }
    assert_eq!(hp(&t, 1), Some(46.0));
}

/// A tuned game plays back from its replay file, the SetRules in it with its rules: the same state tick by tick, on
/// the same rules, the Guard dying as it did. A replay of the same commands but the SetRules is the built-in game.
#[test]
fn a_replay_plays_a_tuned_game_back() {
    let _one = one_at_a_time();
    let rules = deadly_peacekeeper();
    let (tuned, hashes) = run(duel(Some((20, &rules))));
    assert!(died(&tuned).iter().any(|&(_, id)| id == GUARD), "{:?}", died(&tuned));

    let json = serde_json::to_string(tuned.replay()).expect("a replay file");
    let replay: Replay = serde_json::from_str(&json).expect("the replay file read back");
    assert_eq!(&replay, tuned.replay());
    let mut sim = replay.start();
    assert!(on_builtin(&sim));
    let mut played = Vec::new();
    while replay.step(&mut sim) {
        played.push(sim.state_hash());
    }
    assert_eq!(played, hashes);
    assert_eq!(&sim, tuned.sim());
    assert_eq!(*sim.rules(), rules);

    let (builtin, builtin_hashes) = run(duel(None));
    let mut without = replay.clone();
    for inputs in &mut without.inputs {
        inputs
            .commands
            .retain(|c| !matches!(c.command, Command::Debug(DebugCommand::SetRules(_))));
    }
    assert_eq!(&without.run(), builtin.sim());
    assert_ne!(builtin_hashes, hashes);
}

/// A save keeps the rules a game plays by, and those of a SetRules its next tick starts on: as the rules themselves,
/// left out while they are the built-in ones. Saved between the tick of the command and the next, the game loads into
/// the same state and changes its rules in the next tick, as the running game does, and plays on the same, tick by
/// tick; saved after, it loads on the rules it played by. A save whose rules change more than numbers from this
/// build's doesn't load.
#[test]
fn a_save_keeps_the_rules() {
    let _one = one_at_a_time();
    let rules = deadly_peacekeeper();
    let mut t = duel(Some((20, &rules)));
    t.run_until(19);
    let builtin = serde_json::to_value(t.sim()).expect("a save");
    assert!(builtin.get("rules").is_none() && builtin.get("next_rules").is_none());

    t.step();
    let saved = serde_json::to_value(t.sim()).expect("a save");
    let rules_json = serde_json::to_value(&rules).expect("the rules");
    assert_eq!((saved.get("rules"), saved.get("next_rules")), (None, Some(&rules_json)));
    let mut loaded: Sim = serde_json::from_value(saved).expect("the save loaded");
    assert_eq!(&loaded, t.sim());
    let mut running = t.sim().clone();
    for i in 0..TICKS {
        running.step(&TickInputs::default());
        loaded.step(&TickInputs::default());
        assert_eq!(loaded.state_hash(), running.state_hash(), "tick {}", running.tick());
        assert_eq!(loaded.events(), running.events(), "tick {}", running.tick());
        assert_eq!(
            i == 0,
            running.events().contains(&SimEvent::RulesChanged),
            "tick {}",
            running.tick()
        );
    }
    assert_eq!(*loaded.rules(), rules);

    let saved = serde_json::to_value(&running).expect("a save");
    assert_eq!((saved.get("rules"), saved.get("next_rules")), (Some(&rules_json), None));
    let loaded: Sim = serde_json::from_value(saved.clone()).expect("the save loaded");
    assert_eq!(loaded, running);
    assert_eq!(*loaded.rules(), rules);

    let mut other = saved;
    let mut silhouette = rules.clone();
    silhouette.defs.get_mut(ObjectKind::Peacekeeper).footprint = Footprint::Round { diameter: 30.0 };
    other["rules"] = serde_json::to_value(&silhouette).expect("the rules");
    let error = serde_json::from_value::<Sim>(other).expect_err("a save of other rules' structure");
    assert!(error.to_string().contains("Peacekeeper's diameter"), "{error}");
}

/// Rules that change more than numbers are refused (`Reject::RulesStructural`), naming the first change: a
/// Peacekeeper's round Silhouette 30 su across, a Mech that doesn't crush. So are rules with a number that isn't finite
/// (`Reject::RulesNotFinite`): a Guard's Damage of NaN; and rules with a number the game isn't made for
/// (`Reject::RulesInvalid`, `Ruleset::check`): a Peacekeeper's speed of 0. The game goes on as if it had never been
/// given them, tick by tick. Numbers alone pass, and the game's own rules too, which change nothing: no
/// `RulesChanged`. With debug commands off, none passes (`Reject::DebugDisabled`).
#[test]
fn rules_that_change_more_than_numbers_are_refused() {
    let _one = one_at_a_time();
    let mut silhouette = Ruleset::builtin();
    silhouette.defs.get_mut(ObjectKind::Peacekeeper).footprint = Footprint::Round { diameter: 30.0 };
    let mut crushing = Ruleset::builtin();
    crushing.bases.get_mut(UnitBase::Mech).crushes = false;
    let numbers = deadly_peacekeeper();
    let t = duel(None);
    let change = |entry, field| Err(Reject::RulesStructural(RuleField { entry, field }));
    assert_eq!(check(t.sim(), &silhouette), change("Peacekeeper", "diameter"));
    assert_eq!(check(t.sim(), &crushing), change("Mech", "crushes"));
    assert_eq!(check(t.sim(), &numbers), Ok(()));
    assert_eq!(check(t.sim(), &Ruleset::builtin()), Ok(()));
    let mut nan = Ruleset::builtin();
    attack(&mut nan, ObjectKind::Guard).damage = f32::NAN;
    let not_finite = Reject::RulesNotFinite(RuleField {
        entry: "Guard",
        field: "damage",
    });
    assert_eq!(check(t.sim(), &nan), Err(not_finite));
    let mut still = Ruleset::builtin();
    let unit = still
        .defs
        .get_mut(ObjectKind::Peacekeeper)
        .unit
        .as_mut()
        .expect("a unit");
    match &mut unit.movement {
        MovementAttrs::Stride { max_speed, .. } => *max_speed = 0.0,
        other => panic!("a Peacekeeper moves by {other:?}"),
    }
    let invalid = Reject::RulesInvalid {
        field: RuleField {
            entry: "Peacekeeper",
            field: "max_speed",
        },
        why: "must be positive",
    };
    assert_eq!(check(t.sim(), &still), Err(invalid));
    assert_eq!(invalid.to_string(), "Peacekeeper's max_speed must be positive");

    let (builtin, builtin_hashes) = run(duel(None));
    for rules in [silhouette, crushing, nan, still, Ruleset::builtin()] {
        let (refused, hashes) = run(duel(Some((20, &rules))));
        assert_eq!(hashes, builtin_hashes);
        assert_eq!(refused.events(), builtin.events());
        assert!(on_builtin(refused.sim()));
    }

    let off = Sim::new(&ScenarioBuilder::new(MAP).config(SimConfig::default()).build());
    assert_eq!(check(&off, &numbers), Err(Reject::DebugDisabled));
}

/// A Tunnel's air doors tuned past the map's edge (the brief: A Tunnel by the map's edge may put its exit door's
/// Phantom partly off the map [...] it never ends up placed off it; `systems/units.md > Air Collision > Map edge`):
/// with `Tunnel::air_door_offset_su` at 200 su, from 52, a door lies 72 su beyond its Tunnel's footprint, and an
/// aircraft goes in and comes out at the nearest point at which its box lies on the map (`network::door_spot`). Player
/// 1's two Tier 3 Tunnels on a 40 × 24 map, unturned: one against the east edge, its air exit door (towards Side B) at
/// x = 2632, past the edge at 2560, and one against the west edge, its air entry door (towards Side D) at x = -72. A
/// Phantom right-clicks the west one: it flies to the entry door's spot, its half of 22 su from the edge, descends
/// there for its 32 frames and goes in; ejected at the east one once its transit is over, it comes out at the exit
/// door's spot, 22 su from the east edge, and rises there. Its box is on the map in every tick.
#[test]
fn air_doors_tuned_past_the_map_s_edge_keep_the_aircraft_on_the_map() {
    let _one = one_at_a_time();
    let mut rules = Ruleset::builtin();
    rules.tuning.tunnel.air_door_offset_su = 200.0;
    let (east, west, phantom) = (ObjectId(1), ObjectId(2), ObjectId(3));
    let map = format!("{}\n", ".".repeat(40)).repeat(24);
    let mut t = ScenarioBuilder::new(&map)
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(36, 10)))
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(0, 10)))
        .start();
    t.without_auto_targeting()
        .debug_at(1, set_rules(&rules))
        .debug_at(1, DebugCommand::SetTier { id: east, tier: 3 })
        .debug_at(1, DebugCommand::SetTier { id: west, tier: 3 })
        .spawn_unit_at(1, ObjectKind::Phantom, P1, Vec2::new(1280.0, 768.0))
        .run_until(2);
    assert_eq!(*t.sim().rules(), rules);
    let doors = |t: &TestSim, id| network::Paths::of_object(t.sim().object(id).expect("a Tunnel")).unwrap();
    let (exit, entry) = (doors(&t, east).air_exit, doors(&t, west).air_entry);
    assert_eq!((exit, entry), (Vec2::new(2632.0, 768.0), Vec2::new(-72.0, 768.0)));
    let size = Vec2::new(40.0, 24.0) * SU_PER_GU;
    let on_the_map = |o: &Object| {
        let half = o.def().half_extents().expect("a Silhouette");
        o.pos.cmpge(half).all() && o.pos.cmple(size - half).all()
    };
    assert_eq!(
        t.sim().default_order(phantom, sc_sim::Target::Object(west)),
        Some(OrderKind::Enter(west))
    );
    t.order_at(3, P1, &[phantom], OrderKind::Enter(west), false);
    let mut descended_at = None;
    while t.sim().held_unit(phantom).is_none() {
        assert!(t.sim().tick() < 600, "the Phantom goes in");
        t.step();
        let Some(o) = t.sim().object(phantom) else { continue };
        assert!(on_the_map(o), "tick {}: {}", t.sim().tick(), o.pos);
        if descended_at.is_none() && network::door_lift(o).is_some() {
            descended_at = Some((t.sim().tick(), o.pos));
        }
    }
    let (began, at) = descended_at.expect("a descent");
    assert!(
        at.distance(Vec2::new(22.0, 768.0)) <= 24.0,
        "over the door's spot: {at}"
    );
    assert_eq!(t.sim().tick(), began + 32, "32 frames down");
    let out = t.sim().tick() + network::rules().transit_delay + 1;
    let eject = Command::Tunnel {
        tunnel: east,
        command: TunnelCommand::Eject {
            kind: ObjectKind::Phantom,
        },
    };
    t.at(out, P1, eject).run_until(out);
    let o = t.sim().object(phantom).expect("out");
    assert_eq!(o.pos, Vec2::new(2538.0, 768.0), "its box against the east edge");
    for _ in 0..32 {
        let o = t.sim().object(phantom).expect("out");
        assert!(o.mover.as_ref().is_some_and(|mover| mover.rise.is_some()), "rising");
        assert!(
            on_the_map(o) && o.pos == Vec2::new(2538.0, 768.0),
            "tick {}: {}",
            t.sim().tick(),
            o.pos
        );
        t.step();
    }
    let o = t.sim().object(phantom).expect("out");
    assert!(
        o.mover.as_ref().is_some_and(|mover| mover.rise.is_none()) && on_the_map(o),
        "risen"
    );
}

/// A raised Shields rate leaves the Regeneration Field's bonus flat (`sc_sim::regeneration_aura`; the Fusion Core's
/// shield upgrade, not built yet, raises the rate as these rules do): with the rate at 8 a second, a Lancer within a
/// Shield Battery's field regains 10 a second and one out of it 8. Player 2's two Peacekeepers shoot the two Lancers'
/// Shields down and are removed; the rules change in the same tick.
#[test]
fn a_raised_shields_rate_keeps_the_field_s_bonus_flat() {
    let _one = one_at_a_time();
    let (battery, within, without) = (ObjectId(1), ObjectId(2), ObjectId(3));
    let shooters = [ObjectId(4), ObjectId(5)];
    let mut t = ScenarioBuilder::new(MAP).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::ShieldBattery, P1, Vec2::new(100.0, 250.0))
        .spawn_unit_at(1, ObjectKind::Lancer, P1, Vec2::new(300.0, 250.0))
        .spawn_unit_at(1, ObjectKind::Lancer, P1, Vec2::new(700.0, 250.0))
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, Vec2::new(300.0, 450.0))
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, Vec2::new(700.0, 450.0))
        .order_at(2, P2, &[shooters[0]], OrderKind::Attack(within), false)
        .order_at(2, P2, &[shooters[1]], OrderKind::Attack(without), false);
    let shields = |t: &TestSim, id: ObjectId| t.sim().object(id).and_then(|o| o.shields).expect("Shields");
    t.run_until(2);
    while (shields(&t, within) > 10.0 || shields(&t, without) > 10.0) && t.sim().tick() < 1200 {
        t.step();
    }
    let at = t.sim().tick() + 1;
    let mut rules = Ruleset::builtin();
    rules.tuning.shields.shield_regen_per_tick = sc_sim::per_sec(8.0);
    for id in shooters {
        t.debug_at(at, DebugCommand::Remove { id });
    }
    t.debug_at(at, set_rules(&rules)).run_until(at + 4);
    assert!(sc_sim::regeneration_aura::gives(
        t.sim().object(battery).expect("the Battery")
    ));
    let before = [shields(&t, within), shields(&t, without)];
    assert!(before.iter().all(|&s| s < 15.0), "shot down: {before:?}");
    t.run(sc_sim::secs(0.5));
    let gained = [shields(&t, within) - before[0], shields(&t, without) - before[1]];
    assert_eq!(gained, [5.0, 4.0], "half a second: 10 and 8 a second");
}

/// Enhanced Constitution Level 1's Supplies price in [`priced_research`]'s games (the built-in rules price none).
const RESEARCH_SUPPLIES: u32 = 30;
/// Player 1's Temple in [`priced_research`]'s games.
const TEMPLE: ObjectId = ObjectId(1);
/// Player 1's Space Crystals in [`priced_research`]'s games.
const BANK: u32 = 1000;

/// Player 1's Cults Temple (1) and Storage (2), on rules that give Enhanced Constitution Level 1 a price of
/// [`RESEARCH_SUPPLIES`] Supplies, with [`BANK`] Space Crystals and `supplies` Supplies, all set in tick 1; run to
/// tick 3, the rules in force. No staff: a research is queued and refunded without one.
fn priced_research(supplies: u32) -> TestSim {
    let mut rules = Ruleset::builtin();
    rules.techs.get_mut(Tech::EnhancedConstitutionL1).supplies = RESEARCH_SUPPLIES;
    let mut t = ScenarioBuilder::new(&vec![".".repeat(20); 12].join("\n"))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Temple, Some(P1), SpawnAt::Tile(TilePos::new(8, 4)))
        .spawn(ObjectKind::Storage, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)))
        .start();
    t.debug_at(1, set_rules(&rules)).debug_at(1, resources(supplies));
    t.run_until(3);
    assert!(!on_builtin(t.sim()), "the rules in force");
    t
}

fn resources(supplies: u32) -> DebugCommand {
    DebugCommand::SetResources {
        player: P1,
        crystals: BANK,
        supplies,
        alloys: 0,
        essence: 0,
        flux: 0,
    }
}

fn temple(command: ProductionCommand) -> Command {
    Command::Production {
        objects: vec![TEMPLE],
        command,
    }
}

/// Player 1's Space Crystals and Supplies.
fn bank(t: &TestSim) -> (u32, u32) {
    let player = t.sim().player(P1).expect("in the game");
    (player.crystals, player.supplies)
}

/// A technology's Supplies (`core/tech_and_research.md > Research`, Shared Rules 2 and 6): refused while short of them
/// (`Reject::InsufficientSupplies`), taken with its Space Crystals when it is queued, and given back in full with them
/// by X (Cancel Upgrade).
#[test]
fn a_technology_s_supplies_are_paid_at_queue_and_refunded_by_x() {
    let _one = one_at_a_time();
    let research = temple(ProductionCommand::Research(Tech::EnhancedConstitutionL1));
    let validate = |t: &TestSim, command: &Command| {
        t.sim().validate(&PlayerCommand {
            player: P1,
            command: command.clone(),
        })
    };
    let mut t = priced_research(RESEARCH_SUPPLIES - 1);
    assert_eq!(validate(&t, &research), Err(Reject::InsufficientSupplies));
    let price = Tech::EnhancedConstitutionL1.def().cost;
    t.debug_at(4, resources(RESEARCH_SUPPLIES)).at(5, P1, research.clone());
    t.run_until(5);
    assert_eq!(bank(&t), (BANK - price, 0), "both paid at queue");
    t.at(6, P1, temple(ProductionCommand::CancelProduction));
    t.run_until(6);
    assert_eq!(bank(&t), (BANK, RESEARCH_SUPPLIES), "both back in full");
}

/// Shared Rules 7: the Temple destroyed with the technology queued gives its Supplies back in full, with its Space
/// Crystals.
#[test]
fn a_technology_s_supplies_are_refunded_when_its_structure_is_destroyed() {
    let _one = one_at_a_time();
    let mut t = priced_research(RESEARCH_SUPPLIES);
    t.at(4, P1, temple(ProductionCommand::Research(Tech::EnhancedConstitutionL1)));
    t.run_until(4);
    assert_eq!(bank(&t).1, 0, "paid at queue");
    t.debug_at(5, DebugCommand::Remove { id: TEMPLE });
    t.run_until(5);
    assert!(t.sim().object(TEMPLE).is_none(), "destroyed");
    assert_eq!(bank(&t), (BANK, RESEARCH_SUPPLIES), "both back in full");
}
