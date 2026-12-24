//! The Grenadier's EMP Grenade in play (`factions/syndicate/units/grenadier.md > EMP Grenade (ability)`, its
//! placeholders), through the gate: thrown at a point within the Grenadier's Range, it bursts where aimed and disables
//! every ground vehicle whose centre is within its circle, whoever owns it (`systems/mechanics/disabled.md`): stopped,
//! its turret held, a deploy under way paused, then released; infantry and aircraft are untouched. Its one charge is
//! rearmed at a Vault inside the Tunnel Network; and both grenades, the EMP and the Guard's Sonic Grenade
//! (`factions/syndicate/units/guard.md > Sonic Grenade (ability)`), need a finished Vault of their owner's
//! (`factions/syndicate/structures/vault.md`).
//!
//! Every test runs under the invariants of `TestSim`, auto-targeting off.

use sc_sim::combat::turret_facing;
use sc_sim::defs::{AreaAbility, OnUnitEffect, TRANSIT_DELAY_TICKS};
use sc_sim::grenades::carries;
use sc_sim::network::Place;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::vehicle_deploy::under_way;
use sc_sim::{
    Ability, BuildingOrientation, Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand,
    PlayerId, Reject, SimEvent, SpawnAt, Target, Tick, TilePos, TunnelCommand, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const GRENADIER: ObjectKind = ObjectKind::Grenadier;
const GUARD: ObjectKind = ObjectKind::Guard;
/// A wheeled vehicle with a turret.
const RAPTOR: ObjectKind = ObjectKind::Raptor;
const EMP: AreaAbility = AreaAbility::EmpGrenade;
const SONIC: AreaAbility = AreaAbility::SonicGrenade;
const VAULT: ObjectKind = ObjectKind::Vault;
/// `factions/syndicate/units/grenadier.md > EMP Grenade placeholders`: the disable's time and the Vault rearm, frames.
const DISABLE: Tick = 128;
const REARM: Tick = 160;
/// Player 1's thrower, at [`FROM`].
const THROWER: ObjectId = ObjectId(1);
const FROM: Vec2 = Vec2::new(200.0, 320.0);
/// The point aimed at: 192 su east of [`FROM`], 3 grid units, within the Grenadier's Range of 5.
const AT: Vec2 = Vec2::new(392.0, 320.0);

/// Player 1's Grenadier at [`FROM`] (id 1), then `units` (kind, owner, position) by id from 2, then player 1's Vault,
/// finished, on tiles (0, 0) to (1, 1), spawned in tick 1 on 24 × 12 open tiles; run to tick 1.
fn game(units: &[(ObjectKind, PlayerId, Vec2)]) -> TestSim {
    let mut t = ScenarioBuilder::new(&"........................\n".repeat(12)).start();
    t.without_auto_targeting().spawn_unit_at(1, GRENADIER, P1, FROM);
    for &(kind, owner, at) in units {
        t.spawn_unit_at(1, kind, owner, at);
    }
    t.debug_at(1, spawn(VAULT, TilePos::new(0, 0)));
    t.run_until(1);
    t
}

/// Spawns a finished `kind` of player 1's, its top-left tile at `at`.
fn spawn(kind: ObjectKind, at: TilePos) -> DebugCommand {
    DebugCommand::Spawn {
        kind,
        owner: Some(P1),
        at: SpawnAt::Tile(at),
        orientation: BuildingOrientation::default(),
    }
}

fn throw(casters: &[ObjectId], ability: AreaAbility, at: Vec2) -> Command {
    Command::Cast {
        casters: casters.to_vec(),
        ability,
        at,
    }
}

/// The gate's verdict on `command` of player 1's now.
fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

/// The EMP bursts so far: (tick, centre).
fn bursts(t: &TestSim) -> Vec<(Tick, Vec2)> {
    let burst = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Cast { ability: EMP, at, .. } => Some((*tick, at)),
        _ => None,
    };
    t.events().iter().filter_map(burst).collect()
}

