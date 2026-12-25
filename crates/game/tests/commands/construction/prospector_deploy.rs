//! The Prospector's R, Deploy into Outpost (`factions/gdo/units/prospector.md`): R enters AwaitingPlacement of the
//! Outpost, whose 3 x 3 ghost follows the cursor, green or red by `Sim::vehicle_deploy_check`, and turns as a
//! building's; a click sends one `VehicleDeployAt` with the ghost's origin and orientation to one Prospector,
//! Shift-clicks going on to the next of a group.

use space_crystals::command_ui::Builder;

use super::*;

const OUTPOST: ObjectKind = ObjectKind::Outpost;
const SIZE: (u32, u32) = (3, 3);
/// Player 1's Prospectors, after [`construction_scenario`]'s objects.
const PROSPECTORS: [u32; 3] = [9, 10, 11];
/// Three clear sites in view, one for each Prospector.
const SITES: [TilePos; 3] = [TilePos::new(27, 15), TilePos::new(30, 15), TilePos::new(28, 11)];

/// Where Prospector `id` stands, and is drawn.
fn prospector_at(id: u32) -> Vec2 {
    TilePos::new(22 + 3 * (id as i32 - 9), 19).center()
}

fn prospector_game() -> App {
    let mut scenario = construction_scenario();
    for id in PROSPECTORS {
        let at = SpawnAt::Point(prospector_at(id));
        let spawn = Spawn::new(ObjectKind::Prospector, Some(SlotId(1)), at);
        scenario.map.spawns.push(spawn);
    }
    game_of(scenario)
}

fn select_prospectors(app: &mut App, ids: &[u32]) {
    let points: Vec<Vec2> = ids.iter().map(|&id| prospector_at(id)).collect();
    select_around(app, &points, ids);
}

fn deploy_to(origin: TilePos) -> OrderKind {
    OrderKind::VehicleDeployAt {
        into: OUTPOST,
        origin,
        orientation: Default::default(),
    }
}

/// R is live on a Prospector and enters the placement of an Outpost: a 3 x 3 ghost that follows the cursor, snapped to
/// the grid; a plain click sends one deploy with its origin, and ends placement.
#[test]
fn r_enters_the_placement_of_an_outpost_and_a_click_sends_one_deploy() {
    let mut app = prospector_game();
    select_prospectors(&mut app, &[9]);
    let shown = buttons(&mut app).into_iter().find(|b| b.0 == r()).expect("R");
    assert_eq!(shown.1, PanelButton::Command(PanelCommand::DeployAt(OUTPOST)));
    assert_ne!(shown.2, ButtonLook::Disabled);
    tap(&mut app, &[], KeyCode::KeyR);
    assert_eq!(placing(&app), Some(Placing::deploy_at(OUTPOST)));
    hover(&mut app, middle(SITES[0], SIZE) + Vec2::new(10.0, -12.0));
    let shown = ghost(&app).expect("a ghost");
    assert_eq!((shown.kind, shown.origin, shown.size), (OUTPOST, SITES[0], SIZE));
    assert!(shown.is_valid());
    click(&mut app, middle(SITES[0], SIZE), &[]);
    assert_eq!(orders(&app), [given(&[9], deploy_to(SITES[0]), false)]);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
}

/// The Outpost's ghost turns as a building's does (`factions/gdo/units/prospector.md > Deploy into Outpost (ability)`):
/// its sides lettered as its ABAC has them, R in placement turns it 90° clockwise, Side B from east to south, and the
/// click sends the deploy turned so.
#[test]
fn r_turns_the_outposts_ghost_and_the_deploy_carries_its_orientation() {
    use SideLetter::{A, B, C};
    let mut app = prospector_game();
    select_prospectors(&mut app, &[9]);
    tap(&mut app, &[], KeyCode::KeyR);
    hover(&mut app, middle(SITES[0], SIZE));
    let sides = |app: &App| ghost(app).and_then(|shown| shown.sides);
    assert_eq!(sides(&app), Some([A, B, A, C]), "unturned, Side B east");
    tap(&mut app, &[], KeyCode::KeyR);
    let orientation = placing(&app).map(|p| p.orientation).expect("placing");
    assert_eq!(orientation.rotation, Rotation::R90);
    assert_eq!(sides(&app), Some([C, A, B, A]), "Side B south");
    assert!(ghost(&app).is_some_and(|shown| shown.is_valid()));
    click(&mut app, middle(SITES[0], SIZE), &[]);
    let turned = OrderKind::VehicleDeployAt {
        into: OUTPOST,
        origin: SITES[0],
        orientation,
    };
    assert_eq!(orders(&app), [given(&[9], turned, false)]);
}

