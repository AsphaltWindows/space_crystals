use super::*;
use crate::defs::{Effect, ObjectKind};
use crate::hash::{StateHash, StateHasher};
use crate::ids::{ObjectId, PlayerId};
use crate::map::Map;
use crate::patches::Patches;
use crate::units::TilePos;
use crate::vision::{VisibilityState, Vision, load};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn engineer(id: u32, owner: Option<PlayerId>) -> Object {
    let at = TilePos::new(10, 10).center();
    Object {
        tunnel: crate::tunnel::fresh(ObjectKind::FieldEngineer),
        ..Object::new(ObjectId(id), ObjectKind::FieldEngineer, owner, at)
    }
}

/// `player`'s research adding 2 grid units to the SightRange of `kinds` (`crate::tech_effects`), a test value.
fn sight(player: PlayerId, kinds: &'static [ObjectKind]) -> TechEffects {
    TechEffects::from_effects([(player, Effect::Sight { kinds, gu: 2.0 })])
}

/// How far east of its tile a Field Engineer (SightRange 5, `factions/gdo/units/field_engineer.md`) at (10, 10)
/// gives `player` sight, in a vision updated once with `effects`.
fn seen_east(player: PlayerId, owner: Option<PlayerId>, effects: &TechEffects) -> i32 {
    let map = Map::new(20, 20);
    let mut vision = Vision::new(&map, [P1, P2]);
    vision.update(&map, [&engineer(1, owner)], 0, effects);
    (10..20)
        .take_while(|&x| vision.state(player, TilePos::new(x, 10)) == VisibilityState::Visible)
        .count() as i32
        - 1
}

/// A tile whose sight point lies on the boundary is seen (`core/vision.md`): from
/// the centre of tile (0, 0), at 5 grid units, the tiles (5, 0) and (3, 4) are, and (5, 1) is not; 6 grid units
/// over lower ground from level 1, 4 up to higher, 5 for an air unit's eye over any.
#[test]
fn a_tile_on_the_boundary_is_seen() {
    let at = TilePos::new(0, 0).center();
    let sees = |elevation, tile, level| sees_tile(1.0, at, 5.0, elevation, tile, level);
    let ground = Elevation::Level(1);
    assert!(sees(ground, (5, 0), 1) && sees(ground, (3, 4), 1));
    assert!(!sees(ground, (5, 1), 1));
    assert!(
        sees(ground, (6, 0), 0) && !sees(ground, (6, 1), 0),
        "6 over lower ground"
    );
    assert!(
        sees(ground, (4, 0), 2) && !sees(ground, (5, 0), 2),
        "4 up to higher ground"
    );
    assert!(sees(Elevation::Exempt, (5, 0), 0) && !sees(Elevation::Exempt, (6, 0), 0));
}

/// Research adds its grid units to the SightRange of the kinds it lists
/// (`factions/gdo/structures/career_campus.md > Improved Communications`): a Field Engineer sees 5 tiles east, 7 with 2
/// GU for its kind, 5 when only another kind is listed.
#[test]
fn a_listed_kind_sees_farther() {
    assert_eq!(seen_east(P1, Some(P1), &TechEffects::NONE), 5);
    assert_eq!(seen_east(P1, Some(P1), &sight(P1, &[ObjectKind::FieldEngineer])), 7);
    assert_eq!(seen_east(P1, Some(P1), &sight(P1, &[ObjectKind::Guard])), 5);
}

/// Research is its own player's (`core/tech_and_research.md > Research > Shared Rules`): another player's
/// Field Engineer sees as far as without it, and a neutral one's SightRange is unchanged.
#[test]
fn another_player_s_or_a_neutral_unit_s_sight_is_unchanged() {
    let effects = sight(P1, &[ObjectKind::FieldEngineer]);
    assert_eq!(seen_east(P2, Some(P2), &effects), 5);
    let neutral = engineer(1, None);
    assert_eq!(range(&neutral, &effects), range(&neutral, &TechEffects::NONE));
}

/// A technology that completes applies at once (`core/tech_and_research.md > Research > Shared Rules`): the next
/// update with its effect grows the eye of a unit already seeing.
#[test]
fn an_existing_eye_grows_at_once() {
    let map = Map::new(20, 20);
    let mut vision = Vision::new(&map, [P1]);
    let unit = engineer(1, Some(P1));
    let far = TilePos::new(17, 10);
    vision.update(&map, [&unit], 0, &TechEffects::NONE);
    assert_eq!(vision.state(P1, far), VisibilityState::Unexplored);
    vision.update(&map, [&unit], 1, &sight(P1, &[ObjectKind::FieldEngineer]));
    assert_eq!(vision.state(P1, far), VisibilityState::Visible);
}

/// A loaded save's eyes see as far as the running game's, with the players' research (`vision::load`): loaded with
/// the effects, the vision has the running one's state hash and every tile's state; loaded without, it sees fewer
/// tiles.
#[test]
fn a_load_with_the_effects_sees_as_the_running_vision() {
    let map = Map::new(20, 20);
    let effects = sight(P1, &[ObjectKind::FieldEngineer]);
    let unit = engineer(1, Some(P1));
    let mut vision = Vision::new(&map, [P1]);
    vision.update(&map, [&unit], 0, &effects);
    let loaded = |effects: &TechEffects| {
        load(
            &map,
            &[P1],
            vision.saved(),
            0,
            [&unit],
            &Patches::default(),
            effects,
            false,
        )
        .unwrap()
    };
    let hash = |vision: &Vision| {
        let mut h = StateHasher::new();
        vision.hash(&mut h);
        h.finish()
    };
    let states = |vision: &Vision| vision.player(P1).unwrap().states().collect::<Vec<_>>();
    let visible = |vision: &Vision| {
        states(vision)
            .into_iter()
            .filter(|&s| s == VisibilityState::Visible)
            .count()
    };
    let with = loaded(&effects);
    assert_eq!(hash(&with), hash(&vision));
    assert_eq!(states(&with), states(&vision));
    let without = loaded(&TechEffects::NONE);
    assert!(
        visible(&without) < visible(&vision),
        "a load without the effects sees less"
    );
}
