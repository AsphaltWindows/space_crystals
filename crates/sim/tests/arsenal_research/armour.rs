//! Infantry armour following Field Armor (`factions/gdo/structures/arsenal.md > Research > Field Armor`, `> Costs`:
//! +1 PointArmor and +1 FullArmor a level, on every GDO infantry unit, both Peacekeeper forms).
//!
//! Each hit's `damage` is what the target's HP lost, after its armour. Player 2's units hit player 1's: a Peacekeeper's
//! shots are single-target (PointArmor), a Rocketman's missiles area damage (FullArmor).

use super::*;

const FA1: Tech = Tech::FieldArmorL1;
const PEACEKEEPER: ObjectKind = ObjectKind::Peacekeeper;
const SHIELDED: ObjectKind = ObjectKind::PeacekeeperShielded;
const ROCKETMAN: ObjectKind = ObjectKind::Rocketman;
const RAPTOR: ObjectKind = ObjectKind::Raptor;

/// Where player 1's unit stands; its attacker stands 300 su west of it.
const VICTIM_AT: Vec2 = Vec2::new(1300.0, 1200.0);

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
    // The debug command comes from `owner`: those of player 1 are refused once player 1 is defeated.
    let spawn = DebugCommand::Spawn {
        kind,
        owner: Some(owner),
        at: SpawnAt::Point(at),
        orientation: BuildingOrientation::default(),
    };
    t.at(now, owner, Command::Debug(spawn));
    run_checked(t, now);
    (t.sim().objects())
        .filter(|o| o.kind == kind && o.owner == Some(owner))
        .map(|o| o.id)
        .max()
        .expect("spawned")
}

/// Player 2's `attacker` kind, spawned west of `victim`, is ordered to attack it; runs until it has hit it once more,
/// within 400 ticks, and removes the attacker: the damage of that hit.
fn next_hit(t: &mut TestSim, attacker: ObjectKind, victim: ObjectId) -> f32 {
    let seen = hits_on(t, victim).len();
    let at = t.sim().object(victim).expect("the victim").pos;
    let shooter = spawn(t, attacker, P2, Vec2::new(at.x - 300.0, at.y));
    let now = t.sim().tick() + 1;
    t.order_at(now, P2, &[shooter], sc_sim::OrderKind::Attack(victim), false);
    run_checked(t, now);
    while hits_on(t, victim).len() == seen {
        assert!(t.sim().tick() < now + 400, "{attacker:?} never hit {victim:?}");
        step_checked(t);
    }
    let damage = hits_on(t, victim)[seen];
    let now = t.sim().tick() + 1;
    t.at(now, P2, Command::Debug(DebugCommand::Remove { id: shooter }));
    run_checked(t, now);
    // Let what it launched land, so that the next call counts its own hit.
    run_for(t, 120);
    damage
}

/// Completes Field Armor 1 at the Arsenal of [`powered`].
fn field_armor_1(t: &mut TestSim, arsenal: ObjectId) {
    research_to_completion(t, arsenal, FA1, L1_FRAMES);
    assert_eq!(techs(t), [FA1]);
}

/// A Peacekeeper takes a hit of a Peacekeeper's gun at some damage; Field Armor 1 completes, and the same Peacekeeper
/// takes 1 less (PointArmor + 1), and so does one made after it.
#[test]
fn field_armor_1_takes_1_off_a_single_target_hit_on_an_existing_infantry_unit_and_a_new_one() {
    let (mut t, arsenal) = powered(0);
    let old = spawn(&mut t, PEACEKEEPER, P1, VICTIM_AT);
    let before = next_hit(&mut t, PEACEKEEPER, old);
    assert!(before > 1.0, "a hit of {before}");
    field_armor_1(&mut t, arsenal);
    assert_eq!(
        next_hit(&mut t, PEACEKEEPER, old),
        before - 1.0,
        "the Peacekeeper made before it"
    );

    let new = spawn(&mut t, PEACEKEEPER, P1, Vec2::new(1300.0, 1500.0));
    assert_eq!(next_hit(&mut t, PEACEKEEPER, new), before - 1.0, "one made after it");
}

/// A Rocketman's missile is area damage: the hit on a Peacekeeper meets its FullArmor, which Field Armor 1 raises by 1.
#[test]
fn field_armor_1_takes_1_off_an_area_hit_on_infantry() {
    let (mut t, arsenal) = powered(0);
    let unit = spawn(&mut t, PEACEKEEPER, P1, VICTIM_AT);
    let before = next_hit(&mut t, ROCKETMAN, unit);
    assert!(before > 1.0, "a hit of {before}");
    field_armor_1(&mut t, arsenal);
    assert_eq!(next_hit(&mut t, ROCKETMAN, unit), before - 1.0);
}

/// The Shielded Peacekeeper follows the line as the Peacekeeper does.
#[test]
fn a_shielded_peacekeeper_has_the_bonus_too() {
    let (mut t, arsenal) = powered(0);
    let unit = spawn(&mut t, SHIELDED, P1, VICTIM_AT);
    let before = next_hit(&mut t, PEACEKEEPER, unit);
    field_armor_1(&mut t, arsenal);
    assert_eq!(next_hit(&mut t, PEACEKEEPER, unit), before - 1.0);
}

/// A Raptor, a GDO unit that is not infantry, is hit as before.
#[test]
fn a_gdo_unit_that_is_not_infantry_is_unchanged() {
    let (mut t, arsenal) = powered(0);
    let raptor = spawn(&mut t, RAPTOR, P1, VICTIM_AT);
    let before = next_hit(&mut t, ROCKETMAN, raptor);
    field_armor_1(&mut t, arsenal);
    assert_eq!(next_hit(&mut t, ROCKETMAN, raptor), before);
}

/// A defeated player's infantry turn neutral and keep Field Armor 1 (`core/game_rules.md > On Defeat`), after a save
/// and load too.
#[test]
fn a_defeated_players_neutral_infantry_keep_the_bonus_also_after_a_save() {
    // A third player's Generator keeps the game going when player 1 is defeated (so far from the others that it takes
    // no part), all three GDO.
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
    let unit = spawn(&mut t, PEACEKEEPER, P1, VICTIM_AT);
    let before = next_hit(&mut t, PEACEKEEPER, unit);
    field_armor_1(&mut t, arsenal);

    // Every structure of player 1's goes: the Deployment Center, two Generators and the Arsenal.
    let now = t.sim().tick() + 1;
    for id in [1, 2, 3, arsenal.0] {
        t.debug_at(now, DebugCommand::Remove { id: ObjectId(id) });
    }
    run_checked(&mut t, now);
    assert!(t.sim().player(P1).expect("in the game").is_defeated());
    let o = t.sim().object(unit).expect("the unit");
    assert_eq!(o.owner, None, "neutral");
    assert_eq!(o.kept_research, Some(P1));
    assert_eq!(t.sim().outcome(), None, "the game goes on");
    assert_eq!(next_hit(&mut t, PEACEKEEPER, unit), before - 1.0, "a neutral unit");

    let saved = serde_json::to_string(t.sim()).expect("saved");
    let loaded: sc_sim::Sim = serde_json::from_str(&saved).expect("loaded");
    assert_eq!(&loaded, t.sim());
    assert_eq!(loaded.object(unit).expect("the unit").kept_research, Some(P1));
}
