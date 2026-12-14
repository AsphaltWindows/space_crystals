//! The Sonic Grenade's Tech gate (`core/tech_and_research.md > Tech Gates`; `AbilityDef::gate`), off in the built-in
//! rules (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`): here the rules gate it behind Missile
//! Weapons Level 1, which player 1 lacks. A gate is free to change (`ruleset::structure`'s `FREE`): it is read at each
//! throw.
//!
//! On a flat 16 × 10 map, player 1's Grenadier (1) and player 2's (2), 400 su apart, and player 1's Vault (3), finished,
//! on tiles (0, 0) to (1, 1), which the grenade needs (`factions/syndicate/structures/vault.md`).

use sc_sim::defs::AreaAbility;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, ObjectId, ObjectKind, PlayerCommand, Reject, Ruleset, SpawnAt, Tech, TilePos, Vec2,
};

use super::{P1, P2, one_at_a_time, set_rules};

const GATE: Tech = Tech::MissileWeaponsL1;
const THROWER: ObjectId = ObjectId(1);

/// The game (module docs), on `rules` set in tick 1 if given; run to tick 3, the rules in force.
fn game(rules: Option<&Ruleset>) -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(16); 10].join("\n")).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Grenadier, P1, Vec2::new(200.0, 320.0))
        .spawn_unit_at(1, ObjectKind::Grenadier, P2, Vec2::new(600.0, 320.0))
        .debug_at(
            1,
            DebugCommand::Spawn {
                kind: ObjectKind::Vault,
                owner: Some(P1),
                at: SpawnAt::Tile(TilePos::new(0, 0)),
                orientation: Default::default(),
            },
        );
    if let Some(rules) = rules {
        t.debug_at(1, set_rules(rules));
    }
    t.run_until(3);
    t
}

fn validate(t: &TestSim) -> Result<(), Reject> {
    let command = Command::Cast {
        casters: vec![THROWER],
        ability: AreaAbility::SonicGrenade,
        at: Vec2::new(400.0, 320.0),
    };
    t.sim().validate(&PlayerCommand { player: P1, command })
}

/// On the built-in rules the throw passes; gated, it is refused, naming the technology (`Reject::RequiresTech`), until
/// player 1 has it.
#[test]
fn a_gated_sonic_grenade_is_refused_until_its_owner_has_the_technology() {
    let _one = one_at_a_time();
    assert_eq!(validate(&game(None)), Ok(()));
    let mut rules = Ruleset::builtin();
    rules.factions.syndicate.sonic_grenade.gate = Some(GATE);
    let mut t = game(Some(&rules));
    assert_eq!(validate(&t), Err(Reject::RequiresTech(GATE)));
    t.debug_at(4, DebugCommand::CompleteResearch { player: P1, tech: GATE });
    t.run_until(4);
    assert_eq!(validate(&t), Ok(()));
}
