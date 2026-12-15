//! The blight's cells as plain data: each cell of a patch that still holds Blight, at its centre; a cleaned one not
//! drawn; over the viewer's Visible tiles only.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Ability, Command, Faction, ObjectId, ObjectKind, OrderKind, PlayerId, Sim, SpawnAt, Tech};

use super::*;
use crate::fog::Sight;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Where the Hand of Heaven stands, su.
const HAND_AT: Vec2 = Vec2::new(400.0, 708.0);
/// Where the missile lands, su: the centre of a cell, 404 su east of the Hand, inside its range and its sight.
pub(crate) const TARGET_AT: Vec2 = Vec2::new(804.0, 708.0);

/// Player 1's Storage at the circle's east edge, its tile.
pub(crate) const STORAGE_TILE: TilePos = TilePos::new(13, 10);

/// The object of `kind` nearest `near`: a scenario's object found by what it is and where it stands.
pub(crate) fn found(sim: &Sim, kind: ObjectKind, near: Vec2) -> ObjectId {
    let objects = sim.objects().filter(|o| o.kind == kind);
    let nearest = objects.min_by(|a, b| a.pos.distance(near).total_cmp(&b.pos.distance(near)));
    nearest
        .map(|o| o.id)
        .unwrap_or_else(|| panic!("no {kind:?} near {near}"))
}

/// On a flat 40 × 22 map, a Storage each in a corner, which keep both players in the game, player 1's Hand of Heaven,
/// Blight researched and its payload switched to it, player 1's Militant at [`TARGET_AT`], where the Hand's Attack
/// Ground lands one missile, and player 1's Storage at [`STORAGE_TILE`]: run until the patch is laid, the Militant and
/// the Storage picking up (cleaning) the cells under them, poisoned. Player 2 sees none of it.
pub(crate) fn landed() -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 22].join("\n"))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Storage, Some(P1), SpawnAt::Tile(TilePos::new(2, 2)))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(36, 18)))
        .spawn(ObjectKind::HandOfHeaven, Some(P1), SpawnAt::Point(HAND_AT))
        .spawn(ObjectKind::Militant, Some(P1), SpawnAt::Point(TARGET_AT))
        .spawn(ObjectKind::Storage, Some(P1), SpawnAt::Tile(STORAGE_TILE))
        .start();
    t.without_auto_targeting();
    let hand = found(t.sim(), ObjectKind::HandOfHeaven, HAND_AT);
    t.grant_at(1, P1, Tech::BlightPayload);
    let to_blight = Command::Ability {
        units: vec![hand],
        ability: Ability::Payload { blight: true },
    };
    t.at(2, P1, to_blight);
    t.order_at(3, P1, &[hand], OrderKind::AttackGround(TARGET_AT), false);
    t.run_until(3);
    for _ in 0..400 {
        if !t.sim().blights().is_empty() {
            return t;
        }
        t.step();
    }
    panic!("no patch laid in 400 ticks");
}

/// The centre of the cell at `centre` (su, flat ground) in Bevy's world space.
fn drawn(centre: Vec2) -> Vec2 {
    Vec2::new(centre.x, -centre.y)
}

/// Every cell of the patch that still holds Blight is drawn, at its centre, for the Hand's owner, who sees it, and for
/// everyone while the fog doesn't apply; the cells the Militant picked up at the landing, cleaned, are not; none for
/// player 2, who sees none of it.
#[test]
fn each_uncleaned_cell_of_a_patch_is_drawn_over_the_viewer_s_visible_tiles() {
    let t = landed();
    let sim = t.sim();
    let patches = &sim.blights().patches;
    assert_eq!(patches.len(), 1);
    let held: Vec<Vec2> = patches[0].cells().collect();
    assert!(held.len() > 200, "most of a circle's 450 cells: {}", held.len());
    let shown = |player, fogged| {
        let sight = Sight::new(sim, player, fogged);
        blight_cells(sim, |tile| sight.shows_field(tile))
    };
    let own = shown(P1, true);
    let expected: Vec<Vec2> = held.iter().map(|&centre| drawn(centre)).collect();
    assert_eq!(own, expected);
    assert!(!own.contains(&drawn(TARGET_AT)), "the Militant's cell, cleaned");
    assert!(
        own.contains(&drawn(TARGET_AT - Vec2::new(48.0, 0.0))),
        "a cell beside it"
    );
    assert_eq!(shown(P2, true), [], "out of their sight");
    assert_eq!(shown(P2, false), expected, "the fog off");
}

/// Each cell shows by the tile it lies in: over one tile alone, only that tile's cells are drawn; over none, none.
#[test]
fn a_cell_shows_by_its_own_tile() {
    let t = landed();
    let sim = t.sim();
    let tile = TilePos::containing(TARGET_AT - Vec2::new(64.0, 0.0));
    let one = blight_cells(sim, |shown| shown == tile);
    let expected: Vec<Vec2> = (sim.blights().patches[0].cells())
        .filter(|&centre| TilePos::containing(centre) == tile)
        .map(drawn)
        .collect();
    assert!(!one.is_empty() && one.len() < sim.blights().patches[0].count() as usize);
    assert_eq!(one, expected);
    assert_eq!(blight_cells(sim, |_| false), []);
}
