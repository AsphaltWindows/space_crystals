//! The pop-up's cycle (`factions/syndicate/structures/laser_turret.md`, its placeholder stats and `> Pop-up turret`).

use super::*;

/// A turret that a game starts with inside its owner's Tunnel Area is lowered from its first tick (it has no upright
/// form): with nothing to shoot at it stays underground, and never fires.
#[test]
fn it_is_underground_from_the_start_and_stays_there_with_no_target() {
    let mut t = with_turret().start();
    assert_eq!(popup(&t, POPUP), Some(PopUp::LOWERED), "as the game starts");
    assert!(t.sim().is_active_turret(object(&t, POPUP)), "inside its Tunnel's area");
    t.run(200);
    assert_eq!(popup(&t, POPUP), Some(PopUp::LOWERED));
    assert_eq!(shots(&t, POPUP), Vec::<Tick>::new());
}

/// It rises 16 ticks after an enemy enters range 5, and fires. It retracts 64 ticks after its last target, over 16 ticks,
/// firing at nothing meanwhile.
///
/// Player 2's Guard appears 4 grid units from the lowered turret in tick 2 (`g`). The turret, which sees 6 grid units
/// while lowered, picks it in that tick and starts to rise, facing it; it is raised at the end of `g + 16`, aims in the
/// eight ticks from `g + 17` and fires in `g + 26`, then every 48 ticks. The Guard (120 HP) dies of its sixth shot (24 −
/// 1 each), in `g + 266`: the turret's last tick with a target was the one before. It starts to retract 64 ticks later
/// and is down after 16 more, `g + 345`, having fired at nothing since.
#[test]
fn it_rises_in_16_ticks_at_an_enemy_in_range_fires_and_retracts_64_ticks_after_its_last_target() {
    let mut t = lowered(with_turret());
    // Due south of it, 4 grid units from its tile, edge to edge.
    let radius = sc_sim::defs::HEAVY_INFANTRY_DIAMETER / 2.0;
    next_debug(&mut t, spawn(GUARD, P2, CENTRE + Vec2::new(0.0, 32.0 + 256.0 + radius)));
    let (g, guard) = (t.sim().tick(), newest(&t));
    assert_eq!(g, 2);
    assert_eq!(
        popup(&t, POPUP),
        Some(PopUp::Rising(frames(0, 16))),
        "it starts at once"
    );
    let south = std::f32::consts::FRAC_PI_2;
    assert!(
        (object(&t, POPUP).facing - south).abs() < 1e-6,
        "facing its target from the first frame"
    );
    next(&mut t, P2, order(guard, OrderKind::Hold));
    for frame in 1..16 {
        assert_eq!(
            popup(&t, POPUP),
            Some(PopUp::Rising(frames(frame, 16))),
            "tick {}",
            g + frame
        );
        t.step();
    }
    assert_eq!(t.sim().tick(), g + 16);
    assert_eq!(popup(&t, POPUP), Some(PopUp::Raised { idle: frames(0, 64) }));
    assert_eq!(shots(&t, POPUP), Vec::<Tick>::new(), "it can't fire while rising");
    t.run_until(g + 25);
    assert_eq!(shots(&t, POPUP), Vec::<Tick>::new(), "Aim 8");
    t.step();
    assert_eq!(shots(&t, POPUP), [g + 26]);
    let dies = g + 26 + 5 * 48;
    t.run_until(dies - 1);
    assert!(t.sim().object(guard).is_some());
    t.step();
    assert!(t.sim().object(guard).is_none(), "six shots kill a Guard");
    let fired = [g + 26, g + 74, g + 122, g + 170, g + 218, dies];
    assert_eq!(shots(&t, POPUP), fired);
    // The last tick it had a target at the end of was `dies - 1`: 64 idle ticks, the first of them `dies`.
    t.run_until(dies + 62);
    assert_eq!(popup(&t, POPUP), Some(PopUp::Raised { idle: frames(63, 64) }));
    t.step();
    assert_eq!(popup(&t, POPUP), Some(PopUp::Retracting(frames(0, 16))));
    t.run_until(dies + 78);
    assert_eq!(popup(&t, POPUP), Some(PopUp::Retracting(frames(15, 16))));
    t.step();
    assert_eq!(t.sim().tick(), dies - 1 + 80);
    assert_eq!(popup(&t, POPUP), Some(PopUp::LOWERED));
    assert_eq!(shots(&t, POPUP), fired, "it fired at nothing meanwhile");
}

/// A new target during the retraction (`factions/syndicate/structures/laser_turret.md > Pop-up turret`). Player 2's
/// first Guard brings the turret up and is taken off the map (a debug removal) before it fires: from that tick the
/// turret has no target, and 64 ticks later it retracts. A second Guard comes in range three frames into the
/// retraction: the turret goes all the way down, starts to rise in the tick it is down, never lowered in between, so
/// that its footprint blocks all along, and fires 26 ticks after that.
#[test]
fn a_target_seen_while_it_retracts_waits_for_it_to_go_down_and_come_up_again() {
    let mut t = lowered(with_turret());
    next_debug(&mut t, spawn(GUARD, P2, east(4.0)));
    let first = newest(&t);
    next(&mut t, P2, order(first, OrderKind::Hold));
    t.run(15);
    assert_eq!(popup(&t, POPUP), Some(PopUp::Raised { idle: frames(0, 64) }));
    next_debug(&mut t, DebugCommand::Remove { id: first });
    let gone = t.sim().tick();
    t.run_until(gone + 62);
    assert_eq!(popup(&t, POPUP), Some(PopUp::Raised { idle: frames(63, 64) }));
    t.step();
    let retracting = t.sim().tick();
    assert_eq!(popup(&t, POPUP), Some(PopUp::Retracting(frames(0, 16))));
    t.run_until(retracting + 5);
    next_debug(&mut t, spawn(GUARD, P2, east(4.0)));
    let second = newest(&t);
    assert_eq!(
        popup(&t, POPUP),
        Some(PopUp::Retracting(frames(6, 16))),
        "it goes on down"
    );
    next(&mut t, P2, order(second, OrderKind::Hold));
    t.run_until(retracting + 15);
    assert_eq!(popup(&t, POPUP), Some(PopUp::Retracting(frames(15, 16))));
    assert!(
        object(&t, POPUP)
            .attack
            .as_ref()
            .is_some_and(|a| a.target == Some(second))
    );
    t.step();
    let rose = t.sim().tick();
    assert_eq!(
        popup(&t, POPUP),
        Some(PopUp::Rising(frames(0, 16))),
        "down and up again in one tick"
    );
    assert!(blocked(&t), "its footprint blocks all along");
    t.run_until(rose + 25);
    assert_eq!(
        shots(&t, POPUP),
        Vec::<Tick>::new(),
        "nothing at the first Guard either"
    );
    t.step();
    assert_eq!(shots(&t, POPUP), [rose + 26]);
}
