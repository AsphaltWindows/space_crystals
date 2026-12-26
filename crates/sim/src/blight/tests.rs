//! The blight's rules on objects taken out of a game: a patch's cells, the pickup and the poisoning. A Blight missile's
//! landing and the step, in a whole game, are `tests/`'s.

use super::*;
use crate::defs::ObjectKind;
use crate::ids::{ObjectId, PlayerId};

/// The Hand of Heaven's Blight (`defs/cults/units/hand_of_heaven.rs`): a patch of 96 su for 384 ticks, poisoning 3 HP
/// every 24 ticks.
const DEF: BlightDef = BlightDef {
    radius: 1.5,
    lifetime: 384,
    pulse: PULSE,
};
const PULSE: PoisonPulse = PoisonPulse { damage: 3.0, every: 24 };
/// The patch's radius, su (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`).
const RADIUS: f32 = 96.0;
const AT: Vec2 = Vec2::new(640.0, 640.0);

fn militant(pos: Vec2) -> Object {
    Object::new(ObjectId(1), ObjectKind::Militant, Some(PlayerId(1)), pos)
}

/// A patch holds exactly the cells whose centres lie in its circle, off-grid landing points included.
#[test]
fn a_patch_holds_the_cells_whose_centres_lie_in_its_circle() {
    for at in [AT, AT + Vec2::new(3.0, 5.5), Vec2::new(101.25, 77.0)] {
        let patch = Patch::lay(at, 0, &DEF);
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
            let mut patch = Patch::lay(AT, 0, &DEF);
            let inside = |row: i32, col: i32| {
                let centre = ((pos / CELL).floor() + Vec2::new(col as f32, row as f32) + 0.5) * CELL;
                centre.distance(pos) < 13.5
            };
            let expected = (-3..=3).flat_map(|row| (-3..=3).map(move |col| (row, col)));
            let expected = expected.filter(|&(row, col)| inside(row, col)).count() as u32;
            assert_eq!(patch.pick_up(&Shape::of(&militant(pos))), expected, "standing at {pos}");
        }
    }
    let count = |pos: Vec2| Patch::lay(AT, 0, &DEF).pick_up(&Shape::of(&militant(pos)));
    assert_eq!((count(AT), count(AT + Vec2::splat(CELL / 2.0))), (12, 9));
}

/// A pickup cleans its cells, so a second one there gets nothing, and gives cells x remaining / 64 of blight time.
#[test]
fn a_pickup_cleans_its_cells_and_gives_their_share_of_the_remaining_lifetime() {
    let mut blights = Blights {
        patches: vec![Patch::lay(AT, 0, &DEF)],
    };
    let before = blights.patches[0].count();
    let mut first = militant(AT);
    // 2 seconds after the landing: 320 ticks remain, and the 12 cells of a Militant on a cells' corner give 12 x 320 /
    // 64 = 60 ticks.
    assert!(blights.pick_up(&mut first, 64));
    let timer = first.blight.expect("poisoned");
    assert_eq!(timer.left, 12 * 320);
    assert_eq!(timer.ticks(), 60.0);
    assert_eq!((timer.run, timer.pulse), (0, PULSE));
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
        patches: vec![Patch::lay(AT, 0, &DEF)],
    };
    let mut o = militant(AT);
    assert!(blights.pick_up(&mut o, 0));
    o.pos += Vec2::new(24.0, 0.0);
    assert!(blights.pick_up(&mut o, 32));
    assert_eq!(o.blight.map(|t| t.left), Some(12 * 384 + 10 * 352));
}

/// Two patches laid over the same ground, 100 ticks apart.
fn two_layers() -> Blights {
    Blights {
        patches: vec![
            Patch::lay(AT, 0, &DEF),
            Patch::lay(AT + Vec2::new(16.0, 0.0), 100, &DEF),
        ],
    }
}

/// `systems/mechanics/blight.md > The patch`: where layers overlap, a pickup takes from every one, each giving its own
/// remaining lifetime: a Militant on a cells' corner inside both, 200 ticks after the first landing, picks up its 12
/// cells of each, 12 x 184 / 64 + 12 x 284 / 64 = 87.75 ticks.
#[test]
fn a_pickup_sums_every_layer_under_the_shape() {
    let mut blights = two_layers();
    let mut o = militant(AT);
    assert!(blights.pick_up(&mut o, 200));
    assert_eq!(o.blight.map(|t| t.left), Some(12 * 184 + 12 * 284));
    assert_eq!(o.blight.map(|t| t.ticks()), Some(87.75));
}

/// `systems/mechanics/blight.md > The patch`: a pickup cleans every layer under the shape, so a second object there
/// gets nothing from any, and both layers keep the rest of their cells.
#[test]
fn a_pickup_cleans_every_layer_under_the_shape() {
    let mut blights = two_layers();
    let before: Vec<u32> = blights.patches.iter().map(Patch::count).collect();
    assert!(blights.pick_up(&mut militant(AT), 200));
    let after: Vec<u32> = blights.patches.iter().map(Patch::count).collect();
    assert_eq!(after, vec![before[0] - 12, before[1] - 12]);
    let mut second = militant(AT);
    assert!(!blights.pick_up(&mut second, 201));
    assert_eq!(second.blight, None);
}

/// `systems/mechanics/blight.md > The patch`: each layer expires on its own lifetime, whatever lies over it and
/// whatever of it is picked up: the first at 384 ticks, the second, laid 100 ticks later, at 484.
#[test]
fn each_layer_expires_on_its_own_lifetime() {
    let mut blights = two_layers();
    blights.pick_up(&mut militant(AT), 200);
    let laid = |b: &Blights| b.patches.iter().map(|p| (p.laid, p.expires)).collect::<Vec<_>>();
    blights.expire(383);
    assert_eq!(laid(&blights), vec![(0, 384), (100, 484)]);
    blights.expire(384);
    assert_eq!(laid(&blights), vec![(100, 484)]);
    blights.expire(483);
    assert_eq!(laid(&blights), vec![(100, 484)]);
    blights.expire(484);
    assert!(blights.is_empty());
}