/// The ticks grenades were launched in, so far.
fn launches(t: &TestSim) -> Vec<Tick> {
    let launch = |(tick, e): &(Tick, SimEvent)| matches!(e, SimEvent::ProjectileLaunched { .. }).then_some(*tick);
    t.events().iter().filter_map(launch).collect()
}

/// Runs until the next EMP bursts, at most 200 ticks, and returns the tick it burst in.
fn until_burst(t: &mut TestSim) -> Tick {
    let before = bursts(t).len();
    for _ in 0..200 {
        t.step();
        if let Some(&(tick, _)) = bursts(t).get(before) {
            return tick;
        }
    }
    panic!("no burst in 200 ticks\n{}", t.ascii(None));
}

/// The tick unit `id` is released in, if disabled.
fn until(t: &TestSim, id: ObjectId) -> Option<Tick> {
    t.sim().object(id).and_then(|o| o.disabled).map(|d| d.until())
}

/// A Grenadier's EMP thrown at a group of player 2's vehicles 3 grid units off: those whose centres are within 1 grid
/// unit of the point, a Raptor attacking player 1's Shadebringer, an Artillery Rig deploying and player 1's own Assault
/// Bike, are disabled for 128 frames from the burst. Meanwhile the Raptor stays put and its turret holds though its
/// target drives off, and the Rig's deploy holds its frame; released, the Raptor's turret turns after its target and
/// the deploy goes on. Player 2's Grenadier and Dragonfly in the circle and its Raptor 110 su off are untouched.
#[test]
fn a_burst_disables_every_ground_vehicle_in_its_circle_for_128_frames() {
    let [raptor, rig, bike, grenadier, dragonfly, far, target] = [2, 3, 4, 5, 6, 7, 8].map(ObjectId);
    let mut t = game(&[
        // Clear of each other's shapes (the Rig's 184 × 120 box, the Raptor's 96 × 52, the Bike's 72 × 36, the round
        // Grenadier), each centre within 1 grid unit of the point.
        (RAPTOR, P2, AT + Vec2::new(-46.0, 26.0)),
        (ObjectKind::ArtilleryRig, P2, AT + Vec2::new(0.0, -62.0)),
        (ObjectKind::AssaultBike, P1, AT + Vec2::new(58.0, 20.0)),
        (GRENADIER, P2, AT + Vec2::new(22.0, 59.0)),
        (ObjectKind::Dragonfly, P2, AT),
        (RAPTOR, P2, AT + Vec2::new(0.0, 110.0)),
        (ObjectKind::Shadebringer, P1, AT + Vec2::new(256.0, 0.0)),
    ]);
    t.at(2, P1, throw(&[THROWER], EMP, AT));
    t.order_at(2, P2, &[raptor], OrderKind::Attack(target), false);
    let into = ObjectKind::ArtilleryRigDeployed;
    t.order_at(2, P2, &[rig], OrderKind::VehicleDeploy { into }, false);
    let burst = until_burst(&mut t);
    assert_eq!(bursts(&t), [(burst, AT)], "bursts where aimed");
    for id in [raptor, rig, bike] {
        assert_eq!(until(&t, id), Some(burst + DISABLE), "{id:?} disabled");
    }
    for id in [grenadier, dragonfly, far] {
        assert_eq!(until(&t, id), None, "{id:?} untouched");
    }
    let deploying = |t: &TestSim| under_way(t.sim().object(rig).unwrap()).map(|(_, p)| (p.ticks_done(), p.total));
    let (done, total) = deploying(&t).expect("its deploy under way");
    let raptor_at = |t: &TestSim| {
        let o = t.sim().object(raptor).unwrap();
        (o.pos, turret_facing(o).expect("a turret"))
    };
    let held = raptor_at(&t);
    let away = AT + Vec2::new(256.0, -140.0);
    t.order_at(burst + 1, P1, &[target], OrderKind::Move(Target::Point(away)), false);
    // Its last tick disabled is the one before its end; released at that tick's end.
    while t.sim().tick() < burst + DISABLE - 1 {
        t.step();
        let tick = t.sim().tick();
        assert_eq!(raptor_at(&t), held, "tick {tick}: the Raptor holds");
        assert_eq!(deploying(&t), Some((done, total)), "tick {tick}: the deploy holds");
        let last = tick == burst + DISABLE - 1;
        for id in [raptor, rig, bike] {
            assert_eq!(
                until(&t, id).is_none(),
                last,
                "tick {tick}: {id:?} released at the end of its last"
            );
        }
    }
    assert!(t.pos(target.0).distance(away) < 8.0, "the target drove off");
    // Still in the Raptor owner's sight: an Attack on a unit that leaves its sight ends (`orders::engage`, step 6).
    let seen = t.sim().object(target).unwrap();
    assert!(t.sim().is_visible(P2, seen), "the target still in sight");
    t.run(20);
    assert_ne!(raptor_at(&t).1, held.1, "the Raptor attacks again");
    assert!(deploying(&t).is_some_and(|(now, _)| now > done), "the deploy goes on");
}

