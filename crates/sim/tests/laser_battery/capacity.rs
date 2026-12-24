//! High-Density Batteries (`factions/syndicate/structures/optics_lab.md > Research`,
//! `factions/syndicate/units/laser_battery.md > Research upgrades`,
//! `factions/syndicate/units/laser_battery.md > Placeholder stats`): its researcher's Laser Batteries, both forms, hold
//! 120, those on the map gaining the 20 empty, new ones starting full, and keep it as they deploy and pack up; Amplify
//! from full spends the whole 120.

use sc_sim::{DebugCommand, TICKS_PER_SECOND, Tech};

use super::*;

/// `tech` for `player` in the next tick, which runs.
fn grant(t: &mut TestSim, player: PlayerId, tech: Tech) {
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, player, tech);
    t.run_until(tick);
}

/// A Laser Battery of `owner`'s at `at`, spawned in the next tick, which runs.
fn spawn(t: &mut TestSim, owner: PlayerId, at: Vec2) {
    let tick = t.sim().tick() + 1;
    let spawn = DebugCommand::Spawn {
        kind: BATTERY,
        owner: Some(owner),
        at: SpawnAt::Point(at),
        orientation: Default::default(),
    };
    t.debug_at(tick, spawn);
    t.run_until(tick);
}

fn pool(t: &TestSim, id: u32) -> Option<(f32, f32)> {
    energy::of(object(t, ObjectId(id)))
}

/// Player 1's mobile Battery (1) and deployed one (2), and player 2's (3): after player 1's High-Density Batteries,
/// player 1's read 100 of 120 (and the tick's charge) and charge to 120 (20 at 5 a second, 4 s); a new one of player
/// 1's (4) starts at 120, and player 2's, old and new (5), hold 100.
#[test]
fn high_density_batteries_raise_the_battery_to_120_empty_and_new_ones_start_full() {
    let mut t = field(BATTERY, |b| {
        b.spawn(DEPLOYED, Some(P1), SpawnAt::Point(from_home(0.0, gu(4.0))))
            .spawn(BATTERY, Some(P2), SpawnAt::Point(from_home(0.0, gu(8.0))))
    });
    grant(&mut t, P1, Tech::HighDensityBatteries);
    // The 20 added empty: the tick's charge, which follows the research's completion, is all above 100.
    let tick = 5.0 / TICKS_PER_SECOND as f32;
    let raised = Some((100.0 + tick, 120.0));
    assert_eq!((pool(&t, 1), pool(&t, 2)), (raised, raised));
    assert_eq!(pool(&t, 3), Some((100.0, 100.0)), "the other player's");
    t.run_until(t.sim().tick() + 4 * TICKS_PER_SECOND as Tick);
    assert_eq!((pool(&t, 1), pool(&t, 2)), (Some((120.0, 120.0)), Some((120.0, 120.0))));
    spawn(&mut t, P1, from_home(gu(4.0), 0.0));
    assert_eq!(pool(&t, 4), Some((120.0, 120.0)), "a new one starts full");
    spawn(&mut t, P2, from_home(gu(4.0), gu(8.0)));
    assert_eq!(pool(&t, 5), Some((100.0, 100.0)), "the other player's new one");
}

/// High-Density Batteries' 20 are no quarter of the Battery's 100: its charge rate stays at 5 a second after it
/// (`systems/mechanics/energy_and_effects.md > Energy pools`), exactly in units over a second.
#[test]
fn high_density_batteries_leave_the_charge_rate_at_5_a_second() {
    let mut t = field(BATTERY, |b| b);
    grant(&mut t, P1, Tech::HighDensityBatteries);
    let level = |t: &TestSim| object(t, ObjectId(1)).energy.expect("a battery");
    let before = level(&t);
    t.run_until(t.sim().tick() + TICKS_PER_SECOND as Tick);
    assert_eq!(level(&t) - before, 5 * energy::ONE);
}

/// Amplify from a full 120: its surge spends all of it, 4 × 120^(2/3).
#[test]
fn amplify_from_full_spends_the_whole_120() {
    let mut t = against_a_factory(BATTERY);
    grant(&mut t, P1, Tech::HighDensityBatteries);
    t.run_until(t.sim().tick() + 4 * TICKS_PER_SECOND as Tick);
    assert_eq!(charge(&t), 120.0, "full");
    give(&mut t, amplify());
    give(&mut t, order(attack(TARGET), false));
    let surges = until_surges(&mut t, TARGET, ARMOR, 1);
    let whole = 3.877_982_4 * libm::powf(120.0, 2.0 / 3.0);
    assert!((surges[0].1 - whole).abs() < 0.01, "{whole}: {surges:?}");
    assert!(charge(&t) < 1.0, "empty: {}", charge(&t));
}

/// A researched Battery, full at 120, deployed and packed up again: each form holds 120 and it keeps its charge
/// across both changes of kind.
#[test]
fn a_researched_battery_keeps_its_120_as_it_deploys_and_packs_up() {
    let mut t = field(BATTERY, |b| b);
    grant(&mut t, P1, Tech::HighDensityBatteries);
    t.run_until(t.sim().tick() + 4 * TICKS_PER_SECOND as Tick);
    assert_eq!(pool(&t, 1), Some((120.0, 120.0)), "full");
    for (order_kind, into) in [(deploy(), DEPLOYED), (undeploy(), BATTERY)] {
        let given = give(&mut t, order(order_kind, false));
        t.run_until(given + FRAMES);
        assert_eq!(object(&t, UNIT).kind, into);
        assert_eq!(pool(&t, 1), Some((120.0, 120.0)), "{into:?}");
    }
}
