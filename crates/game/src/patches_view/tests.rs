//! The trail's discs as plain data: one a sludge patch, as wide as it, at its centre; over the viewer's Visible tiles
//! only; shrinking over its last ticks.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Ability, Command, Faction, ObjectKind, OrderKind, PlayerId, SpawnAt, Target};

use sc_sim::{TilePos, VisibilityState};

use super::*;
use crate::fog::Sight;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const LOOK: crate::tuning::look::LookTuning = crate::tuning::look::BUILTIN;

/// Player 1's Shadebringer (1) laying its trail east from (300, 300) on a flat 64 × 20 map from tick 2 on, its
/// Sludge on and a move to (950, 300); player 2's Guard (2) at the map's far east end, (3900, 300), which sees none of
/// it. Tick 40 has run.
fn laying() -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(64); 20].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .spawn(
            ObjectKind::Shadebringer,
            Some(P1),
            SpawnAt::Point(Vec2::new(300.0, 300.0)),
        )
        .spawn(ObjectKind::Guard, Some(P2), SpawnAt::Point(Vec2::new(3950.0, 300.0)))
        .start();
    let units = vec![sc_sim::ObjectId(1)];
    let on = Command::Ability {
        units: units.clone(),
        ability: Ability::Sludge { on: true },
    };
    t.at(2, P1, on);
    let to = OrderKind::Move(Target::Point(sc_sim::Vec2::new(950.0, 300.0)));
    t.order_at(2, P1, &units, to, false);
    t.run_until(40);
    t
}

/// A disc for each sludge patch, in the patches' order, centred on its centre (on flat ground, its view point turned
/// into Bevy's world space) and as wide as it, the newest whole: for the Shadebringer's owner, who sees its trail,
/// and for everyone while the fog doesn't apply; none for player 2, whose Guard sees none of it.
#[test]
fn each_sludge_patch_is_a_disc_over_the_viewer_s_visible_tiles() {
    let t = laying();
    let sim = t.sim();
    let patches: Vec<_> = sim.patches().iter().copied().collect();
    assert!(patches.len() > 5, "a trail: {patches:?}");
    let shown = |player, fogged| {
        let sight = Sight::new(sim, player, fogged);
        sludge_discs(sim, |tile| sight.shows_field(tile), 1.0, LOOK.sludge_fade_ticks)
    };
    let own = shown(P1, true);
    let expected: Vec<Disc> = (patches.iter())
        .map(|patch| Disc {
            center: Vec2::new(patch.centre.x, -patch.centre.y),
            radius: patch.radius,
            tiles: None,
            lift: Vec2::ZERO,
        })
        .collect();
    assert_eq!(own, expected);
    assert_eq!(own[0].radius, 32.0, "the trail's 64 su");
    let theirs = shown(P2, true);
    assert_eq!(theirs, [], "out of their sight");
    let unfogged = shown(P2, false);
    assert_eq!(unfogged, expected, "the fog off");
}

/// A patch shows whole until its last `sludge_fade_ticks` (64), then shrinks, by the sim's ticks plus the render
/// alpha, to 0.4 of its radius at its last tick's end, the one before its `until`; with no fade, whole to its end.
#[test]
fn a_patch_shrinks_over_its_last_ticks() {
    let fade = LOOK.sludge_fade_ticks;
    assert_eq!(fade, 64);
    let until = 200;
    let share = |tick, alpha| shown_share(tick, alpha, until, fade);
    let near = |share: f32, expected: f32| (share - expected).abs() < 1e-6;
    assert_eq!(share(100, 1.0), 1.0);
    assert_eq!(share(until - 1 - 64, 1.0), 1.0, "64 ticks left");
    assert!(near(share(until - 1 - 32, 1.0), 0.7), "halfway");
    assert!(
        near(share(until - 1 - 32, 0.5), 0.4 + 0.6 * 32.5 / 64.0),
        "half a tick more left"
    );
    assert!(near(share(until - 1, 1.0), SHRUNK), "its last tick's end");
    assert_eq!(shown_share(until - 1, 1.0, until, 0), 1.0, "no fade");
}

