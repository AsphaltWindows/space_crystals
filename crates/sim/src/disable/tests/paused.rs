//! What a Disable pauses (`systems/mechanics/disable.md > Rules`, A process under way pauses; `crate::acts::held`): a
//! vehicle deploy, undeploy, burrow or surface and a transformation hold their frames, a carrier takes no one in and
//! lets no one out, each going on from where it was once released; and what it doesn't: a disabled vehicle's clocks.
//! In a game of player 1's [`CASTER`], made to last and holding its ground, and the units a test puts beside it
//! ([`held_game`]).

use super::*;
use crate::buffs::{Buff, BuffKind};
use crate::combat::AttackPhase;

/// The first of a test's units, after [`CASTER`].
const FIRST: ObjectId = ObjectId(2);

/// Player 1 of the Colonists and player 2 of the Syndicate, with [`CASTER`] at (300, 700), made to last (50000 HP)
/// and holding its ground so that it neither dies nor walks off, then `units` at their points. Two ticks in.
fn held_game(units: &[(ObjectKind, PlayerId, SpawnAt)]) -> (Vec<TestDef>, Sim) {
    let mut tough = ObjectKind::SabreLegionnaire.def().clone();
    tough.max_hp = Some(50000.0);
    tough.unit.as_mut().unwrap().spells = disable();
    let defs = vec![TestDef::set(tough)];
    let mut builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Syndicate)
        .config(SimConfig::DEBUG)
        .spawn(ObjectKind::SabreLegionnaire, Some(P1), at(300.0, 700.0));
    for &(kind, owner, at) in units {
        builder = builder.spawn(kind, Some(owner), at);
    }
    let mut sim = Sim::new(&builder.build());
    step(&mut sim, Vec::new());
    step(&mut sim, vec![order(P1, vec![CASTER], OrderKind::Hold)]);
    (defs, sim)
}

fn order(player: PlayerId, units: Vec<ObjectId>, kind: OrderKind) -> PlayerCommand {
    PlayerCommand {
        player,
        command: Command::Order {
            units,
            kind,
            queue: false,
        },
    }
}

/// `target` is disabled in the next tick, by [`CASTER`]'s cast with `with` beside it, or, for a unit the cast doesn't
/// take, as the cast would disable it (`direct`): `value` stays what it was before through the Disable's ticks, and
/// the Disable is over.
fn paused<T: PartialEq + std::fmt::Debug>(
    sim: &mut Sim,
    target: ObjectId,
    direct: bool,
    with: Vec<PlayerCommand>,
    value: impl Fn(&Sim) -> T,
) {
    let before = value(sim);
    if direct {
        let until = sim.tick() + 1 + TIME;
        sim.object_mut(target).unwrap().disabled = Some(crate::disable::Tether { caster: CASTER, until }.into());
        step(sim, with);
    } else {
        let mut commands = with;
        commands.push(cast(P1, CASTER, target, false));
        step(sim, commands);
    }
    assert_eq!(
        sim.disabled_of(target).map(|d| d.until()),
        Some(sim.tick() + TIME),
        "disabled"
    );
    assert_eq!(value(sim), before, "the cast's tick");
    for _ in 1..TIME {
        step(sim, Vec::new());
        assert_eq!(value(sim), before, "tick {}", sim.tick());
    }
    assert_eq!(sim.disabled_of(target), None, "released after its last tick");
}

/// The ticks it takes from now until `done` holds, at most `limit`.
fn ticks_until(sim: &mut Sim, limit: u32, mut done: impl FnMut(&Sim) -> bool) -> u32 {
    let mut ticks = 0;
    while !done(sim) {
        assert!(ticks < limit, "not within {limit} ticks");
        step(sim, Vec::new());
        ticks += 1;
    }
    ticks
}

/// The ticks done and of how many, of [`FIRST`]'s vehicle deploy under way.
fn deploying(sim: &Sim) -> Option<(u32, u32)> {
    let (_, progress) = crate::vehicle_deploy::under_way(sim.object(FIRST)?)?;
    Some((progress.ticks_done(), progress.total))
}

