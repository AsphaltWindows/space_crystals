//! What the editor's preview (`Sim::preview`) shows of a fight's sides (`core/arena.md > Setup`, Tools).

use super::*;
use sc_sim::augmentation::Augmentation;
use sc_sim::object::Rotation;
use sc_sim::{ArenaOccupant, Tech};

/// A valid fight previews as it starts: each side's objects with its player, set up as placed, and each side with
/// its research and an empty bank.
#[test]
fn a_valid_fight_previews_as_it_starts() {
    let mut north = unit(ObjectKind::Rocketman, 1000.0, 1000.0);
    north.facing = Rotation::R270;
    let mut bunker = structure(ObjectKind::Bunker, 30, 30);
    bunker.occupants = vec![ArenaOccupant::new(ObjectKind::Peacekeeper)];
    let mut gdo = side(Faction::Gdo, vec![north, bunker]);
    gdo.techs = [Tech::MissileWeaponsL1].into();
    let mut gunner = unit(ObjectKind::Gunner, 3500.0, 3500.0);
    gunner.augmentation = Augmentation {
        constitution: true,
        metabolism: true,
    };
    let mut cults = side(Faction::Cults, vec![gunner]);
    cults.techs = [Tech::EnhancedConstitutionL1, Tech::ImprovedMetabolismL1].into();
    let scenario = fight(gdo, cults);
    let problems = scenario.validate();
    assert!(problems.is_empty(), "{problems:?}");

    let (preview, ids) = Sim::preview(&scenario);
    let game = Sim::try_new(&scenario).unwrap();
    assert_eq!(preview.state_hash(), game.state_hash());
    assert_eq!(preview, game);
    assert!(ids.is_empty(), "the ground has no pre-placed objects");
    assert_eq!(of_kind(&preview, ObjectKind::Rocketman).owner, Some(P1));
    assert_eq!(of_kind(&preview, ObjectKind::Bunker).owner, Some(P1));
    assert_eq!(of_kind(&preview, ObjectKind::Gunner).owner, Some(P2));
}

/// An object overlapping another, which validation refuses, still shows, as overlapping pre-placed objects do.
#[test]
fn an_object_overlapping_another_still_shows() {
    let turret = || structure(ObjectKind::MissileTurret, 10, 10);
    let scenario = fight(
        side(Faction::Gdo, vec![turret()]),
        side(
            Faction::Gdo,
            vec![turret(), unit(ObjectKind::Peacekeeper, 3500.0, 3500.0)],
        ),
    );
    assert!(Sim::try_new(&scenario).is_err());

    let (preview, _) = Sim::preview(&scenario);
    let turrets: Vec<_> = (preview.objects())
        .filter(|o| o.kind == ObjectKind::MissileTurret)
        .map(|o| (o.owner, o.pos))
        .collect();
    assert_eq!(turrets.len(), 2);
    assert_eq!((turrets[0].0, turrets[1].0), (Some(P1), Some(P2)));
    assert_eq!(turrets[0].1, turrets[1].1);
    assert_eq!(of_kind(&preview, ObjectKind::Peacekeeper).owner, Some(P2));
}
