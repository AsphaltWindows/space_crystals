//! The Glider's flight (`super`; `systems/units.md > GliderMovement`): acceleration to MaxSpeed, the turn radius
//! r = v²/a, and idle circling.

use super::*;

#[test]
fn on_orders_it_speeds_up_by_its_acceleration_to_max_speed() {
    let mut t = quiet(flat(64, 20).spawn(SPARROW, Some(P1), point(300.0, 640.0)).start());
    t.run(20);
    assert!(near(speed(&t, 1), IDLE_SPEED, 1e-4), "{}", speed(&t, 1));
    order(&mut t, 21, P1, &[1], move_to(3800.0, 640.0));
    let mut speeds = Vec::new();
    for _ in 0..60 {
        t.step();
        speeds.push(speed(&t, 1));
    }
    for (n, speed) in speeds.iter().enumerate() {
        let want = (IDLE_SPEED + per_sec2(128.0) * (n + 1) as f32).min(MAX_SPEED);
        assert!(near(*speed, want, 1e-3), "tick {}: {speed}, not {want}", 21 + n);
    }
}

#[test]
fn its_full_speed_turn_has_a_radius_of_200_su() {
    let mut t = quiet(flat(80, 40).spawn(SPARROW, Some(P1), point(300.0, 1000.0)).start());
    order(&mut t, 1, P1, &[1], move_to(5000.0, 1000.0));
    t.run(120);
    assert!(near(speed(&t, 1), MAX_SPEED, 1e-3));
    let y = t.pos(1).y;
    // Far behind it, and a hair to the south, so that it turns clockwise on screen.
    let tick = t.sim().tick() + 1;
    order(&mut t, tick, P1, &[1], move_to(20.0, y + 1.0));
    let mut widest: f32 = 0.0;
    for _ in 0..160 {
        t.step();
        assert!(near(speed(&t, 1), MAX_SPEED, 1e-3), "{}", speed(&t, 1));
        widest = widest.max(t.pos(1).y - y);
    }
    assert!(near(widest / 2.0, 200.0, 2.0), "{widest}");
}

#[test]
fn idle_it_circles_where_it_came_into_the_game() {
    let at = Vec2::new(640.0, 640.0);
    let mut t = quiet(flat(20, 20).spawn(SPARROW, Some(P1), SpawnAt::Point(at)).start());
    t.run(secs(20.0));
    for _ in 0..secs(10.0) {
        t.step();
        assert!(
            near(t.pos(1).distance(at), IDLE_RADIUS, 1.0),
            "{}",
            t.pos(1).distance(at)
        );
        assert!(near(speed(&t, 1), IDLE_SPEED, 1e-3));
    }
    assert_eq!(t.mover(1).orbit, Some(at));
}