/// A Raptor disabled by a Psion's tether (160 frames) while an EMP flies at it keeps the later end, the tether's, the
/// EMP's time running beside it (`systems/mechanics/disabled.md > Duration and overlap`).
#[test]
fn a_vehicle_already_disabled_keeps_the_later_end() {
    let (raptor, psion) = (ObjectId(2), ObjectId(3));
    let mut t = game(&[(RAPTOR, P2, AT), (ObjectKind::Psion, P1, AT + Vec2::new(0.0, 200.0))]);
    t.at(2, P1, throw(&[THROWER], EMP, AT));
    for _ in 0..80 {
        if !launches(&t).is_empty() {
            break;
        }
        t.step();
    }
    let cast = launches(&t).first().expect("launched in 80 ticks") + 28;
    let spell = OnUnitEffect::Disable;
    t.ability_at(cast, P1, &[psion], Ability::CastOn { spell, target: raptor });
    t.run_until(cast);
    let tether = until(&t, raptor).expect("tethered");
    let burst = until_burst(&mut t);
    assert!(burst + DISABLE < tether, "the tether ends after the burst's end");
    let disabled = t.sim().object(raptor).unwrap().disabled.unwrap();
    assert_eq!((disabled.until(), disabled.timed), (tether, Some(burst + DISABLE)));
    t.run_until(burst + DISABLE);
    assert_eq!(until(&t, raptor), Some(tether), "the tether still holds it");
}

/// A Grenadier that has thrown its grenade: its R is refused (`Reject::NoEmpGrenade`), also as an
/// `OrderKind::ThrowGrenade`.
#[test]
fn after_its_throw_r_is_refused() {
    let mut t = game(&[]);
    assert_eq!(validate(&t, throw(&[THROWER], EMP, AT)), Ok(()));
    t.at(2, P1, throw(&[THROWER], EMP, AT));
    until_burst(&mut t);
    assert!(!carries(t.sim().object(THROWER).unwrap()));
    assert_eq!(validate(&t, throw(&[THROWER], EMP, AT)), Err(Reject::NoEmpGrenade));
    let order = Command::Order {
        units: vec![THROWER],
        kind: OrderKind::ThrowGrenade { at: AT },
        queue: false,
    };
    assert_eq!(validate(&t, order), Err(Reject::NoEmpGrenade));
}

/// A grenade in flight when its owner's last Vault is lost still bursts, and disables.
#[test]
fn a_grenade_in_flight_when_the_last_vault_is_lost_still_bursts() {
    let (raptor, vault) = (ObjectId(2), ObjectId(3));
    let mut t = game(&[(RAPTOR, P2, AT)]);
    t.at(2, P1, throw(&[THROWER], EMP, AT));
    for _ in 0..40 {
        if !launches(&t).is_empty() {
            break;
        }
        t.step();
    }
    let lost = launches(&t).first().expect("launched in 40 ticks") + 1;
    t.debug_at(lost, DebugCommand::Remove { id: vault }).run_until(lost);
    assert!(t.sim().object(vault).is_none());
    let burst = until_burst(&mut t);
    assert!(burst > lost, "lost first");
    assert_eq!(until(&t, raptor), Some(burst + DISABLE));
}

