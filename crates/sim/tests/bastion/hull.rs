//! Its tracked hull: it crushes, its armour is directional, its size needs two-tile gaps and its movement is quick
//! (`factions/cults/units/bastion.md > UnitBase`, `> Placeholder stats`).

use sc_sim::Target;

use super::*;

/// It crushes an enemy infantryman it drives over.
#[test]
fn it_crushes_enemy_infantry_it_drives_over() {
    let mut t = base()
        .spawn(MILITANT, Some(P2), SpawnAt::Point(START + Vec2::new(300.0, 0.0)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P2, &[id(2)], OrderKind::Hold, false);
    t.order_at(
        1,
        P1,
        &[B1],
        OrderKind::Move(Target::Point(START + Vec2::new(600.0, 0.0))),
        false,
    );
    step_to(&mut t, 300, "crushed", |t| {
        (t.events().iter())
            .any(|(_, e)| matches!(e, SimEvent::Crushed { id: dead, crusher, .. } if *dead == id(2) && *crusher == B1))
    });
}

/// The damage of one Gunner's shot at an idle Bastion, from `from` (east is its front, west its rear).
fn shot_from(from: Vec2) -> f32 {
    let mut t = base().spawn(GUNNER, Some(P2), SpawnAt::Point(START + from)).start();
    t.without_auto_targeting();
    t.order_at(1, P2, &[id(2)], OrderKind::Attack(B1), false);
    step_to(&mut t, 200, "hit", |t| !hits_on(t, B1).is_empty());
    hits_on(&t, B1)[0].2
}

/// A hit on its front does less than one on its rear, by the combat rule's multipliers over its armour.
#[test]
fn hits_on_its_front_do_less_than_hits_on_its_rear() {
    let front = shot_from(Vec2::new(3.0 * GU, 0.0));
    let rear = shot_from(Vec2::new(-3.0 * GU, 0.0));
    let tuning = &sc_sim::tuning::combat::BUILTIN;
    assert!(front < rear, "front {front}, rear {rear}");
    assert_eq!(front, 14.0 * tuning.directional_front);
    assert_eq!(rear, 14.0 * tuning.directional_rear);
}

/// It has no armour: a Peacekeeper's 8-damage shot at its side (where the directional rule changes nothing) does 8.
#[test]
fn it_shows_750_hp_and_an_8_damage_shot_does_the_full_8() {
    let mut t = cults(60, 22)
        .spawn(BASTION, Some(P1), SpawnAt::Point(START))
        .spawn(
            ObjectKind::Peacekeeper,
            Some(P2),
            SpawnAt::Point(START + Vec2::new(0.0, 3.0 * GU)),
        )
        .start();
    t.without_auto_targeting();
    assert_eq!(t.sim().object(B1).and_then(|o| o.hp), Some(750.0));
    t.order_at(1, P2, &[id(2)], OrderKind::Attack(B1), false);
    step_to(&mut t, 200, "hit", |t| !hits_on(t, B1).is_empty());
    assert_eq!(hits_on(&t, B1)[0].2, 8.0);
}

/// A map 40 tiles wide and 22 high with a wall of Mountain at tile column 20, open on `gap` rows.
fn walled(gap: std::ops::Range<usize>) -> String {
    (0..22)
        .map(|y| {
            (0..40)
                .map(|x| if x == 20 && !gap.contains(&y) { 'M' } else { '.' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The farthest east it gets in 900 ticks sent through a wall's gap `rows` tiles high, centred on its row.
fn through(rows: std::ops::Range<usize>) -> f32 {
    let mut t = ScenarioBuilder::new(&walled(rows))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(BASTION, Some(P1), SpawnAt::Point(Vec2::new(800.0, 704.0)))
        .start();
    t.without_auto_targeting();
    t.order_at(
        1,
        P1,
        &[B1],
        OrderKind::Move(Target::Point(Vec2::new(2300.0, 704.0))),
        false,
    );
    let mut farthest = 0.0f32;
    for _ in 0..900 {
        t.step();
        farthest = farthest.max(t.pos(1).x);
    }
    farthest
}

/// It needs two-tile gaps (`systems/units.md > Silhouette`): through a gap of two tiles it drives to its goal, and a
/// gap of one tile stops it at the wall.
#[test]
fn it_cant_pass_a_one_tile_gap() {
    assert!(through(10..12) > 2200.0, "a two-tile gap");
    assert!(through(11..12) < 20.0 * GU, "a one-tile gap");
}

/// Its speed in su a second, from the mover's per-tick velocity.
fn speed(t: &TestSim) -> f32 {
    t.mover(1).velocity.length() * 32.0
}

/// It reaches 160 su/s in about 1.5 s, stops in about 0.5 s, and reverses at up to 160 su/s.
#[test]
fn it_reaches_its_top_speed_in_a_second_and_a_half_and_stops_in_half_a_second() {
    let mut t = cults(60, 22).spawn(BASTION, Some(P1), SpawnAt::Point(START)).start();
    t.without_auto_targeting();
    t.order_at(
        1,
        P1,
        &[B1],
        OrderKind::Move(Target::Point(START + Vec2::new(2800.0, 0.0))),
        false,
    );
    let mut ticks = 0;
    while speed(&t) < 159.9 {
        t.step();
        ticks += 1;
        assert!(ticks < 120, "never reaches its top speed: {}", speed(&t));
    }
    assert!((46..=50).contains(&ticks), "1.5 s: {ticks} ticks");
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P1, &[B1], OrderKind::Stop, false);
    t.step();
    let mut stop = 1;
    while speed(&t) > 0.0 {
        t.step();
        stop += 1;
        assert!(stop < 60, "never stops: {}", speed(&t));
    }
    assert!((14..=18).contains(&stop), "0.5 s: {stop} ticks");
}

#[test]
fn it_reverses_at_up_to_its_top_speed() {
    let mut t = cults(60, 22)
        .spawn(BASTION, Some(P1), SpawnAt::Point(START + Vec2::new(1600.0, 0.0)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[B1], OrderKind::Reverse(START + Vec2::new(300.0, 0.0)), false);
    let mut top = 0.0f32;
    for _ in 0..400 {
        t.step();
        top = top.max(speed(&t));
    }
    assert!((159.0..=160.5).contains(&top), "{top} su/s");
}