/// `from`, of player 2's, deploys into `into`: disabled 10 ticks in, it holds its frame and its type for the Disable's
/// ticks, then takes the rest of its frames, none lost and none again, and becomes `into`.
fn deploy_held(from: ObjectKind, into: ObjectKind, direct: bool) -> Sim {
    let (_defs, mut sim) = held_game(&[(from, P2, at(600.0, 700.0))]);
    step(
        &mut sim,
        vec![order(P2, vec![FIRST], OrderKind::VehicleDeploy { into })],
    );
    ticks_until(&mut sim, 2 * 60, |sim| {
        deploying(sim).is_some_and(|(done, _)| done >= 10)
    });
    let (done, total) = deploying(&sim).unwrap();
    paused(&mut sim, FIRST, direct, Vec::new(), |sim| {
        (deploying(sim), sim.object(FIRST).unwrap().kind)
    });
    step(&mut sim, Vec::new());
    assert_eq!(deploying(&sim), Some((done + 1, total)), "goes on");
    let rest = ticks_until(&mut sim, total, |sim| sim.object(FIRST).unwrap().kind == into);
    assert_eq!(rest, total - done - 1, "the rest of its frames");
    sim
}

/// An Artillery Rig disabled mid-deploy stays half-deployed for the Disable, then finishes deploying; the same
/// undeploying.
#[test]
fn a_vehicle_deploy_or_undeploy_holds_its_frame_while_disabled() {
    deploy_held(ObjectKind::ArtilleryRig, ObjectKind::ArtilleryRigDeployed, false);
    deploy_held(ObjectKind::ArtilleryRigDeployed, ObjectKind::ArtilleryRig, false);
}

/// A Subterranean Transport disabled mid-burrow stays on the surface, where player 1's Rifle Legionnaire hits it, and
/// burrows once released.
#[test]
fn a_drill_unit_disabled_mid_burrow_stays_on_the_surface_and_is_attacked() {
    let (_defs, mut sim) = held_game(&[
        (ObjectKind::SubterraneanTransport, P2, at(600.0, 700.0)),
        (ObjectKind::RifleLegionnaire, P1, at(300.0, 900.0)),
    ]);
    let rifle = ObjectId(3);
    let into = ObjectKind::SubterraneanTransportBurrowed;
    step(
        &mut sim,
        vec![order(P2, vec![FIRST], OrderKind::VehicleDeploy { into })],
    );
    ticks_until(&mut sim, 2 * 60, |sim| {
        deploying(sim).is_some_and(|(done, _)| done >= 10)
    });
    let hp = sim.object(FIRST).unwrap().hp;
    let attack = order(P1, vec![rifle], OrderKind::Attack(FIRST));
    paused(&mut sim, FIRST, false, vec![attack], |sim| {
        (deploying(sim), sim.object(FIRST).unwrap().kind)
    });
    assert!(sim.object(FIRST).unwrap().hp < hp, "attacked on the surface");
    ticks_until(&mut sim, 2 * 60, |sim| sim.object(FIRST).unwrap().kind == into);
}

/// A burrowed Subterranean Transport is no target, but one surfacing is on the surface (`crate::underground::reserves`;
/// `systems/mechanics/disable.md > Rules`, Which targets): the cast takes it from its first frame done, its Surface
/// holds its frame, its spot still reserved, and goes on after, until it is up.
#[test]
fn a_drill_unit_surfacing_is_a_target_and_its_surface_waits() {
    let (_defs, mut sim) = held_game(&[(ObjectKind::SubterraneanTransportBurrowed, P2, at(600.0, 700.0))]);
    assert_eq!(
        sim.validate(&cast(P1, CASTER, FIRST, false)),
        Err(Reject::InvalidCastTarget),
        "burrowed"
    );
    let into = ObjectKind::SubterraneanTransport;
    step(
        &mut sim,
        vec![order(P2, vec![FIRST], OrderKind::VehicleDeploy { into })],
    );
    ticks_until(&mut sim, 2 * 60, |sim| {
        deploying(sim).is_some_and(|(done, _)| done >= 1)
    });
    assert_eq!(
        sim.validate(&cast(P1, CASTER, FIRST, false)),
        Ok(()),
        "its first frame done"
    );
    ticks_until(&mut sim, 2 * 60, |sim| {
        deploying(sim).is_some_and(|(done, _)| done >= 10)
    });
    let (done, total) = deploying(&sim).unwrap();
    paused(&mut sim, FIRST, false, Vec::new(), |sim| {
        let o = sim.object(FIRST).unwrap();
        (deploying(sim), o.kind, crate::underground::reserves(o))
    });
    let rest = ticks_until(&mut sim, total, |sim| sim.object(FIRST).unwrap().kind == into);
    assert_eq!(rest, total - done, "the rest of its frames");
}