/// Runs `o`'s poisoning `n` ticks: the HP it lost in each, in order.
fn losses(o: &mut Object, n: u32) -> Vec<f32> {
    (0..n)
        .map(|_| {
            let hp = o.hp.expect("hp");
            assert!(!poison(o), "died");
            hp - o.hp.expect("hp")
        })
        .collect()
}

/// The ticks, counted from 1, in which `lost` has a loss, with it.
fn pulses(lost: &[f32]) -> Vec<(usize, f32)> {
    (lost.iter().enumerate())
        .filter(|&(_, &hp)| hp != 0.0)
        .map(|(i, &hp)| (i + 1, hp))
        .collect()
}

/// `systems/mechanics/blight.md > Poisoned`, its Ticks: 3 HP at the 24th, 48th and 72nd tick of a timer's run, counted
/// from its start, and nothing between; a timer of 72 ticks ends on its last pulse, with nothing over.
#[test]
fn poison_takes_3_hp_every_24_ticks_from_the_timers_start() {
    let mut o = militant(AT);
    let hp = o.hp.expect("hp");
    Poisoned::add(&mut o.blight, 72 * PARTS, PULSE);
    let lost = losses(&mut o, 80);
    assert_eq!(pulses(&lost), vec![(24, 3.0), (48, 3.0), (72, 3.0)]);
    assert_eq!(o.hp, Some(hp - 9.0));
    assert_eq!(o.blight, None);
}

/// `systems/mechanics/blight.md > Poisoned`, its Ticks: a timer that runs out between pulses ends on the share of a
/// pulse it ran since the last: 30.5 ticks give 3 HP at the 24th and 6.5 / 24 of 3, 0.8125 HP, at the 31st, which
/// runs half a tick. In all 4 HP a second for the 30.5 / 32 s it carried.
#[test]
fn a_timer_ending_between_pulses_ends_on_its_share_of_one() {
    let mut o = militant(AT);
    let hp = o.hp.expect("hp");
    Poisoned::add(&mut o.blight, 30 * PARTS + PARTS / 2, PULSE);
    let lost = losses(&mut o, 40);
    assert_eq!(pulses(&lost), vec![(24, 3.0), (31, 0.8125)]);
    assert_eq!(o.blight, None);
    assert_eq!(o.hp, Some(hp - 4.0 * 30.5 / 32.0));
}

/// `systems/mechanics/blight.md > Poisoned`, its Ticks: Blight picked up while the timer runs only lengthens it, its
/// pulses keeping their count; a timer refilled after it ran out counts afresh from the refill.
#[test]
fn a_running_timer_keeps_its_count_and_a_refilled_one_starts_afresh() {
    let mut o = militant(AT);
    Poisoned::add(&mut o.blight, 10 * PARTS, PULSE);
    let mut lost = losses(&mut o, 5);
    Poisoned::add(&mut o.blight, 25 * PARTS, PULSE);
    lost.extend(losses(&mut o, 30));
    // 35 ticks in all: a pulse at the 24th from the start, and 11 / 24 of one as it runs out at the 35th.
    assert_eq!(pulses(&lost), vec![(24, 3.0), (35, 3.0 * 11.0 / 24.0)]);
    assert_eq!(o.blight, None);
    Poisoned::add(&mut o.blight, 30 * PARTS, PULSE);
    assert_eq!(o.blight.map(|t| t.run), Some(0));
    let lost = losses(&mut o, 30);
    assert_eq!(pulses(&lost), vec![(24, 3.0), (30, 0.75)]);
}

/// `systems/mechanics/blight.md > Poisoned`: the pulses go straight to HP, armour and Shields untouched: a Shield
/// Battery, of PointArmor 1 and with its Shields up, loses each whole 3 HP from its HP, its Shields as they were.
#[test]
fn the_pulses_pass_armour_and_shields() {
    let mut o = Object::new(ObjectId(1), ObjectKind::ShieldBattery, Some(PlayerId(1)), AT);
    assert!(o.def().armor.point > 0.0);
    let (hp, shields) = (o.hp.expect("hp"), o.shields);
    assert!(shields.is_some_and(|s| s > 0.0), "its Shields up: {shields:?}");
    Poisoned::add(&mut o.blight, 48 * PARTS, PULSE);
    let lost = losses(&mut o, 48);
    assert_eq!(pulses(&lost), vec![(24, 3.0), (48, 3.0)]);
    assert_eq!((o.hp, o.shields), (Some(hp - 6.0), shields));
}

/// Stasis pauses the timer and the damage, the pulses' count with them: 20 ticks run, 30 held, and the pulse falls on
/// the 4th tick after the stasis.
#[test]
fn stasis_pauses_the_timer_and_the_damage() {
    let mut o = militant(AT);
    let hp = o.hp;
    Poisoned::add(&mut o.blight, 40 * PARTS, PULSE);
    losses(&mut o, 20);
    o.stasis = Some(100);
    for _ in 0..30 {
        assert!(!poison(&mut o));
    }
    assert_eq!(o.hp, hp);
    assert_eq!(o.blight.map(|t| (t.left, t.run)), Some((20 * PARTS, 20 * PARTS)));
    o.stasis = None;
    let lost = losses(&mut o, 4);
    assert_eq!(pulses(&lost), vec![(4, 3.0)]);
    assert_eq!(o.blight.map(|t| t.left), Some(16 * PARTS));
}
