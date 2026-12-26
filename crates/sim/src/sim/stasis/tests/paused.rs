//! Frozen in time (`systems/mechanics/stasis.md > Rules`; `crate::stasis`): a unit's own
//! progress paused, no work done by it or on it, and a channel broken, each in a game of player 1's [`CASTER`] and
//! the units a test puts beside it ([`game`]).

use std::fmt::Debug;

use super::*;
use crate::economy::power::RATIO_ONE;
use crate::orders::state::Behaviour;
use crate::riot_shield::ShieldMode;

/// Player 1's units after [`CASTER`], from the first of a test's.
const FIRST: ObjectId = ObjectId(2);
const NEXT: ObjectId = ObjectId(3);
/// Player 1's bank in [`game`], Space Crystals.
const BANK: u32 = 1000;

/// Player 1 of `faction`, with [`CASTER`] (`super::caster`) and `units` of player 1's at their points, from
/// [`FIRST`] on, a bank of [`BANK`]; the test defs of `defs` too. One tick in.
fn game(faction: Faction, units: &[(ObjectKind, Vec2)], defs: Vec<TestDef>) -> (Vec<TestDef>, Sim) {
    let mut defs = defs;
    defs.push(caster());
    let mut builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, faction)
        .faction(P2, Faction::Syndicate)
        .spawn(
            ObjectKind::SabreLegionnaire,
            Some(P1),
            SpawnAt::Point(Vec2::new(300.0, 700.0)),
        );
    for &(kind, at) in units {
        builder = builder.spawn(kind, Some(P1), SpawnAt::Point(at));
    }
    let mut sim = Sim::new(&builder.build());
    sim.players.iter_mut().find(|p| p.id == P1).unwrap().crystals = BANK;
    step(&mut sim, Vec::new());
    (defs, sim)
}

fn press(units: Vec<ObjectId>, ability: Ability) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Ability { units, ability },
    }
}

fn crystals(sim: &Sim) -> u32 {
    sim.players.iter().find(|p| p.id == P1).unwrap().crystals
}

