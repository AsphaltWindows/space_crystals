//! The running cost totals of a side (`core/arena.md > Setup > Running cost totals`): what its army and its research
//! cost, each in its own figures.

use super::*;
use sc_sim::economy::price::{augmentation_price, price, tech_price};
use sc_sim::{Augmentation, OrderKind, Tech};

fn units(kind: ObjectKind, n: usize) -> Vec<ArenaObject> {
    (0..n).map(|i| unit(kind, 500.0 + 100.0 * i as f32, 500.0)).collect()
}

/// Six Peacekeepers total 420 Space Crystals (`core/arena.md > Running cost totals`, Army).
#[test]
fn six_peacekeepers_total_420_space_crystals() {
    let totals = side(Faction::Gdo, units(ObjectKind::Peacekeeper, 6)).totals();
    assert_eq!(totals.army.crystals, 420);
    assert_eq!(
        (totals.army.supplies, totals.army.flux, totals.army.recruits),
        (0, 0, 0)
    );
    assert_eq!(totals.research, Default::default());
}

/// Four Guards total 500; side 2's Laser Weapons at level 2 is priced apart in its research, its army unchanged
/// (`core/arena.md > Running cost totals`, Research listed separately).
#[test]
fn research_is_priced_apart_from_the_army() {
    let plain = side(Faction::Syndicate, units(ObjectKind::Guard, 4));
    let mut researched = plain.clone();
    researched.techs.extend([Tech::LaserWeaponsL1, Tech::LaserWeaponsL2]);
    assert_eq!(plain.totals().army.crystals, 500);
    let totals = researched.totals();
    assert_eq!(totals.army, plain.totals().army);
    let (one, two) = (tech_price(Tech::LaserWeaponsL1), tech_price(Tech::LaserWeaponsL2));
    assert!(two.crystals > 0);
    assert_eq!(totals.research, one.plus(two));
}

/// A Psion counts what it charges (`core/arena.md > Running cost totals`): its Essence and Flux as Space Crystals on
/// the built-in rules (`sc_sim::defs::ColonistsRules::refined_as_crystals`), 200 each, and no Flux of its own.
#[test]
fn a_psion_counts_what_it_charges() {
    let totals = side(Faction::Colonists, units(ObjectKind::Psion, 2)).totals();
    let one = price(ObjectKind::Psion).unwrap();
    assert_eq!((one.crystals, one.flux, one.essence), (200, 0, 0));
    assert_eq!((totals.army.crystals, totals.army.flux), (400, 0));
}

/// A Disciple costs a Recruit (`core/arena.md > Running cost totals`, Army: Recruits).
#[test]
fn a_disciples_recruit_is_listed_apart() {
    let totals = side(Faction::Cults, units(ObjectKind::Disciple, 3)).totals();
    assert_eq!(totals.army.recruits, 3 * price(ObjectKind::Disciple).unwrap().recruits);
    assert!(totals.army.recruits >= 3);
}

/// What a structure holds is counted in its side's army (`core/arena.md > Running cost totals`, Army: the units and
/// structures placed).
#[test]
fn an_occupant_is_counted_in_its_sides_army() {
    let mut bunker = structure(ObjectKind::Bunker, 30, 30);
    let empty = side(Faction::Gdo, vec![bunker.clone()]).totals().army;
    bunker.occupants = vec![
        sc_sim::ArenaOccupant::new(ObjectKind::Peacekeeper),
        sc_sim::ArenaOccupant::new(ObjectKind::Peacekeeper),
    ];
    let full = side(Faction::Gdo, vec![bunker]).totals().army;
    assert_eq!(full.crystals, empty.crystals + 140);
}

/// An augmented Cults unit's augmentations are counted in the army (`core/arena.md > Running cost totals`, Army:
/// each Cults unit's augmentations, bought per unit).
#[test]
fn an_augmented_units_augmentations_are_counted_in_the_army() {
    let plain = unit(ObjectKind::Disciple, 500.0, 500.0);
    let mut augmented = plain.clone();
    augmented.augmentation = Augmentation {
        constitution: true,
        metabolism: true,
    };
    let extra = augmentation_price(augmented.augmentation);
    assert!(extra.crystals > 0);
    let base = side(Faction::Cults, vec![plain]).totals().army;
    let with = side(Faction::Cults, vec![augmented]).totals().army;
    assert_eq!(with, base.plus(extra));
}

/// With both sides seeing the whole map, a Rocketman fires at a unit 7 grid units away with no other unit near
/// (`core/arena.md > Vision and energy`, Vision).
#[test]
fn a_rocketman_fires_at_a_unit_7_grid_units_away() {
    let mut t = started(fight(
        side(Faction::Gdo, vec![unit(ObjectKind::Rocketman, 1000.0, 1000.0)]),
        side(
            Faction::Gdo,
            vec![unit(ObjectKind::Peacekeeper, 1000.0 + 7.0 * 64.0, 1000.0)],
        ),
    ));
    t.without_auto_targeting();
    let (rocketman, target) = (
        id_of(t.sim(), ObjectKind::Rocketman),
        id_of(t.sim(), ObjectKind::Peacekeeper),
    );
    let before = t.sim().object(target).unwrap().hp;
    t.order_at(1, P1, &[rocketman], OrderKind::Attack(target), false);
    t.run_until(200);
    let hurt = t.sim().object(target).is_none_or(|o| o.hp < before);
    assert!(hurt, "the Peacekeeper took no damage from 7 grid units");
}
