//! The gate on Refract (`systems/mechanics/refract.md > Tech gate`, `systems/mechanics/refract.md > Rules`;
//! `systems/mechanics/ability_cooldowns.md`): its technology, its cooldown, paused with its time in stasis
//! (`systems/mechanics/stasis.md`), and the disable (`systems/mechanics/disabled.md`), which refuses it but leaves a
//! Refract running.

use sc_sim::defs::{AreaAbility, OnUnitEffect, Tech};
use sc_sim::{DebugCommand, SpawnAt, TilePos};

use super::*;

/// Without `Tech::Refract`, the cast is refused (`Reject::RequiresTech`), and a press does nothing.
#[test]
fn refused_without_its_technology() {
    let mut t = game(&[(BIKE, P1, AT)], false, false);
    assert_eq!(
        validate(&t, P1, cast(&[UNIT])),
        Err(Reject::RequiresTech(Tech::Refract))
    );
    t.ability_at(2, P1, &[UNIT], REFRACT).run_until(2);
    assert!(starts(&t).is_empty() && !hidden(&t, UNIT));
}

/// Cast in tick 2, Refract is refused while its cooldown runs (`Reject::CoolingDown`), through tick 961 (960 frames
/// from the cast, its time over long since), a press in tick 961 doing nothing; a press in tick 962 refracts again.
#[test]
fn refused_while_cooling_down_then_allowed_960_frames_from_the_cast() {
    let mut t = game(&[(BIKE, P1, AT)], true, false);
    t.ability_at(2, P1, &[UNIT], REFRACT).run_until(2);
    assert_eq!(validate(&t, P1, cast(&[UNIT])), Err(Reject::CoolingDown));
    t.run_until(2 + COOLDOWN - 2);
    assert!(!refracted(&t, UNIT), "its time over");
    assert_eq!(
        validate(&t, P1, cast(&[UNIT])),
        Err(Reject::CoolingDown),
        "for tick 961"
    );
    t.ability_at(2 + COOLDOWN - 1, P1, &[UNIT], REFRACT)
        .run_until(2 + COOLDOWN - 1);
    assert_eq!(validate(&t, P1, cast(&[UNIT])), Ok(()), "for tick 962");
    t.ability_at(2 + COOLDOWN, P1, &[UNIT], REFRACT).run_until(2 + COOLDOWN);
    assert_eq!(starts(&t), [(2, UNIT), (2 + COOLDOWN, UNIT)]);
}

/// Player 1's bike refracts in tick 1095; player 1's Shield Battery west of it, its cabin facing it, with its 100
/// energy at tick 1100, holds it in stasis from tick 2201 for the Stasis Shield's time `s`: its Refract and its
/// cooldown stand still meanwhile, so the Refract ends `s` ticks later than it would have (tick 2374), and the cast is
/// allowed again `s` ticks later than 960 frames from the cast.
#[test]
fn stasis_pauses_its_time_and_its_cooldown() {
    let battery = ObjectId(2);
    let mut t = game(
        &[
            (BIKE, P1, AT),
            (ObjectKind::ShieldBattery, P1, AT - Vec2::new(150.0, 0.0)),
        ],
        true,
        false,
    );
    let unit = ObjectKind::ShieldBattery.def().unit.as_ref().expect("a unit");
    let stasis = unit
        .spells
        .iter()
        .find_map(|s| s.on_unit(OnUnitEffect::Stasis))
        .expect("its Stasis Shield");
    let s = stasis.time;
    let cast_at = 2189;
    t.ability_at(cast_at, P1, &[UNIT], REFRACT);
    let shield = Ability::CastOn {
        spell: OnUnitEffect::Stasis,
        target: UNIT,
    };
    t.ability_at(2201, P1, &[battery], shield).run_until(2201);
    assert!(sc_sim::stasis::holds(t.sim().object(UNIT).expect("alive")), "in stasis");
    let left = refract::left(t.sim().object(UNIT).expect("alive"));
    t.run_until(2201 + s - 2);
    assert!(
        sc_sim::stasis::holds(t.sim().object(UNIT).expect("alive")),
        "still in stasis"
    );
    assert_eq!(
        refract::left(t.sim().object(UNIT).expect("alive")),
        left,
        "its time stood still"
    );
    while ends(&t).is_empty() {
        assert!(t.sim().tick() < cast_at + TIME + s + 10, "it ends\n{}", t.ascii(None));
        t.step();
    }
    assert_eq!(ends(&t), [(cast_at + TIME - 1 + s, UNIT, RefractEnd::Time)]);
    let ready = cast_at + COOLDOWN + s;
    t.run_until(ready - 2);
    assert_eq!(
        validate(&t, P1, cast(&[UNIT])),
        Err(Reject::CoolingDown),
        "for tick {}",
        ready - 1
    );
    t.run_until(ready - 1);
    assert_eq!(validate(&t, P1, cast(&[UNIT])), Ok(()), "for tick {ready}");
}

/// Player 1's Grenadier throws its EMP Grenade at two of player 1's Assault Bikes in tick 2, one of which refracts in
/// tick 3: after the burst, the other, disabled, can't refract (`Reject::Disabled`), and the first stays refracted.
#[test]
fn a_disabled_bike_cannot_cast_it_and_a_refracted_one_stays_refracted() {
    let (first, second, grenadier) = (UNIT, ObjectId(2), ObjectId(3));
    let mut t = game(
        &[
            (BIKE, P1, AT + Vec2::new(0.0, -24.0)),
            (BIKE, P1, AT + Vec2::new(0.0, 24.0)),
            (ObjectKind::Grenadier, P1, AT - Vec2::new(192.0, 0.0)),
        ],
        true,
        false,
    );
    // The grenade needs a finished Vault of the thrower's.
    let vault = DebugCommand::Spawn {
        kind: ObjectKind::Vault,
        owner: Some(P1),
        at: SpawnAt::Tile(TilePos::new(0, 0)),
        orientation: Default::default(),
    };
    t.debug_at(2, vault);
    let throw = Command::Cast {
        casters: vec![grenadier],
        ability: AreaAbility::EmpGrenade,
        at: AT,
    };
    t.at(3, P1, throw).ability_at(4, P1, &[first], REFRACT).run_until(4);
    assert!(refracted(&t, first), "refracted");
    let disabled = |t: &TestSim, id: ObjectId| t.sim().object(id).is_some_and(|o| o.disabled.is_some());
    while !disabled(&t, second) {
        assert!(
            t.sim().tick() < 4 + TIME - 2,
            "the burst disables it while the first is refracted\n{}",
            t.ascii(None)
        );
        t.step();
    }
    assert!(disabled(&t, first) && refracted(&t, first), "disabled, still refracted");
    assert_eq!(validate(&t, P1, cast(&[second])), Err(Reject::Disabled));
    t.ability_at(t.sim().tick() + 1, P1, &[second], REFRACT).step();
    assert_eq!(starts(&t), [(4, first)]);
}
