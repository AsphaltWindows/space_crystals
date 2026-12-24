//! The blight's rules on objects taken out of a game: a patch's cells, the pickup and the poisoning. A Blight missile's
//! landing and the step, in a whole game, are `tests/`'s.

use super::*;
use crate::defs::ObjectKind;
use crate::ids::{ObjectId, PlayerId};
use crate::units::TICKS_PER_SECOND;

/// The Hand of Heaven's Blight (`defs/cults/units/hand_of_heaven.rs`).
const DEF: BlightDef = BlightDef {
    lifetime: 192,
    damage_per_second: 3.0,
};
/// The missile's AoERadius, su (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`).
const RADIUS: f32 = 96.0;
const AT: Vec2 = Vec2::new(640.0, 640.0);

fn militant(pos: Vec2) -> Object {
    Object::new(ObjectId(1), ObjectKind::Militant, Some(PlayerId(1)), pos)
}

/// A patch holds exactly the cells whose centres lie in its circle, off-grid landing points included.
#[test]
fn a_patch_holds_the_cells_whose_centres_lie_in_its_circle() {
    for at in [AT, AT + Vec2::new(3.0, 5.5), Vec2::new(101.25, 77.0)] {
        let patch = Patch::lay(at, RADIUS, 0, &DEF);
        let cells: Vec<Vec2> = patch.cells().collect();
        assert!(
            cells.iter().all(|c| c.distance(at) <= RADIUS),
            "a cell outside the circle round {at}"
        );
        let mut expected = 0;
        for row in -20..20 {
            for col in -20..20 {
                let centre = ((at / CELL).floor() + Vec2::new(col as f32, row as f32) + 0.5) * CELL;
                if centre.distance_squared(at) <= RADIUS * RADIUS {
                    expected += 1;
                    assert!(cells.contains(&centre), "{centre} missing round {at}");
                }
            }
        }
        assert_eq!(patch.count(), expected);
        assert_eq!(cells.len() as u32, expected);
    }
}

/// A Militant's round Silhouette, 27 su across, covers the cells whose centres lie inside its circle wherever it stands
/// inside a patch: 12 standing on a cells' corner (the centres 5.7 and 12.6 su from it), 9 on a cell's centre.
#[test]
fn a_militant_covers_the_cells_whose_centres_lie_in_its_circle_wherever_it_stands() {
    for x in 0..16 {
        for y in 0..16 {
            let pos = AT + Vec2::new(x as f32 * 0.5, y as f32 * 0.75);
            let mut patch = Patch::lay(AT, RADIUS, 0, &DEF);
            let inside = |row: i32, col: i32| {
                let centre = ((pos / CELL).floor() + Vec2::new(col as f32, row as f32) + 0.5) * CELL;
                centre.distance(pos) < 13.5
            };
            let expected = (-3..=3).flat_map(|row| (-3..=3).map(move |col| (row, col)));
            let expected = expected.filter(|&(row, col)| inside(row, col)).count() as u32;
            assert_eq!(patch.pick_up(&Shape::of(&militant(pos))), expected, "standing at {pos}");
        }
    }
    let count = |pos: Vec2| Patch::lay(AT, RADIUS, 0, &DEF).pick_up(&Shape::of(&militant(pos)));
    assert_eq!((count(AT), count(AT + Vec2::splat(CELL / 2.0))), (12, 9));
}

/// A pickup cleans its cells, so a second one there gets nothing, and gives cells x remaining / 64 of blight time.
#[test]
fn a_pickup_cleans_its_cells_and_gives_their_share_of_the_remaining_lifetime() {
    let mut blights = Blights {
        patches: vec![Patch::lay(AT, RADIUS, 0, &DEF)],
    };
    let before = blights.patches[0].count();
    let mut first = militant(AT);
    // 4 seconds after the landing: 128 ticks remain, and the 12 cells of a Militant on a cells' corner give 12 x 128 /
    // 64 = 24 ticks.
    assert!(blights.pick_up(&mut first, 64));
    let timer = first.blight.expect("poisoned");
    assert_eq!(timer.left, 12 * 128);
    assert_eq!(timer.ticks(), 24.0);
    assert_eq!(timer.damage_per_second, 3.0);
    assert_eq!(blights.patches[0].count(), before - 12);
    let mut second = militant(AT);
    assert!(!blights.pick_up(&mut second, 65));
    assert_eq!(second.blight, None);
}

/// Two pickups add to one timer: a Militant's 12 cells on a cells' corner, then 24 su east the 12 of its circle there
/// less the 2 it cleaned already (their centres 12 su east of its first stand and 4 su off its line).
#[test]
fn two_pickups_add_up() {
    let mut blights = Blights {
        patches: vec![Patch::lay(AT, RADIUS, 0, &DEF)],
    };
    let mut o = militant(AT);
    assert!(blights.pick_up(&mut o, 0));
    o.pos += Vec2::new(24.0, 0.0);
    assert!(blights.pick_up(&mut o, 32));
    assert_eq!(o.blight.map(|t| t.left), Some(12 * 192 + 10 * 160));
}

/// The poisoned lose 3 HP a second straight from their HP, past their Shields and armour, until the timer runs out.
#[test]
fn poison_takes_three_hp_a_second_straight_to_hp() {
    let mut o = militant(AT);
    o.shields = Some(50.0);
    let hp = o.hp.expect("hp");
    Poisoned::add(&mut o.blight, TICKS_PER_SECOND * PARTS, 3.0);
    for _ in 0..TICKS_PER_SECOND {
        assert!(!poison(&mut o));
    }
    assert!((o.hp.expect("hp") - (hp - 3.0)).abs() < 1e-4, "{:?}", o.hp);
    assert_eq!(o.shields, Some(50.0));
    assert_eq!(o.blight, None);
    assert!(!poison(&mut o));
    assert!((o.hp.expect("hp") - (hp - 3.0)).abs() < 1e-4);
}

/// Stasis pauses the timer and the damage.
#[test]
fn stasis_pauses_the_timer_and_the_damage() {
    let mut o = militant(AT);
    let hp = o.hp;
    Poisoned::add(&mut o.blight, 10 * PARTS, 3.0);
    o.stasis = Some(100);
    for _ in 0..20 {
        assert!(!poison(&mut o));
    }
    assert_eq!(o.hp, hp);
    assert_eq!(o.blight.map(|t| t.left), Some(10 * PARTS));
    o.stasis = None;
    poison(&mut o);
    assert_eq!(o.blight.map(|t| t.left), Some(9 * PARTS));
}
