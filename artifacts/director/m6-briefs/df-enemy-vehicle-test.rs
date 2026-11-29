/// An enemy vehicle driven across the site while the Prospector deploys goes around it, and the Outpost stands on
/// schedule (`systems/mechanics/modes.md > Archetype: Deploy (an order)`).
#[test]
fn an_enemy_vehicle_driven_across_the_deploying_site_goes_around_it() {
    let driver = SpawnAt::Point(Vec2::new(5.0 * SU_PER_GU, 5.5 * SU_PER_GU));
    let mut t = game(&[(ObjectKind::Twister, P2, driver)]);
    order(&mut t, &[UNIT], DEPLOY, false);
    assert!(until_deploying(&mut t));
    let across = Vec2::new(18.0 * SU_PER_GU, 5.5 * SU_PER_GU);
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P2, &[ObjectId(2)], OrderKind::Move(Target::Point(across)), false);
    let half = ObjectKind::Twister.def().half_extents().unwrap();
    let mut ticks = 0;
    for _ in 0..600 {
        assert!(!box_overlaps_rect(t.pos(2), half, site_rect()), "around the site");
        if kind(&t) == ObjectKind::Prospector {
            ticks += 1;
        }
        t.step();
    }
    assert_eq!(ticks, FRAMES, "on schedule");
    assert!(t.pos(2).distance(across) < SU_PER_GU, "it got across");
}