/// `target` is put in stasis in the next tick, by [`CASTER`]'s cast or, for an object the cast doesn't take, as the
/// cast would put it (`direct`): `value` stays what it was before through the stasis's ticks, and the stasis is over.
fn paused<T: PartialEq + Debug>(sim: &mut Sim, target: ObjectId, direct: bool, value: impl Fn(&Sim) -> T) {
    let before = value(sim);
    if direct {
        let until = sim.tick + 1 + TIME;
        sim.object_mut(target).unwrap().stasis = Some(until);
        step(sim, Vec::new());
    } else {
        step(sim, vec![cast_by(CASTER, target)]);
    }
    assert_eq!(sim.stasis_of(target), Some(sim.tick + TIME), "in stasis");
    assert_eq!(value(sim), before, "the cast's tick");
    for _ in 1..TIME {
        step(sim, Vec::new());
        assert_eq!(value(sim), before, "tick {}", sim.tick);
    }
    assert_eq!(sim.stasis_of(target), None, "released after its last tick");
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

/// The frames done and of how many, of [`FIRST`]'s transformation.
fn transformed(sim: &Sim) -> Option<(u32, u32)> {
    let t = sim.object(FIRST).unwrap().transform.as_ref()?;
    Some((t.frames_done(), t.progress.total))
}

/// A Drone deploying into a Beacon holds its transformation's frame in stasis, and does the rest after. A Beacon is no
/// target of the cast (`sim/cast_on.rs`), so the test puts it in stasis as the cast would.
#[test]
fn a_transformation_holds_its_frame_in_stasis() {
    let (_defs, mut sim) = game(
        Faction::Colonists,
        &[(ObjectKind::Drone, Vec2::new(576.0, 960.0))],
        Vec::new(),
    );
    let deploy = OrderKind::Deploy {
        origin: TilePos::new(8, 14),
    };
    step(&mut sim, vec![order(P1, vec![FIRST], deploy)]);
    ticks_until(&mut sim, 60, |sim| transformed(sim).is_some_and(|(done, _)| done >= 10));
    let (done, total) = transformed(&sim).unwrap();
    paused(&mut sim, FIRST, true, transformed);
    step(&mut sim, Vec::new());
    assert_eq!(transformed(&sim), Some((done + 1, total)), "goes on");
    let rest = ticks_until(&mut sim, total, |sim| transformed(sim).is_none());
    assert_eq!(rest, total - done - 1, "the rest of its frames");
    assert_eq!(sim.object(FIRST).unwrap().kind, ObjectKind::Beacon);
}

/// The frames done of [`FIRST`]'s vehicle deploy under way.
fn deploying(sim: &Sim) -> Option<u32> {
    match &sim.object(FIRST)?.orders.as_ref()?.current.as_ref()?.state {
        Behaviour::VehicleDeploy(progress) => Some(progress.elapsed / RATIO_ONE),
        _ => None,
    }
}

/// An Artillery Rig deploying holds its frame in stasis, and deploys after the rest of its frames.
#[test]
fn a_vehicle_deploy_holds_its_frame_in_stasis() {
    let (_defs, mut sim) = game(
        Faction::Gdo,
        &[(ObjectKind::ArtilleryRig, Vec2::new(500.0, 700.0))],
        Vec::new(),
    );
    let deploy = OrderKind::VehicleDeploy {
        into: ObjectKind::ArtilleryRigDeployed,
    };
    step(&mut sim, vec![order(P1, vec![FIRST], deploy)]);
    ticks_until(&mut sim, 120, |sim| deploying(sim).is_some_and(|done| done >= 10));
    let done = deploying(&sim).unwrap();
    paused(&mut sim, FIRST, false, |sim| {
        let o = sim.object(FIRST).unwrap();
        (deploying(sim), o.kind)
    });
    step(&mut sim, Vec::new());
    assert_eq!(deploying(&sim), Some(done + 1), "goes on");
    ticks_until(&mut sim, 120, |sim| {
        sim.object(FIRST).unwrap().kind == ObjectKind::ArtilleryRigDeployed
    });
}

/// A Weapon Conversion under way holds its frame in stasis, and completes after the rest of its frames.
#[test]
fn a_weapon_conversion_holds_its_frame_in_stasis() {
    let (_defs, mut sim) = game(
        Faction::Colonists,
        &[(ObjectKind::RifleLegionnaire, Vec2::new(450.0, 700.0))],
        Vec::new(),
    );
    step(&mut sim, vec![press(vec![FIRST], Ability::Convert)]);
    step(&mut sim, Vec::new());
    let toggle = |sim: &Sim| sim.object(FIRST).unwrap().mode_toggle.unwrap();
    let before = toggle(&sim);
    assert!(before.done > 0, "under way");
    paused(&mut sim, FIRST, false, |sim| {
        (toggle(sim), sim.object(FIRST).unwrap().kind)
    });
    step(&mut sim, Vec::new());
    assert_eq!(toggle(&sim).done, before.done + 1, "goes on");
    ticks_until(&mut sim, 200, |sim| toggle(sim).done == 0);
    assert_eq!(toggle(&sim).from, ObjectKind::SabreLegionnaire, "converted");
}

/// A Peacekeeper's raised Riot Shield, a mode and no order, stays raised through its stasis and after it.
#[test]
fn a_raised_riot_shield_stays_raised() {
    let (_defs, mut sim) = game(
        Faction::Gdo,
        &[(ObjectKind::Peacekeeper, Vec2::new(450.0, 700.0))],
        Vec::new(),
    );
    // `factions/gdo/units/peacekeeper.md > Riot Shield`: its Tech gate.
    sim.give_tech(P1, crate::defs::Tech::ShieldTraining);
    step(&mut sim, vec![press(vec![FIRST], Ability::RiotShield { raise: true })]);
    let mode = |sim: &Sim| crate::riot_shield::mode(sim.object(FIRST).unwrap());
    ticks_until(&mut sim, 200, |sim| mode(sim) == Some(ShieldMode::Raised));
    let raised = sim.object(FIRST).unwrap().kind;
    assert_eq!(raised, ObjectKind::PeacekeeperShielded, "raised");
    paused(&mut sim, FIRST, false, |sim| {
        (sim.object(FIRST).unwrap().kind, mode(sim))
    });
    run(&mut sim, 20);
    assert_eq!(mode(&sim), Some(ShieldMode::Raised), "still raised");
}

/// A Drone Operator's purchase under way holds its frame in stasis, and adds its drone after the rest of its frames.
#[test]
fn a_purchase_holds_its_frame_in_stasis() {
    let empty = TestDef::unit(ObjectKind::DroneOperator, |unit| unit.stock.as_mut().unwrap().start = 0);
    let (_defs, mut sim) = game(
        Faction::Gdo,
        &[(ObjectKind::DroneOperator, Vec2::new(450.0, 700.0))],
        vec![empty],
    );
    step(&mut sim, vec![press(vec![FIRST], Ability::Buy)]);
    run(&mut sim, 5);
    let stock = |sim: &Sim| sim.object(FIRST).unwrap().stock.unwrap();
    let elapsed = |sim: &Sim| stock(sim).buying.unwrap().elapsed;
    let (before, total) = (elapsed(&sim), stock(&sim).buying.unwrap().total);
    assert!(before > 0 && stock(&sim).count == 0, "under way");
    paused(&mut sim, FIRST, false, stock);
    step(&mut sim, Vec::new());
    assert_eq!(elapsed(&sim), before + RATIO_ONE, "goes on");
    let rest = ticks_until(&mut sim, total, |sim| stock(sim).count == 1);
    assert_eq!(rest, total - before / RATIO_ONE - 1, "the rest of its frames");
}

/// Player 1's damaged Seeker, [`FIRST`], and a Recruit, [`NEXT`], at work repairing it: the Seeker's HP and the bank
/// once it is.
fn repairing() -> (Vec<TestDef>, Sim) {
    let units = [
        (ObjectKind::Seeker, Vec2::new(600.0, 700.0)),
        (ObjectKind::Recruit, Vec2::new(480.0, 700.0)),
    ];
    let (defs, mut sim) = game(Faction::Cults, &units, Vec::new());
    sim.object_mut(FIRST).unwrap().hp = Some(30.0);
    step(&mut sim, vec![order(P1, vec![NEXT], OrderKind::Repair(FIRST))]);
    let mut last = hp(&sim, FIRST);
    ticks_until(&mut sim, 200, |sim| {
        let gained = hp(sim, FIRST) > last;
        last = hp(sim, FIRST);
        gained
    });
    (defs, sim)
}

/// The Seeker's HP and player 1's bank, and whether the Recruit's current order still repairs it.
fn repair_state(sim: &Sim) -> (f32, u32, bool) {
    let current = sim.object(NEXT).unwrap().orders.as_ref().unwrap().current.as_ref();
    let repairs = current.is_some_and(|active| active.order.kind == OrderKind::Repair(FIRST));
    (hp(sim, FIRST), crystals(sim), repairs)
}

/// A repairer put in stasis beside its target has its Repair dropped: it repairs nothing, in its stasis or after.
#[test]
fn a_repairer_in_stasis_drops_its_repair() {
    let (_defs, mut sim) = repairing();
    let (hp_before, bank, _) = repair_state(&sim);
    sim.stasis(NEXT, TIME);
    while sim.stasis_of(NEXT).is_some() {
        step(&mut sim, Vec::new());
    }
    run(&mut sim, 8);
    assert_eq!(
        repair_state(&sim),
        (hp_before, bank, false),
        "nothing repaired, its Repair gone"
    );
}

/// `systems/mechanics/hp_restoration.md > Archetype: Repair (by a repairer)`, a target in stasis (Placeholder
/// (not in the design)): its
/// repairer's order stays on, but restores and costs nothing; it is repaired again after.
#[test]
fn a_vehicle_in_stasis_is_not_repaired() {
    let (_defs, mut sim) = repairing();
    paused(&mut sim, FIRST, false, repair_state);
    let (before, ..) = repair_state(&sim);
    step(&mut sim, Vec::new());
    assert!(hp(&sim, FIRST) > before, "repaired again");
}

/// `systems/mechanics/stasis.md > Rules`, a channel: a Disciple channelling Shroud put in
/// stasis ends its channel, its cloud lingering its time and then gone, and no cloud while it lasts; after it, the
/// Disciple is idle with its energy as at the cast, and channels again at a Shroud.
#[test]
fn stasis_breaks_a_shroud_channel() {
    let (_defs, mut sim) = game(
        Faction::Cults,
        &[(ObjectKind::Disciple, Vec2::new(450.0, 700.0))],
        Vec::new(),
    );
    sim.object_mut(FIRST).unwrap().energy = Some(crate::energy::units(150.0));
    step(&mut sim, vec![order(P1, vec![FIRST], OrderKind::Shroud)]);
    run(&mut sim, 5);
    let clouds = |sim: &Sim| {
        (sim.clouds().list().iter())
            .flat_map(|c| c.members.clone())
            .collect::<Vec<_>>()
    };
    assert!(clouds(&sim).iter().any(|m| m.id == FIRST && !m.lingers()), "channels");
    let energy = energy_of(&sim, FIRST);
    step(&mut sim, vec![cast_by(CASTER, FIRST)]);
    let cast = sim.tick;
    assert!(
        sim.object(FIRST).unwrap().orders.as_ref().unwrap().is_idle(),
        "the channel ended"
    );
    while sim.tick < cast + TIME - 1 {
        let members = clouds(&sim);
        assert!(members.iter().all(|m| m.lingers()), "no channel in stasis");
        let lingering = sim.tick - cast < crate::shroud::linger();
        assert_eq!(!members.is_empty(), lingering, "the linger, tick {}", sim.tick - cast);
        assert_eq!(energy_of(&sim, FIRST), energy, "its energy as at the cast");
        step(&mut sim, Vec::new());
    }
    assert_eq!(sim.stasis_of(FIRST), None, "released");
    assert!(
        sim.object(FIRST).unwrap().orders.as_ref().unwrap().is_idle(),
        "idle after"
    );
    step(&mut sim, vec![order(P1, vec![FIRST], OrderKind::Shroud)]);
    assert!(
        clouds(&sim).iter().any(|m| m.id == FIRST && !m.lingers()),
        "channels again"
    );
}
