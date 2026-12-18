//! The stasis shell and the field's ring (`super::stasis_looks`), and what shows to whom.

use sc_sim::defs::OnUnitEffect;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Ability, Command, Faction, ObjectKind, PlayerId, SU_PER_GU, SpawnAt, Vec2};

use super::stasis_looks::{field_rings, stasis_shells};
use crate::fog::Sight;
use crate::tuning::ClientTuning;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const AT: Vec2 = Vec2::new(800.0, 800.0);

/// Player 1's Shield Battery with player 2's Disciple beside it, once the Battery has the energy for a Stasis.
fn game() -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(48); 32].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::ShieldBattery, Some(P1), SpawnAt::Point(AT))
        .spawn(
            ObjectKind::Disciple,
            Some(P2),
            SpawnAt::Point(AT + Vec2::new(60.0, 0.0)),
        )
        .start();
    t.without_auto_targeting();
    t.grant_at(1, P1, sc_sim::Tech::StasisShield);
    t.run_until(2200);
    t
}

fn id_of(t: &TestSim, kind: ObjectKind) -> sc_sim::ObjectId {
    t.sim().objects().find(|o| o.kind == kind).unwrap().id
}

fn ability(t: &mut TestSim, ability: Ability) {
    let units = vec![id_of(t, ObjectKind::ShieldBattery)];
    let at = t.sim().tick() + 1;
    t.at(at, P1, Command::Ability { units, ability });
    t.run_until(at + 4);
}

fn shells(t: &TestSim, player: PlayerId) -> usize {
    let sim = t.sim();
    stasis_shells(sim, &Sight::new(sim, player, true), 1.0, &ClientTuning::BUILTIN).len()
}

/// A unit in stasis gets a shell, seen by both sides; one not in stasis gets none; a player who sees neither unit
/// sees none; the shell is gone once the stasis ends.
#[test]
fn a_unit_in_stasis_shows_a_shell_to_whoever_sees_it() {
    let mut t = game();
    assert_eq!(shells(&t, P1), 0, "not in stasis");
    let target = id_of(&t, ObjectKind::Disciple);
    ability(
        &mut t,
        Ability::CastOn {
            spell: OnUnitEffect::Stasis,
            target,
        },
    );
    assert!(sc_sim::stasis::holds(t.sim().object(target).unwrap()));
    assert_eq!(shells(&t, P1), 1, "the caster's side");
    assert_eq!(shells(&t, P2), 1, "the held unit's own");
    assert_eq!(shells(&t, PlayerId(3)), 0, "hidden by the fog");
    t.run_until(t.sim().tick() + 400);
    assert_eq!(shells(&t, P1), 0, "stasis over");
}

/// A Battery whose field gives gets a ring of the field's radius round it; one held, in its own Stasis Shield, none,
/// and the ring is back once the stasis ends.
#[test]
fn a_field_that_gives_shows_a_ring_of_its_radius() {
    let mut t = game();
    let rings = |t: &TestSim, player| {
        let sim = t.sim();
        field_rings(sim, &Sight::new(sim, player, true), 1.0)
    };
    let radius = sc_sim::regeneration_aura::def_of(ObjectKind::ShieldBattery)
        .unwrap()
        .radius
        * SU_PER_GU;
    let on = rings(&t, P1);
    assert_eq!(on.len(), 1);
    assert_eq!(on[0].radius, radius);
    assert_eq!(rings(&t, P2).len(), 1, "seen by the foe that sees it too");
    assert!(rings(&t, PlayerId(3)).is_empty(), "hidden by the fog");
    let target = id_of(&t, ObjectKind::ShieldBattery);
    let spell = OnUnitEffect::Stasis;
    ability(&mut t, Ability::CastOn { spell, target });
    assert!(sc_sim::stasis::holds(t.sim().object(target).unwrap()));
    assert!(rings(&t, P1).is_empty(), "held");
    t.run_until(t.sim().tick() + 400);
    assert_eq!(rings(&t, P1).len(), 1, "released");
}
