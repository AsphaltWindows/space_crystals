//! The golden game `gdo_outpost` (`factions/gdo/units/prospector.md`, `factions/gdo/structures/outpost.md`): a
//! Prospector deploys into an Outpost at a site, and a Generator is placed in the build area it adds.

use sc_sim::{BuildingOrientation, ConstructionCommand, secs};

use super::*;

const PROSPECTOR: ObjectId = ObjectId(3);
const CENTER: ObjectId = ObjectId(1);
/// The Outpost's site, tiles 30 to 32 by 20 to 22, out of the Deployment Center's build area.
const SITE: TilePos = TilePos::new(30, 20);
/// Where the Generator goes: 2 grid units beyond the Outposts east edge, in the sight it gives.
const GENERATOR_AT: TilePos = TilePos::new(35, 20);
/// The Generator's Place, long after the Outpost stands.
const PLACE: Tick = secs(43.75);
const END: Tick = secs(47.5);

/// Player 1 plays the GDO with a Deployment Center and a Prospector; player 2 has a Barracks far off. At tick 1 the
/// Deployment Center constructs a Generator and the Prospector is ordered to deploy at [`SITE`]: it drives there and
/// becomes the Outpost. At [`PLACE`] the Generator is placed at [`GENERATOR_AT`], beyond the Deployment Center's
/// build area and inside the Outpost's.
pub(crate) fn gdo_outpost() -> Game {
    let builder = ScenarioBuilder::new(&open(50, 40))
        .spawn(
            ObjectKind::DeploymentCenter,
            Some(P1),
            SpawnAt::Tile(TilePos::new(2, 2)),
        )
        .spawn(ObjectKind::Barracks, Some(P2), SpawnAt::Tile(TilePos::new(44, 34)))
        .spawn(ObjectKind::Prospector, Some(P1), at(26, 21));
    let construction = |command| PlayerCommand {
        player: P1,
        command: Command::Construction {
            objects: vec![CENTER],
            command,
        },
    };
    let deploy = OrderKind::VehicleDeployAt {
        into: ObjectKind::Outpost,
        origin: SITE,
        orientation: Default::default(),
    };
    let place = ConstructionCommand::Place {
        origin: GENERATOR_AT,
        orientation: BuildingOrientation::default(),
    };
    let commands = vec![
        (1, construction(ConstructionCommand::Construct(ObjectKind::Generator))),
        (1, order(P1, [PROSPECTOR.0], deploy)),
        (PLACE, construction(place)),
    ];
    Game {
        scenario: builder.build(),
        commands,
        script: None,
        end: END,
        during: |_, _| {},
        expect: |sim| {
            let outpost = sim.object(PROSPECTOR).expect("the Outpost");
            assert_eq!(outpost.kind, ObjectKind::Outpost);
            let placed = sim
                .objects()
                .filter(|o| o.kind == ObjectKind::Generator && o.placement.is_some_and(|p| p.origin == GENERATOR_AT));
            assert_eq!(placed.count(), 1, "the Generator, in the Outpost's area");
        },
    }
}
