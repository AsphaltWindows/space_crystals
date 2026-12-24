//! The GDO's weapons following their lines with the real data (`factions/gdo/structures/arsenal.md > Research` and
//! `factions/gdo/structures/arsenal.md > Costs`: Missile Weapons +4 on the Rocketman's total, Barrel Weapons +50 on
//! the Artillery Rig's and +1 on the Twister's machine gun; `systems/combat.md > AoEDamage`: the bonus raises an area
//! weapon's total).

use super::*;

use sc_sim::OrderKind;

const ROCKETMAN: ObjectKind = ObjectKind::Rocketman;
const RECRUIT: ObjectKind = ObjectKind::Recruit;

/// The Rocketman's total (`defs/gdo/units/rocketman.rs`) and its level's bonus.
const ROCKET_TOTAL: f32 = 100.0;
const ROCKET_BONUS: f32 = 20.0;

/// The shooter's spot and its target's, 300 su east of it, in range and in sight of it.
const FROM: Vec2 = Vec2::new(1000.0, 1200.0);
const TO: Vec2 = Vec2::new(1300.0, 1200.0);

/// The damage of each hit on `target` so far.
fn hits_on(t: &TestSim, target: ObjectId) -> Vec<f32> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Hit {
                target: hit, damage, ..
            } if hit == target => Some(damage),
            _ => None,
        })
        .collect()
}

/// Spawns a unit of `kind` of `owner`'s at `at` in the next tick, and runs it: its id, the newest of its kind.
fn spawn(t: &mut TestSim, kind: ObjectKind, owner: PlayerId, at: Vec2) -> ObjectId {
    let now = t.sim().tick() + 1;
    t.spawn_unit_at(now, kind, owner, at);
    run_checked(t, now);
    (t.sim().objects())
        .filter(|o| o.kind == kind && o.owner == Some(owner))
        .map(|o| o.id)
        .max()
        .expect("spawned")
}

/// Runs until the first hit on `target`, within 400 ticks of now: its damage.
fn first_hit_on(t: &mut TestSim, target: ObjectId) -> f32 {
    let from = t.sim().tick();
    while hits_on(t, target).is_empty() {
        assert!(t.sim().tick() < from + 800, "{target:?} was never hit");
        step_checked(t);
    }
    hits_on(t, target)[0]
}

/// Removes `object` and lets what is in the air land, so that the next shot is counted alone.
fn clear(t: &mut TestSim, object: ObjectId) {
    let now = t.sim().tick() + 1;
    t.debug_at(now, DebugCommand::Remove { id: object });
    run_checked(t, now);
    run_for(t, 240);
}

/// Player 2's `target_kind` at `at`, shot at by `shooter` with `order(target)` in the next tick: the damage of the
/// first hit on it. The target is gone afterwards.
fn shot(
    t: &mut TestSim,
    shooter: ObjectId,
    target_kind: ObjectKind,
    at: Vec2,
    order: fn(ObjectId) -> OrderKind,
) -> f32 {
    let target = spawn(t, target_kind, P2, at);
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[shooter], order(target), false);
    run_checked(t, now);
    let damage = first_hit_on(t, target);
    clear(t, target);
    damage
}

fn attack(target: ObjectId) -> OrderKind {
    OrderKind::Attack(target)
}

fn lock(target: ObjectId) -> OrderKind {
    OrderKind::TargetLock(target)
}

/// `after` is `before` raised in the ratio of the totals `new` and `old`: an area hit's share of the total.
fn assert_total_rose(before: f32, after: f32, old: f32, new: f32, what: &str) {
    assert!(before > 0.0, "{what}: a hit of {before}");
    let expected = before * new / old;
    assert!(
        (after - expected).abs() <= expected * 1e-4,
        "{what}: {before} before, {after} after, {expected} expected"
    );
}

/// Completes `tech` at the Arsenal of [`powered`].
fn research_level(t: &mut TestSim, arsenal: ObjectId, tech: Tech) {
    research_to_completion(t, arsenal, tech, L1_FRAMES);
}