/// The easternmost of the trail's patches (laid east from (300, 300)) that lies across the edge between two columns of
/// tiles: its centre's column and the next one east, the trail's patches before it in its column or west of it. Its
/// disc covers tiles of both, in two rows.
fn across_an_edge(t: &TestSim) -> (sc_sim::patches::Patch, i32) {
    let patch = (t.sim().patches().iter())
        .filter(|p| TilePos::containing(p.centre).x != TilePos::containing(p.centre + Vec2::new(p.radius, 0.0)).x)
        .max_by(|a, b| a.centre.x.total_cmp(&b.centre.x))
        .copied()
        .expect("a patch across an edge");
    (patch, TilePos::containing(patch.centre).x)
}

/// The square, Bevy world space, that holds every point of `shapes`.
fn bounds(shapes: &[Vec<Vec2>]) -> (Vec2, Vec2) {
    let points = shapes.iter().flatten();
    let min = points.clone().fold(Vec2::INFINITY, |a, &p| a.min(p));
    (min, points.fold(Vec2::NEG_INFINITY, |a, &p| a.max(p)))
}

/// A patch over the edge between a Visible tile and one that isn't (Explored, as the player once saw it) is drawn over
/// the Visible one only: its disc clipped to that column's squares, up to the edge (its x, Bevy world space too), and
/// nothing past it.
#[test]
fn a_patch_across_the_edge_of_sight_is_drawn_over_the_visible_tile_only() {
    let t = laying();
    let (patch, column) = across_an_edge(&t);
    let state = |tile: TilePos| match tile.x <= column {
        true => VisibilityState::Visible,
        false => VisibilityState::Explored,
    };
    let discs = sludge_discs(t.sim(), |tile| state(tile) == VisibilityState::Visible, 1.0, 0);
    let disc = (discs.iter())
        .find(|disc| disc.center == Vec2::new(patch.centre.x, -patch.centre.y))
        .expect("its disc");
    let tiles = disc.tiles.clone().expect("clipped");
    assert!(
        !tiles.is_empty() && tiles.iter().all(|tile| tile.x == column),
        "{tiles:?}"
    );
    let edge = (column + 1) as f32 * sc_sim::SU_PER_GU;
    let (min, max) = bounds(&disc.shapes(0.0));
    assert!((max.x - edge).abs() < 1e-3, "up to the edge: {max} {edge}");
    assert!(min.x < edge - patch.radius / 2.0, "its western part: {min}");
    let whole = (discs.iter()).filter(|disc| disc.tiles.is_none()).count();
    assert!(whole > 0, "the trail's patches inside the Visible tiles stay whole");
}

/// A patch whose centre's tile is out of sight shows the part of it that lies on a Visible tile: there alone.
#[test]
fn a_patch_whose_centre_is_out_of_sight_shows_its_part_on_a_visible_tile() {
    let t = laying();
    let (patch, column) = across_an_edge(&t);
    let discs = sludge_discs(t.sim(), |tile| tile.x == column + 1, 1.0, 0);
    let disc = (discs.iter())
        .find(|disc| disc.center == Vec2::new(patch.centre.x, -patch.centre.y))
        .expect("its part east of its centre's tile");
    let tiles = disc.tiles.clone().expect("clipped");
    assert!(tiles.iter().all(|tile| tile.x == column + 1), "{tiles:?}");
    let edge = (column + 1) as f32 * sc_sim::SU_PER_GU;
    let (min, _) = bounds(&disc.shapes(0.0));
    assert!((min.x - edge).abs() < 1e-3, "from the edge on: {min} {edge}");
    assert!(
        sludge_discs(t.sim(), |_| false, 1.0, 0).is_empty(),
        "nothing over no Visible tile"
    );
}

