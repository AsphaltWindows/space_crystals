//! One kind of cargo at a time (`factions/gdo/units/supply_chopper.md > Cargo`), and the
//! Chopper's target domain while it lands (`systems/mechanics/carrying.md > Landing carrier`).

use sc_sim::combat::{can_hit, object_domain};
use sc_sim::defs::{Domain, TargetDomain};
use sc_sim::{SpawnSettings, landing, supply_run};

use super::*;

/// A loaded Chopper takes none of the three supply commands (Pick Up Supplies, Drop Off Supplies, Attach to Tower):
/// [`Reject::CarriesUnits`], whatever they name.
#[test]
fn a_chopper_with_units_aboard_refuses_the_supply_commands() {
    let mut t = chopper_and(PEACEKEEPER, 1);
    let (chopper, pk) = (id(1), id(2));
    let any = id(99);
    let kinds = [
        OrderKind::PickUpSupplies(any),
        OrderKind::DropOffSupplies(any),
        OrderKind::AttachToTower(any),
    ];
    for kind in kinds {
        assert_ne!(
            gate(&t, order(&[chopper], kind)),
            Err(Reject::CarriesUnits),
            "empty: {kind:?}"
        );
    }
    board(&mut t, &[pk], chopper);
    for kind in kinds {
        assert_eq!(gate(&t, order(&[chopper], kind)), Err(Reject::CarriesUnits), "{kind:?}");
    }
}

/// The negative test of U2 (`sc_sim::testing::invariants`): a Chopper with a Peacekeeper aboard that also held
/// Supplies would break it.
#[test]
fn a_chopper_with_units_and_supplies_aboard_breaks_u2() {
    let mut t = chopper_and(PEACEKEEPER, 1);
    let (chopper, pk) = (id(1), id(2));
    board(&mut t, &[pk], chopper);
    let load = |json: serde_json::Value| -> sc_sim::Sim { serde_json::from_value(json).expect("the state loads") };
    let saved = serde_json::to_value(t.sim()).expect("a state serializes");
    let check = |json: serde_json::Value| {
        let mut invariants = sc_sim::testing::invariants::Invariants::new(&load(saved.clone()));
        invariants
            .check_rules(&load(json), &Default::default())
            .map_err(|v| v.invariant)
    };
    assert_eq!(check(saved.clone()), Ok(()), "as saved");
    let mut both = saved.clone();
    let objects = both["objects"].as_array_mut().expect("the objects are a list");
    let o = objects
        .iter_mut()
        .find(|o| o["id"] == chopper.0)
        .expect("the Chopper is on the map");
    o["chopper"] = serde_json::json!({ "cargo": { "Supplies": 2 } });
    assert_eq!(check(both), Err("U2"), "units and Supplies at once");
}

/// A Chopper with Supplies aboard takes no Load ([`Reject::CarriesSupplies`]), and its Enter ends, as a full one's.
#[test]
fn a_chopper_with_supplies_aboard_refuses_a_load() {
    let mut t = started(&flat(), |scenario| {
        (scenario.spawn(CHOPPER, Some(P1), point(HOVER.x, HOVER.y)))
            .spawn(PEACEKEEPER, Some(P1), point(400.0, 600.0))
            .spawn_with(
                SpawnSettings::SupplyDeliveryStation {
                    starting_supplies: 4,
                    delivery_size: 4,
                    delivery_interval: 960,
                },
                SpawnAt::Tile(TilePos::new(11, 9)),
            )
    });
    let (chopper, pk, station) = (id(1), id(2), id(3));
    assert_eq!(
        gate(&t, order(&[chopper], OrderKind::Load(pk))),
        Ok(()),
        "empty: it loads"
    );
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[chopper], OrderKind::PickUpSupplies(station)));
    step_until(&mut t, 600, "it picks the Supplies up", |t| {
        supply_run::carried(object(t, chopper)) > 0
    });
    assert_eq!(
        gate(&t, order(&[chopper], OrderKind::Load(pk))),
        Err(Reject::CarriesSupplies)
    );
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[pk], OrderKind::Enter(chopper)));
    step_until(&mut t, 600, "the Enter ends", |t| is_idle(t, pk));
    assert!(aboard(&t, chopper).is_empty(), "no unit aboard");
}

/// An air-only weapon hits it while it lands, but not once it is down: the
/// Chopper is an Air target from the start of its landing, and a Ground one once down.
#[test]
fn an_air_only_weapon_hits_it_while_it_lands_but_not_once_it_is_down() {
    let mut t = chopper_and(PEACEKEEPER, 1);
    let (chopper, pk) = (id(1), id(2));
    let air = Some(TargetDomain::Air);
    assert!(can_hit(air, object_domain(object(&t, chopper))), "in flight");
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[pk], OrderKind::Enter(chopper)));
    step_until(&mut t, 60, "it starts landing", |t| {
        object(t, chopper).landing.is_some()
    });
    assert!(!landing::down(object(&t, chopper)));
    assert!(can_hit(air, object_domain(object(&t, chopper))), "landing");
    step_until(&mut t, 60, "it is down", |t| landing::down(object(t, chopper)));
    assert_eq!(object_domain(object(&t, chopper)), Domain::Ground);
    assert!(!can_hit(air, object_domain(object(&t, chopper))), "down");
    assert!(
        can_hit(Some(TargetDomain::Ground), object_domain(object(&t, chopper))),
        "a ground weapon hits it"
    );
}