/// The Rocketman's area total rises by 4 at Missile Weapons 1 (40 to 44), and its Target Lock missiles' too: they are
/// its weapon, homing (`factions/gdo/units/rocketman.md > Target Lock`).
#[test]
fn the_rocketmans_area_total_rises_by_4_and_its_locked_missiles_too() {
    let (mut t, arsenal) = powered(0);
    let rocketman = spawn(&mut t, ROCKETMAN, P1, FROM);
    let plain = shot(&mut t, rocketman, RECRUIT, TO, attack);
    let locked = shot(&mut t, rocketman, RECRUIT, TO, lock);
    assert_eq!(plain, locked, "the same weapon, the same share, locked or not");

    research_level(&mut t, arsenal, MW1);
    let plain_after = shot(&mut t, rocketman, RECRUIT, TO, attack);
    let locked_after = shot(&mut t, rocketman, RECRUIT, TO, lock);
    assert_total_rose(
        plain,
        plain_after,
        ROCKET_TOTAL,
        ROCKET_TOTAL + ROCKET_BONUS,
        "the missiles",
    );
    assert_total_rose(
        locked,
        locked_after,
        ROCKET_TOTAL,
        ROCKET_TOTAL + ROCKET_BONUS,
        "the locked missiles",
    );
}

const RIG: ObjectKind = ObjectKind::ArtilleryRigDeployed;
const TWISTER: ObjectKind = ObjectKind::Twister;
const MINE: ObjectKind = ObjectKind::Mine;
const OPERATOR: ObjectKind = ObjectKind::DroneOperator;
const SPARROW: ObjectKind = ObjectKind::Sparrow;
const RAPTOR: ObjectKind = ObjectKind::Raptor;
const BUNKER: ObjectKind = ObjectKind::Bunker;
const BW1: Tech = Tech::BarrelWeaponsL1;

/// The Artillery Rig's total (`defs/gdo/units/artillery_rig.rs`) and its level's bonus.
const RIG_TOTAL: f32 = 750.0;
const RIG_BONUS: f32 = 50.0;

/// The Artillery Rig's area total rises by 50 at Barrel Weapons 1 (750 to 800).
#[test]
fn the_artillery_rigs_area_total_rises_by_50() {
    let (mut t, arsenal) = powered(0);
    let rig = spawn(&mut t, RIG, P1, FROM);
    let before = shot(&mut t, rig, RECRUIT, TO, attack);
    research_level(&mut t, arsenal, BW1);
    let after = shot(&mut t, rig, RECRUIT, TO, attack);
    assert_total_rose(before, after, RIG_TOTAL, RIG_TOTAL + RIG_BONUS, "the Rig's shells");
}

/// At Barrel Weapons 3 the Artillery Rig's shell does 900 in all (`factions/gdo/units/artillery_rig.md > Placeholder
/// stats`, Upgrades per level: 750 + 3 × 50).
#[test]
fn barrel_weapons_3_makes_the_artillery_rigs_shell_900() {
    let (mut t, _arsenal) = powered(0);
    let rig = spawn(&mut t, RIG, P1, FROM);
    assert_eq!(weapon_damage(t.sim(), rig), RIG_TOTAL);
    let now = t.sim().tick() + 1;
    for tech in [BW1, Tech::BarrelWeaponsL2, Tech::BarrelWeaponsL3] {
        t.grant_at(now, P1, tech);
    }
    run_checked(&mut t, now);
    assert_eq!(weapon_damage(t.sim(), rig), 900.0);
}

/// One volley of the Twister's weapons and the Drone Operator's, on row `row` of the map: the hit of the machine gun
/// on a Sparrow, of a mine on a Recruit that walks onto it, and of a drone's explosion on a Recruit.
fn volley(t: &mut TestSim, row: u32) -> (f32, f32, f32) {
    let y = 500.0 + 450.0 * row as f32;
    let twister = spawn(t, TWISTER, P1, Vec2::new(1000.0, y));
    let gun = shot(t, twister, SPARROW, Vec2::new(1300.0, y), attack);

    let mine_at = Vec2::new(1800.0, y);
    spawn(t, MINE, P1, mine_at);
    let walker = spawn(t, RECRUIT, P2, Vec2::new(1600.0, y));
    let now = t.sim().tick() + 1;
    t.order_at(
        now,
        P2,
        &[walker],
        OrderKind::Move(sc_sim::Target::Point(mine_at)),
        false,
    );
    run_checked(t, now);
    let mine = first_hit_on(t, walker);
    run_for(t, 120);

    let operator = spawn(t, OPERATOR, P1, Vec2::new(1000.0, y + 200.0));
    let victim = spawn(t, RECRUIT, P2, Vec2::new(1256.0, y + 200.0));
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[operator], OrderKind::Launch, false);
    run_checked(t, now);
    let drone = loop {
        let launched = (t.events().iter()).find_map(|(_, e)| match *e {
            SimEvent::DroneLaunched { operator: by, drone } if by == operator => Some(drone),
            _ => None,
        });
        if let Some(drone) = launched {
            break drone;
        }
        assert!(t.sim().tick() < now + 200, "no drone launched");
        step_checked(t);
    };
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[drone], OrderKind::Attack(victim), false);
    run_checked(t, now);
    let blast = first_hit_on(t, victim);
    run_for(t, 120);
    (gun, mine, blast)
}