/// Player 1's Tunnel (1), unturned, on tiles (12, 10) to (15, 13), Side A north, on a flat 64 × 24 map, player 1 the
/// Syndicate, player 2 the GDO; then `structures` of player 1's, finished, by id from 2; auto-targeting off.
fn network(structures: &[(ObjectKind, TilePos)]) -> TestSim {
    let mut scenario = ScenarioBuilder::new(&vec![".".repeat(64); 24].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)));
    for &(kind, at) in structures {
        scenario = scenario.spawn(kind, Some(P1), SpawnAt::Tile(at));
    }
    let mut t = scenario.start();
    t.without_auto_targeting();
    t
}

/// Where a heavy infantry unit stands on the Tunnel's entry path: its spot (866, 640), its round Silhouette against
/// Side A.
const ENTRY: Vec2 = Vec2::new(866.0, 640.0 - sc_sim::defs::HEAVY_INFANTRY_DIAMETER / 2.0 - 1.0 / 64.0);

/// After its throw, a Grenadier that enters a Tunnel with player 1's Vault (2) carries its grenade again in its 160th
/// tick inside (from the tick it came in); ejected after the transit delay, its R passes the gate.
#[test]
fn a_grenadier_inside_with_a_vault_is_rearmed_in_160_frames() {
    let (tunnel, grenadier) = (ObjectId(1), ObjectId(3));
    let mut t = network(&[(VAULT, TilePos::new(16, 14))]);
    let from = ENTRY - Vec2::new(0.0, 42.0);
    t.spawn_unit_at(1, GRENADIER, P1, from);
    let at = from - Vec2::new(0.0, 150.0);
    t.at(2, P1, throw(&[grenadier], EMP, at));
    t.order_at(3, P1, &[grenadier], OrderKind::Enter(tunnel), false);
    t.run_until(3);
    assert_eq!(validate(&t, throw(&[grenadier], EMP, at)), Err(Reject::NoEmpGrenade));
    for _ in 0..600 {
        if t.sim().held_unit(grenadier).is_some() {
            break;
        }
        t.step();
    }
    let held = t.sim().held_unit(grenadier).expect("in within 600 ticks");
    assert_eq!(held.place, Place::Network);
    let came = held.since;
    let armed = |t: &TestSim| carries(&t.sim().held_unit(grenadier).expect("inside").object);
    t.run_until(came + REARM - 2);
    assert!(!armed(&t), "still empty");
    t.step();
    assert!(armed(&t), "rearmed in its 160th tick inside");
    let eject = Command::Tunnel {
        tunnel,
        command: TunnelCommand::Eject { kind: GRENADIER },
    };
    let out = (came + TRANSIT_DELAY_TICKS).max(t.sim().tick() + 1);
    t.at(out, P1, eject).run_until(out);
    assert!(t.sim().held_unit(grenadier).is_none(), "out");
    let at = t.pos(grenadier.0) - Vec2::new(0.0, 150.0);
    assert_eq!(validate(&t, throw(&[grenadier], EMP, at)), Ok(()));
}

/// The gate's verdicts on player 1's Grenadier (`EMP`) and Guard (`SONIC`), each alone, and on a `ThrowGrenade` of
/// both, at a point 150 su north of each.
fn verdicts(t: &TestSim, grenadier: ObjectId, guard: ObjectId) -> [Result<(), Reject>; 3] {
    let north = |id: ObjectId| t.pos(id.0) - Vec2::new(0.0, 150.0);
    let order = Command::Order {
        units: vec![grenadier, guard],
        kind: OrderKind::ThrowGrenade { at: north(grenadier) },
        queue: false,
    };
    [
        validate(t, throw(&[grenadier], EMP, north(grenadier))),
        validate(t, throw(&[guard], SONIC, north(guard))),
        validate(t, order),
    ]
}

