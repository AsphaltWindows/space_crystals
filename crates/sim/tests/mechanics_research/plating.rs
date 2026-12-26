//! Vehicle armour following Vehicle Plating (`factions/gdo/structures/advanced_mechanics.md > Research > Vehicle
//! Plating`, `> Costs and values`: +1 PointArmor and +1 FullArmor a level, on every GDO vehicle).

use super::*;

const VP1: Tech = Tech::VehiclePlatingL1;

/// Where player 1's units stand.
const RAPTOR_AT: Vec2 = Vec2::new(1300.0, 1200.0);
const PEACEKEEPER_AT: Vec2 = Vec2::new(1300.0, 1500.0);

/// A Raptor reads 0 / 0 and a Peacekeeper 1 / 1; Vehicle Plating 1 completes at Advanced Mechanics, and the Raptor
/// reads 1 / 1, the Peacekeeper, infantry, still 1 / 1.
#[test]
fn vehicle_plating_1_raises_a_raptors_armour_and_not_a_peacekeepers() {
    let mut t = started(gdo());
    let raptor = spawn(&mut t, ObjectKind::Raptor, P1, SpawnAt::Point(RAPTOR_AT));
    let peacekeeper = spawn(&mut t, ObjectKind::Peacekeeper, P1, SpawnAt::Point(PEACEKEEPER_AT));
    let plain = Armor { point: 1.0 };
    assert_eq!(
        (armor(&t, raptor), armor(&t, peacekeeper)),
        (Armor { point: 0.0 }, plain)
    );

    research_to_completion(&mut t, VP1, L1_FRAMES);
    assert_eq!(techs(&t), [VP1]);
    assert_eq!(armor(&t, raptor), Armor { point: 1.0 });
    assert_eq!(armor(&t, peacekeeper), plain, "infantry follow Field Armor");
}

/// A defeated player's vehicles turn neutral and keep Vehicle Plating 1 (`core/game_rules.md > On Defeat`): the
/// Raptor still reads 1 / 1, and a Peacekeeper's shot does 1.25 less than before it (1 more armour, times the Raptor's
/// directional multiplier, which applies after armour: `systems/combat.md > DirectionalArmor`).
#[test]
fn a_defeated_players_neutral_vehicle_keeps_its_plating() {
    // A third player's Generator keeps the game going when player 1 is defeated (so far from the others that it takes
    // no part).
    let mut scenario = gdo()
        .spawn(ObjectKind::Generator, Some(PlayerId(3)), tile(36, 14))
        .build();
    scenario.map.slots.push(sc_sim::Slot::new(TilePos::new(36, 14)));
    scenario.setup = sc_sim::GameSetup::default_for(&scenario.map);
    let mut t = TestSim::new(scenario);
    t.without_auto_targeting();
    t.debug_at(1, resources(BANK, 10));
    run_checked(&mut t, 1);
    let raptor = spawn(&mut t, ObjectKind::Raptor, P1, SpawnAt::Point(RAPTOR_AT));
    let before = next_hit(&mut t, ObjectKind::Peacekeeper, raptor);
    research_to_completion(&mut t, VP1, L1_FRAMES);

    // Every structure of player 1's goes: the Deployment Center, two Generators and Advanced Mechanics.
    let now = t.sim().tick() + 1;
    for id in [1, 2, 3, AM.0] {
        t.debug_at(now, DebugCommand::Remove { id: ObjectId(id) });
    }
    run_checked(&mut t, now);
    assert!(t.sim().player(P1).expect("in the game").is_defeated());
    let o = t.sim().object(raptor).expect("the Raptor");
    assert_eq!(
        (o.owner, o.kept_research),
        (None, Some(P1)),
        "neutral, keeping its research"
    );
    assert_eq!(t.sim().outcome(), None, "the game goes on");
    assert_eq!(armor(&t, raptor), Armor { point: 1.0 });
    assert_eq!(
        next_hit(&mut t, ObjectKind::Peacekeeper, raptor),
        before - 1.25,
        "1 off the shot before the Raptor's directional multiplier of 1.25"
    );
}

/// Vehicle Plating 1, granted, raises each vehicle by its own amount (`factions/gdo/units/*.md > Upgrades per
/// level`): a Twister reads 2 (1 base), a Raptor 1 / 1 (0 base).
#[test]
fn vehicle_plating_1_raises_a_twister_to_2_and_a_raptor_to_1() {
    let mut t = started(gdo());
    let twister = spawn(&mut t, ObjectKind::Twister, P1, SpawnAt::Point(PEACEKEEPER_AT));
    let raptor = spawn(&mut t, ObjectKind::Raptor, P1, SpawnAt::Point(RAPTOR_AT));
    assert_eq!(armor(&t, twister), Armor { point: 1.0 });
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, VP1);
    run_checked(&mut t, now);
    assert_eq!(armor(&t, twister), Armor { point: 2.0 });
    assert_eq!(armor(&t, raptor), Armor { point: 1.0 });
}

/// Vehicle Plating 1 raises an Artillery Rig by 1 PointArmor (`factions/gdo/units/artillery_rig.md > Placeholder
/// stats`, Upgrades per level), 2 to 3.
#[test]
fn vehicle_plating_1_raises_an_artillery_rig_from_2_to_3() {
    let mut t = started(gdo());
    let rig = spawn(&mut t, ObjectKind::ArtilleryRig, P1, SpawnAt::Point(RAPTOR_AT));
    assert_eq!(armor(&t, rig), Armor { point: 2.0 });
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, VP1);
    run_checked(&mut t, now);
    assert_eq!(armor(&t, rig), Armor { point: 3.0 });
}