/// The Twister's machine gun rises by 1 at Barrel Weapons 1 (12 to 13), while its mines and the Drone Operator's drones
/// stay as they were: neither follows a line (`factions/gdo/structures/arsenal.md > Research > Not upgraded here`).
#[test]
fn the_twisters_machine_gun_rises_by_1_but_mines_and_drones_stay() {
    let (mut t, arsenal) = powered(0);
    let (gun, mine, drone) = volley(&mut t, 0);
    assert_eq!(gun, 12.0, "the machine gun");
    assert!(mine > 0.0 && drone > 0.0, "{mine} {drone}");
    research_level(&mut t, arsenal, BW1);
    let (gun_after, mine_after, drone_after) = volley(&mut t, 1);
    assert_eq!(gun_after, gun + 1.0, "the machine gun");
    assert_eq!(mine_after, mine, "the mine");
    assert_eq!(drone_after, drone, "the drone");
}

/// A missile in the air when Missile Weapons 1 completes lands with the damage it was launched with
/// (`combat::Projectile::damage`); the next one has the level's.
#[test]
fn a_missile_in_flight_when_a_level_completes_lands_with_the_damage_it_was_launched_with() {
    let (mut t, arsenal) = powered(0);
    let rocketman = spawn(&mut t, ROCKETMAN, P1, FROM);
    let base = shot(&mut t, rocketman, RECRUIT, TO, attack);

    let start = t.sim().tick() + 1;
    t.at(start, P1, research(&[arsenal], MW1));
    run_checked(&mut t, start);
    let done = start + L1_FRAMES - 1;
    let target = spawn(&mut t, RECRUIT, P2, TO);
    run_checked(&mut t, done - 14);
    assert_eq!(completed(&t), [], "not yet");
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[rocketman], OrderKind::Attack(target), false);
    run_checked(&mut t, now);
    let (launched, lands_at) = loop {
        let launch = (t.events().iter()).find_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched { shooter, lands_at, .. } if shooter == rocketman && *tick >= now => {
                Some((*tick, lands_at))
            }
            _ => None,
        });
        if let Some(launch) = launch {
            break launch;
        }
        assert!(t.sim().tick() < now + 120, "no missile launched");
        step_checked(&mut t);
    };
    assert!(
        launched < done && done < lands_at,
        "launched {launched}, done {done}, lands {lands_at}"
    );
    let in_flight = first_hit_on(&mut t, target);
    assert_eq!(completed(&t).len(), 1, "the level completed meanwhile");
    assert_eq!(in_flight, base, "the damage it was launched with");
    clear(&mut t, target);

    let later = shot(&mut t, rocketman, RECRUIT, TO, attack);
    assert_total_rose(
        base,
        later,
        ROCKET_TOTAL,
        ROCKET_TOTAL + ROCKET_BONUS,
        "the next missile",
    );
}

/// A Rocketman inside a Bunker fires with its line's bonus (`factions/gdo/structures/bunker.md > Garrison`: the
/// occupants fire their own weapons).
#[test]
fn a_rocketman_inside_a_bunker_fires_with_the_bonus() {
    let (mut t, arsenal) = powered(0);
    let now = t.sim().tick() + 1;
    spawn_structure(&mut t, now, BUNKER, tile(12, 10));
    run_checked(&mut t, now);
    let bunker = (t.sim().objects())
        .find(|o| o.kind == BUNKER)
        .map(|o| o.id)
        .expect("the Bunker");
    let rocketman = spawn(&mut t, ROCKETMAN, P1, Vec2::new(708.0, 704.0));
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[rocketman], OrderKind::Enter(bunker), false);
    run_checked(&mut t, now);
    while t.sim().held_in(bunker).is_empty() {
        assert!(t.sim().tick() < now + 600, "never went in");
        step_checked(&mut t);
    }
    let at = Vec2::new(896.0 + 300.0, 704.0);
    // The occupants see nothing of their own: an unarmed Field Engineer of player 1's beyond the target spots it.
    spawn(&mut t, ObjectKind::FieldEngineer, P1, at + Vec2::new(128.0, 0.0));
    // Occupants take no orders to attack: the Rocketman fires on its own at what it sees.
    let now = t.sim().tick() + 1;
    t.debug_at(now, DebugCommand::SetAutoTargeting { on: true });
    run_checked(&mut t, now);
    let auto_shot = |t: &mut TestSim| {
        let target = spawn(t, RECRUIT, P2, at);
        let now = t.sim().tick() + 1;
        t.order_at(now, P2, &[target], OrderKind::Hold, false);
        run_checked(t, now);
        let damage = first_hit_on(t, target);
        clear(t, target);
        damage
    };
    let before = auto_shot(&mut t);
    research_level(&mut t, arsenal, MW1);
    assert_eq!(t.sim().held_in(bunker).len(), 1, "still inside");
    let after = auto_shot(&mut t);
    assert_total_rose(before, after, ROCKET_TOTAL, ROCKET_TOTAL + ROCKET_BONUS, "from inside");
}