/// A Drone deploying into a Beacon, disabled as the cast would (the Beacon is a building from the first frame, which
/// no Disable takes), holds its transformation's frame and does the rest after.
#[test]
fn a_transformation_holds_its_frame_while_disabled() {
    let (_defs, mut sim) = held_game(&[(ObjectKind::Drone, P1, at(576.0, 960.0))]);
    let deploy = OrderKind::Deploy {
        origin: TilePos::new(8, 14),
    };
    step(&mut sim, vec![order(P1, vec![FIRST], deploy)]);
    let transformed = |sim: &Sim| {
        let t = sim.object(FIRST).unwrap().transform.as_ref()?;
        Some((t.frames_done(), t.progress.total))
    };
    ticks_until(&mut sim, 2 * 60, |sim| {
        transformed(sim).is_some_and(|(done, _)| done >= 10)
    });
    let (done, total) = transformed(&sim).unwrap();
    paused(&mut sim, FIRST, true, Vec::new(), transformed);
    let rest = ticks_until(&mut sim, total, |sim| transformed(sim).is_none());
    assert_eq!(rest, total - done, "the rest of its frames");
    assert_eq!(sim.object(FIRST).unwrap().kind, ObjectKind::Beacon);
}

/// Player 2's Subterranean Transport ([`FIRST`]) and two Guards beside it.
fn carrier_game() -> (Vec<TestDef>, Sim) {
    held_game(&[
        (ObjectKind::SubterraneanTransport, P2, at(600.0, 700.0)),
        (ObjectKind::Guard, P2, at(700.0, 640.0)),
        (ObjectKind::Guard, P2, at(700.0, 760.0)),
    ])
}

const GUARDS: [ObjectId; 2] = [ObjectId(3), ObjectId(4)];

fn aboard(sim: &Sim) -> usize {
    sim.passengers(FIRST).len()
}

/// A disabled carrier takes no one in: the Guards wait beside it, and board once it is released.
#[test]
fn a_disabled_carrier_takes_no_one_in() {
    let (_defs, mut sim) = carrier_game();
    let enter = order(P2, GUARDS.to_vec(), OrderKind::Enter(FIRST));
    paused(&mut sim, FIRST, false, vec![enter], aboard);
    ticks_until(&mut sim, 2 * 100, |sim| aboard(sim) == 2);
}

/// A carrier disabled on its Unload All lets no one out, its passengers staying aboard, then unloads once released.
#[test]
fn a_disabled_carrier_lets_no_one_out_until_released() {
    let (_defs, mut sim) = carrier_game();
    step(&mut sim, vec![order(P2, GUARDS.to_vec(), OrderKind::Enter(FIRST))]);
    ticks_until(&mut sim, 2 * 300, |sim| aboard(sim) == 2);
    let unload = order(P2, vec![FIRST], OrderKind::UnloadAll);
    paused(&mut sim, FIRST, false, vec![unload], aboard);
    ticks_until(&mut sim, 2 * 10, |sim| aboard(sim) == 0);
}

/// A disabled vehicle isn't in stasis: its attack's cooldown or reload, its abilities' cooldowns and its buffs run on
/// through the Disable.
#[test]
fn a_disabled_vehicles_clocks_run_on() {
    let (_defs, mut sim) = bike_game();
    // Player 2's Bike disables player 1's, its own cooldown started.
    step(&mut sim, vec![cast(P2, BIKE, OWN_BIKE, false)]);
    assert!(sim.disabled_of(OWN_BIKE).is_some());
    let phase = |sim: &Sim| {
        let attack = sim.object(BIKE).unwrap().attack.as_ref()?;
        matches!(attack.phase, Some(AttackPhase::Cooldown | AttackPhase::Reloading)).then_some(attack.elapsed)
    };
    ticks_until(&mut sim, 2 * 200, |sim| phase(sim) == Some(0));
    let mut elapsed = phase(&sim);
    cast_now(&mut sim, CASTER, BIKE);
    let until = sim.tick() + 20;
    sim.object_mut(BIKE)
        .unwrap()
        .buffs
        .push(Buff::new(BuffKind::NullChamber, until));
    let mut cooldown = sim.ability_cooldown(BIKE, DISABLE).unwrap().0;
    for _ in 0..TIME - 1 {
        if let (Some(before), Some(now)) = (elapsed, phase(&sim)) {
            // On, or a new phase begun (a cooldown's end starting a reload).
            assert!(now == before + 1 || now == 0, "its attack's clock, tick {}", sim.tick());
        }
        elapsed = phase(&sim);
        step(&mut sim, Vec::new());
        let now = sim.ability_cooldown(BIKE, DISABLE).unwrap().0;
        assert_eq!(now, cooldown - 1, "its ability's cooldown, tick {}", sim.tick());
        cooldown = now;
        let buffed = !sim.object(BIKE).unwrap().buffs.is_empty();
        assert_eq!(buffed, sim.tick() + 1 < until, "its buff, tick {}", sim.tick());
    }
    assert_eq!(phase(&sim), None, "its attack's clock ran out");
}