/// Without a finished Vault both grenades are refused (`Reject::Requires`), also while the Tunnel builds one; once it
/// is finished both pass. A second Vault, spawned, keeps them allowed when the first is lost; once both are lost, both
/// are refused again, the Grenadier's spent grenade as the Guard's carried one.
#[test]
fn without_a_finished_vault_both_grenades_are_refused() {
    let (tunnel, grenadier, guard, vault) = (ObjectId(1), ObjectId(3), ObjectId(4), ObjectId(5));
    let mut t = network(&[(ObjectKind::Hideout, TilePos::new(16, 14))]);
    t.spawn_unit_at(1, GRENADIER, P1, ENTRY - Vec2::new(0.0, 42.0))
        .spawn_unit_at(1, GUARD, P1, ENTRY - Vec2::new(0.0, 87.0))
        .debug_at(
            1,
            DebugCommand::SetResources {
                player: P1,
                crystals: 1000,
                supplies: 100,
                alloys: 0,
                essence: 0,
                flux: 0,
            },
        )
        .run_until(1);
    let refused = [Err(Reject::Requires(VAULT)); 3];
    assert_eq!(verdicts(&t, grenadier, guard), refused, "no Vault");
    let expand = TunnelCommand::Expand {
        kind: VAULT,
        origin: TilePos::new(16, 8),
        orientation: BuildingOrientation::default(),
    };
    t.at(
        2,
        P1,
        Command::Tunnel {
            tunnel,
            command: expand,
        },
    )
    .run_until(2);
    assert!(
        t.sim().object(vault).is_some_and(|o| o.kind == VAULT && o.is_site()),
        "a site"
    );
    for _ in 0..1000 {
        if !t.sim().object(vault).unwrap().is_site() {
            break;
        }
        assert_eq!(
            verdicts(&t, grenadier, guard),
            refused,
            "tick {}: a site",
            t.sim().tick()
        );
        t.step();
    }
    assert!(!t.sim().object(vault).unwrap().is_site(), "finished in 1000 ticks");
    assert_eq!(verdicts(&t, grenadier, guard), [Ok(()); 3], "finished");
    let now = t.sim().tick();
    let at = t.pos(grenadier.0) - Vec2::new(0.0, 150.0);
    t.debug_at(now + 1, spawn(VAULT, TilePos::new(2, 2)));
    t.at(now + 1, P1, throw(&[grenadier], EMP, at));
    t.debug_at(now + 2, DebugCommand::Remove { id: vault });
    t.run_until(now + 2);
    assert!(!carries(t.sim().object(grenadier).unwrap()), "thrown");
    let [emp, sonic, _] = verdicts(&t, grenadier, guard);
    assert_eq!(
        (emp, sonic),
        (Err(Reject::NoEmpGrenade), Ok(())),
        "the second Vault stands"
    );
    t.debug_at(now + 3, DebugCommand::Remove { id: ObjectId(6) });
    t.run_until(now + 3);
    assert_eq!(verdicts(&t, grenadier, guard), refused, "every Vault lost");
}

/// Player 1 completes Concussive Charges in tick `tick` (`factions/syndicate/structures/chemical_plant.md >
/// Research`).
fn concussive(t: &mut TestSim, tick: Tick) {
    let command = DebugCommand::CompleteResearch {
        player: P1,
        tech: sc_sim::Tech::ConcussiveCharges,
    };
    t.debug_at(tick, command);
}

/// A Raptor of player 2's whose centre is 90 su from the burst is outside the 64 su circle, and inside the 96 su one
/// that Concussive Charges gives: disabled after the tech, not before. A grenade thrown before the tech completes and
/// bursting after it uses the wider circle.
#[test]
fn concussive_charges_widen_the_circle_to_96_su_at_the_burst() {
    let raptor = ObjectId(2);
    for (tech_at, throw_at, disabled) in [(None, 3, false), (Some(2), 3, true), (Some(20), 2, true)] {
        let mut t = game(&[(RAPTOR, P2, AT + Vec2::new(90.0, 0.0))]);
        if let Some(tick) = tech_at {
            concussive(&mut t, tick);
        }
        t.at(throw_at, P1, throw(&[THROWER], EMP, AT));
        let burst = until_burst(&mut t);
        assert!(tech_at.is_none_or(|tick| tick < burst), "the tech is in by the burst");
        let expected = disabled.then_some(burst + DISABLE);
        assert_eq!(until(&t, raptor), expected, "tech {tech_at:?}, thrown in {throw_at}");
    }
}