/// A Raptor at Missile Weapons level 3 bursts for 30 + 3 × 4 = 42 (`factions/gdo/structures/arsenal.md > Research`).
#[test]
fn a_raptor_at_missile_weapons_level_3_bursts_for_42() {
    let (mut t, _) = powered(0);
    let raptor = spawn(&mut t, RAPTOR, P1, FROM);
    assert_eq!(weapon_damage(t.sim(), raptor), 30.0);
    let at = t.sim().tick() + 1;
    for tech in [Tech::MissileWeaponsL1, Tech::MissileWeaponsL2, Tech::MissileWeaponsL3] {
        t.grant_at(at, P1, tech);
    }
    run_checked(&mut t, at + 1);
    assert_eq!(weapon_damage(t.sim(), raptor), 42.0);
}

/// The Damage of `unit`'s weapon in hand, as the sim reads it with its owner's research.
fn weapon_damage(sim: &sc_sim::Sim, unit: ObjectId) -> f32 {
    let o = sim.object(unit).expect("the unit");
    let mut slots = sc_sim::combat::WeaponSlots::default();
    sc_sim::combat::weapons(o, sim.research(), &mut slots)
        .slot(0)
        .expect("a weapon")
        .damage
}

/// A defeated player's neutral Raptor keeps Missile Weapons 1 (`core/game_rules.md > On Defeat`), after a save and
/// load too. A neutral unit takes no orders and fires at no one, so its weapon is read as the sim reads it.
#[test]
fn a_defeated_players_neutral_raptor_keeps_the_bonus_also_after_a_save() {
    let (scenario, arsenals) = gdo(2, 1);
    let arsenal = arsenals[0];
    let mut scenario = scenario
        .spawn(ObjectKind::Generator, Some(PlayerId(3)), tile(36, 14))
        .build();
    scenario.map.slots.push(sc_sim::Slot::new(TilePos::new(36, 14)));
    scenario.setup = sc_sim::GameSetup::default_for(&scenario.map);
    let mut t = TestSim::new(scenario);
    t.without_auto_targeting();
    t.debug_at(1, resources(BANK, 0));
    run_checked(&mut t, 1);
    let raptor = spawn(&mut t, RAPTOR, P1, FROM);
    assert_eq!(weapon_damage(t.sim(), raptor), 30.0);
    research_level(&mut t, arsenal, MW1);
    assert_eq!(weapon_damage(t.sim(), raptor), 34.0);

    let now = t.sim().tick() + 1;
    for id in [1, 2, 3, arsenal.0] {
        t.debug_at(now, DebugCommand::Remove { id: ObjectId(id) });
    }
    run_checked(&mut t, now);
    assert!(t.sim().player(P1).expect("in the game").is_defeated());
    let o = t.sim().object(raptor).expect("the Raptor");
    assert_eq!(
        (o.owner, o.kept_research),
        (None, Some(P1)),
        "neutral, keeping the research"
    );
    assert_eq!(weapon_damage(t.sim(), raptor), 34.0, "a neutral Raptor");
    run_for(&mut t, 30);
    assert_eq!(weapon_damage(t.sim(), raptor), 34.0, "later");

    let saved = serde_json::to_string(t.sim()).expect("saved");
    let loaded: sc_sim::Sim = serde_json::from_str(&saved).expect("loaded");
    assert_eq!(&loaded, t.sim());
    assert_eq!(weapon_damage(&loaded, raptor), 34.0, "after a load");
}