/// Player 2's Shadebringer (1) lays a wall of smoke down x = 1000 from tick 2 (Cover on, a move from (872, 72), where
/// it spawns facing east, to (1000, 1100): a quarter turn on its 128 su circle to (1000, 200), facing south, then
/// straight on), off at tick `off`; player 1's Guard (2) west of the wall at (947, 300), its round edge clear of the
/// Shadebringer's way, and player 2's Guard (3) east of it at (1150, 300), each within the other's sight but for the
/// wall. Run to tick `until`.
fn walled(off: u32, until: u32) -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(64); 20].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .spawn(
            ObjectKind::Shadebringer,
            Some(P2),
            SpawnAt::Point(Vec2::new(872.0, 72.0)),
        )
        .spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(Vec2::new(947.0, 300.0)))
        .spawn(ObjectKind::Guard, Some(P2), SpawnAt::Point(Vec2::new(1150.0, 300.0)))
        .start();
    let units = vec![sc_sim::ObjectId(1)];
    let cover = |on| Command::Ability {
        units: units.clone(),
        ability: Ability::Cover { on },
    };
    t.at(2, P2, cover(true));
    t.order_at(
        2,
        P2,
        &units,
        OrderKind::Move(Target::Point(sc_sim::Vec2::new(1000.0, 1100.0))),
        false,
    );
    t.at(off, P2, cover(false));
    t.run_until(until);
    t
}

/// The smoke is a disc for each of its patches, as wide as it, over the Visible tiles only: none where the fog hides
/// them, the sludge's none (no sludge laid), and none once it has cleared.
#[test]
fn smoke_draws_over_visible_tiles_only_and_clears() {
    let t = walled(79, 119);
    let sim = t.sim();
    let patches: Vec<_> = sim.patches().iter().copied().collect();
    assert!(patches.len() > 5, "a wall: {patches:?}");
    assert!(patches.iter().all(|p| p.kind == PatchKind::Smoke));
    let all = smoke_discs(sim, |_| true);
    assert_eq!(all.len(), patches.len());
    assert!(
        all.iter()
            .zip(&patches)
            .all(|(d, p)| d.radius == p.radius && d.tiles.is_none())
    );
    assert_eq!(smoke_discs(sim, |_| false), [], "over fogged tiles");
    assert_eq!(sludge_discs(sim, |_| true, 1.0, 0), [], "no sludge");
    let sight = Sight::new(sim, P1, true);
    let own = smoke_discs(sim, |tile| sight.shows_field(tile));
    assert!(!own.is_empty(), "the owner sees the wall");

    let last = patches.iter().map(|p| p.until).max().unwrap();
    let mut t = t;
    t.run_until(last + 1);
    assert_eq!(t.sim().patches().count(PatchKind::Smoke), 0);
    assert_eq!(smoke_discs(t.sim(), |_| true), [], "cleared");
}

/// With a wall of smoke between a player's unit and an enemy, the tiles behind the wall are not Visible to that
/// player and the enemy there is not seen (so not drawn); before the wall it is seen.
#[test]
fn a_wall_of_smoke_fogs_the_tiles_behind_it() {
    let before = walled(79, 5);
    let enemy = |t: &TestSim| t.sim().object(sc_sim::ObjectId(3)).expect("the enemy").clone();
    let behind = TilePos::containing(Vec2::new(1150.0, 300.0));
    let sight = Sight::new(before.sim(), P1, true);
    assert_eq!(sight.tile(behind), VisibilityState::Visible, "in sight before the wall");
    assert!(sight.sees(&enemy(&before)));

    let t = walled(79, 119);
    let sight = Sight::new(t.sim(), P1, true);
    assert_ne!(sight.tile(behind), VisibilityState::Visible, "behind the wall");
    // An object is seen by any one of its tiles (`Sight::object`), so the Guard's footprint may still catch a lit
    // tile at the shadow's edge: its centre's tile is the one asserted.
    assert_ne!(
        sight.at(enemy(&t).pos),
        VisibilityState::Visible,
        "the enemy's centre is fogged"
    );
    let own = t.sim().object(sc_sim::ObjectId(2)).expect("own Guard").clone();
    assert!(sight.sees(&own), "own units still draw");
}