/// The ghost is red over a building the player knows of and over unbuildable ground; an invalid click sends nothing
/// and placement goes on.
#[test]
fn the_ghost_is_red_over_a_building_and_over_water() {
    let mut app = prospector_game();
    select_prospectors(&mut app, &[9]);
    tap(&mut app, &[], KeyCode::KeyR);
    for origin in [TilePos::new(21, 12), TilePos::new(17, 10)] {
        hover(&mut app, middle(origin, SIZE));
        assert!(!ghost(&app).expect("a ghost").is_valid(), "{origin:?}");
        click(&mut app, middle(origin, SIZE), &[]);
        assert_eq!(orders(&app), []);
        assert_eq!(placing(&app), Some(Placing::deploy_at(OUTPOST)));
    }
}

/// With three Prospectors selected, three Shift-clicks send one deploy to each, in selection order: placement goes on
/// while one has none, and ends after the third (`systems/controls/selection.md > No smart-casting`).
#[test]
fn shift_clicks_go_one_to_each_prospector_and_end_the_placement() {
    let mut app = prospector_game();
    select_prospectors(&mut app, &PROSPECTORS);
    tap(&mut app, &[], KeyCode::KeyR);
    press_keys(&mut app, &[KeyCode::ShiftLeft]);
    let queued = Builder::Prospectors { queued: true };
    for site in &SITES[..2] {
        click(&mut app, middle(*site, SIZE), &[]);
        let expected = Placing {
            builder: queued,
            ..Placing::deploy_at(OUTPOST)
        };
        assert_eq!(
            placing(&app),
            Some(expected),
            "a Prospector of the group has no deploy yet"
        );
    }
    click(&mut app, middle(SITES[2], SIZE), &[]);
    assert_eq!(placing(&app), None);
    release_keys(&mut app, &[KeyCode::ShiftLeft]);
    let expected: Vec<_> = (PROSPECTORS.iter().zip(SITES))
        .map(|(&id, site)| given(&[id], deploy_to(site), true))
        .collect();
    assert_eq!(orders(&app), expected);
}

/// A plain click with two selected goes to the first only, and ends placement.
#[test]
fn a_plain_click_with_a_group_ends_the_placement() {
    let mut app = prospector_game();
    select_prospectors(&mut app, &PROSPECTORS);
    tap(&mut app, &[], KeyCode::KeyR);
    click(&mut app, middle(SITES[0], SIZE), &[]);
    assert_eq!(orders(&app), [given(&[9], deploy_to(SITES[0]), false)]);
    assert_eq!(placing(&app), None);
}

/// A queued Deploy into Outpost shows the Outpost's ghost at its site (the lingering build ghost), the order drawn with
/// no point marker of its own (`systems/controls/hud.md > Indicator assignments`).
#[test]
fn a_queued_deploy_shows_the_outposts_ghost_at_its_site() {
    let mut app = prospector_game();
    select_prospectors(&mut app, &[9]);
    tap(&mut app, &[], KeyCode::KeyR);
    click(&mut app, middle(SITES[0], SIZE), &[]);
    run_collecting(&mut app, 2);
    let sim = app.world().resource::<SimRes>();
    let (sites, _) = space_crystals::placement::lingering::lingering_sites(sim, PlayerId(1));
    let [site] = sites[..] else {
        panic!("one ghost: {sites:?}");
    };
    assert_eq!((site.origin, site.w, site.h), (SITES[0], SIZE.0, SIZE.1));
    let row = space_crystals::command_ui::orders::row(deploy_to(SITES[0]));
    assert!(row.indicator.is_none(), "no point marker beside the ghost");
}
