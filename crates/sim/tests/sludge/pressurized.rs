//! Pressurized Tanks (`factions/syndicate/structures/chemical_plant.md > Research`; the change entry's Verification is
//! `changes/0625-pressurized-tanks.md`): the Shadebringer's tank holds 50 more once the tech is complete, a tank that
//! exists then gaining the room empty, and a Shadebringer built after it starting with the larger one.

use sc_sim::Tech;

use super::*;

/// The tank's capacity with the tech, in fixed point.
const RAISED: u32 = 250 << 16;
/// The ticks a tank lasts with one toggle on, with the tech: 25 s.
const RAISED_USE: Tick = 400;

/// Player 1 completes Pressurized Tanks in the next tick.
fn give(t: &mut TestSim) {
    let tick = t.sim().tick() + 1;
    t.debug_at(
        tick,
        DebugCommand::CompleteResearch {
            player: P1,
            tech: Tech::PressurizedTanks,
        },
    );
    run_until(t, tick);
}

/// A full Shadebringer on the map when the tech completes holds 200 of 250, and fills to 250 in the network with a
/// Vault, at the Vault's rate.
#[test]
fn an_existing_full_tank_gains_the_room_empty_and_a_vault_fills_it() {
    let (mut t, sbs) = network(&[(VAULT, VAULT_AT)], 1);
    let sb = sbs[0];
    assert_eq!(tank(&t, sb).used, 0);
    give(&mut t);
    assert_eq!(tank(&t, sb).used, RAISED - CAPACITY, "200 of 250");
    let came_in = drive_in(&mut t, sb);
    let room = (RAISED - CAPACITY) / REFILL;
    run_until(&mut t, came_in + room - 1);
    assert_eq!(tank(&t, sb).used, 0, "250 of 250 after {room} ticks");
}

/// A Shadebringer built after the tech lays its trail for 25 s with one toggle on before its tank empties; without the
/// tech, 20 s.
#[test]
fn a_shadebringer_built_after_it_lasts_25_s_on_one_toggle_and_20_s_without() {
    for (tech, lasts, capacity) in [(true, RAISED_USE, RAISED), (false, FULL_USE, CAPACITY)] {
        let (mut t, _) = network(&[], 0);
        if tech {
            give(&mut t);
        }
        let tick = t.sim().tick() + 1;
        t.debug_at(tick, spawn(SHADEBRINGER, P1, point(1500.0, 600.0)));
        run_until(&mut t, tick);
        let sb = id(2);
        assert_eq!(tank(&t, sb).used, 0);
        let on = t.sim().tick() + 1;
        t.at(on, P1, press(&[sb], sludge(true)));
        run_until(&mut t, on + lasts - 2);
        assert!(tank(&t, sb).on, "tech {tech}: still laying one tick before");
        run_until(&mut t, on + lasts - 1);
        assert_eq!(
            (tank(&t, sb).used, tank(&t, sb).on),
            (capacity, false),
            "tech {tech}: empty"
        );
    }
}