/// The Shadebringer inside its own smoke: its owner still sees it and the smoke.
#[test]
fn the_owner_still_sees_its_own_units_in_the_smoke() {
    let t = walled(79, 119);
    let sight = Sight::new(t.sim(), P2, true);
    let shade = t.sim().object(sc_sim::ObjectId(1)).expect("Shadebringer").clone();
    assert!(sight.sees(&shade));
    assert!(!smoke_discs(t.sim(), |tile| sight.shows_field(tile)).is_empty());
}

/// The wall between the two sides' Guards shows to both over the tiles under it that their sight meets, though
/// neither sees those tiles; the sludge's rule stays the Visible tiles.
#[test]
fn both_sides_see_the_smoke_where_their_sight_meets_it() {
    let t = walled(79, 119);
    // The piece of the wall level with the Guards.
    let piece = t
        .sim()
        .patches()
        .iter()
        .min_by_key(|p| (p.centre.y - 300.0).abs() as u32);
    let wall = TilePos::containing(piece.expect("a wall").centre);
    for player in [P1, P2] {
        let sight = Sight::new(t.sim(), player, true);
        assert!(!sight.shows_field(wall), "{player:?}: under the smoke");
        assert!(sight.shows_patch(PatchKind::Smoke, wall), "{player:?}");
        assert!(!sight.shows_patch(PatchKind::Sludge, wall), "{player:?}");
        let shown = smoke_discs(t.sim(), |tile| sight.shows_patch(PatchKind::Smoke, tile));
        let over_wall = |d: &Disc| d.tiles.as_ref().is_none_or(|tiles| tiles.contains(&wall));
        assert!(shown.iter().any(over_wall), "{player:?}: drawn over the wall");
        let fragments = smoke_discs(t.sim(), |tile| sight.shows_field(tile));
        assert!(!fragments.iter().any(over_wall), "{player:?}: not by the Visible tiles");
    }
}

/// The Shadebringer parked in its smoke at the trail's far end: its owner sees the haze round it, and player 1,
/// whose sight is far off, sees none of that smoke.
#[test]
fn the_smoke_shows_to_its_owner_round_its_parked_shadebringer_and_not_out_of_sight() {
    let t = walled(399, 299);
    let at = t.sim().object(sc_sim::ObjectId(1)).expect("Shadebringer").pos;
    assert!(at.y > 900.0, "parked at the far end: {at}");
    let tile = TilePos::containing(at);
    assert!(t.sim().patches().covers(PatchKind::Smoke, at), "in its smoke");
    let own = Sight::new(t.sim(), P2, true);
    assert!(!own.shows_field(tile));
    assert!(own.shows_patch(PatchKind::Smoke, tile));
    let enemy = Sight::new(t.sim(), P1, true);
    assert!(!enemy.shows_patch(PatchKind::Smoke, tile));
}

/// The smoke is a see-through pale haze unlike the Shroud's, over every ground unit and under the air units.
#[test]
fn smoke_is_a_pale_see_through_haze_between_the_ground_units_and_the_air() {
    let color = smoke_color(LOOK.smoke_alpha).to_srgba();
    assert!(color.alpha < 0.5, "{color:?}");
    assert!(
        color.red > 0.8 && color.green > 0.8 && color.blue > 0.8,
        "pale: {color:?}"
    );
    let [red, green, blue] = crate::shroud_view::CLOUD.map(|channel| f32::from(channel) / 255.0);
    assert!((color.red - red).abs() + (color.green - green).abs() + (color.blue - blue).abs() > 0.2);
    let far = 1024.0 * 64.0;
    assert!(crate::coords::DrawLayer::GroundUnits.z_at(far) < SMOKE_Z);
    assert!(SMOKE_Z < crate::coords::DrawLayer::Air.z_at(0.0));
}
