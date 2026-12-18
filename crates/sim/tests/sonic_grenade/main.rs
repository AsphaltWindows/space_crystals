//! The Grenadier's Sonic Grenade in play (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`), with its
//! own numbers, through the gate: thrown at a point within its grenade's Range, walking into range first, it flies as
//! the Grenadier's grenade does and bursts where aimed, slowing every infantry unit round that point, whoever owns it
//! (`systems/mechanics/energy_and_effects.md > Timed effects (buffs and debuffs)`, `systems/combat.md > AttackSpeed`);
//! its one charge (`refusals.rs`), rearmed at a Vault (`vault.rs`). Its Tech gate, which only a test ruleset switches
//! on, is in `tests/rules/sonic_grenade.rs`.
//!
//! Every test runs under the invariants of `TestSim`, on 24 × 12 open tiles (`vault.rs`'s on 64 × 24, with a
//! Tunnel), auto-targeting off.

mod refusals;
mod spared;
mod vault;

use sc_sim::buffs::BuffKind;
use sc_sim::defs::{AreaAbility, AttackAttrs};
use sc_sim::shape::Shape;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, SpawnAt, Target, Tick, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const GRENADIER: ObjectKind = ObjectKind::Grenadier;
/// Heavy infantry.
const GUARD: ObjectKind = ObjectKind::Guard;
/// A vehicle.
const SHADEBRINGER: ObjectKind = ObjectKind::Shadebringer;
const SONIC: AreaAbility = AreaAbility::SonicGrenade;
/// `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`: its slow's time, frames.
const SLOW: Tick = 160;
/// Player 1's thrower, at [`FROM`].
const THROWER: ObjectId = ObjectId(1);
const FROM: Vec2 = Vec2::new(200.0, 320.0);
/// The point aimed at: 240 su east of [`FROM`], inside the grenade's Range of 5 grid units.
const AT: Vec2 = Vec2::new(440.0, 320.0);

/// The game: player 1's Grenadier at [`FROM`] (id 1), then `units` (kind, owner, position) by id from 2, then player
/// 1's Vault, finished, on tiles (0, 0) to (1, 1), which the grenade needs
/// (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`), spawned in tick 1; run to tick 1.
fn game(units: &[(ObjectKind, PlayerId, Vec2)]) -> TestSim {
    let mut t = ScenarioBuilder::new(&"........................\n".repeat(12)).start();
    t.without_auto_targeting().spawn_unit_at(1, GRENADIER, P1, FROM);
    for &(kind, owner, at) in units {
        t.spawn_unit_at(1, kind, owner, at);
    }
    t.debug_at(1, vault(TilePos::new(0, 0)));
    t.grant_at(1, P1, sc_sim::defs::Tech::StasisShield);
    t.run_until(1);
    t
}

/// Spawns player 1's Vault, finished, its top-left tile at `at`.
fn vault(at: TilePos) -> DebugCommand {
    DebugCommand::Spawn {
        kind: ObjectKind::Vault,
        owner: Some(P1),
        at: SpawnAt::Tile(at),
        orientation: Default::default(),
    }
}

fn throw(casters: &[ObjectId], at: Vec2) -> Command {
    Command::Cast {
        casters: casters.to_vec(),
        ability: SONIC,
        at,
    }
}

/// The grenades launched so far: (tick, thrower, from, to, lands_at).
fn launches(t: &TestSim) -> Vec<(Tick, ObjectId, Vec2, Vec2, Tick)> {
    let launch = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::ProjectileLaunched {
            shooter,
            from,
            to,
            lands_at,
            ..
        } => Some((*tick, shooter, from, to, lands_at)),
        _ => None,
    };
    t.events().iter().filter_map(launch).collect()
}

/// The bursts so far: (tick, thrower, centre).
fn bursts(t: &TestSim) -> Vec<(Tick, ObjectId, Vec2)> {
    let burst = |(tick, e): &(Tick, SimEvent)| match *e {
        SimEvent::Cast {
            caster,
            ability: SONIC,
            at,
            ..
        } => Some((*tick, caster, at)),
        _ => None,
    };
    t.events().iter().filter_map(burst).collect()
}

/// Runs until the next grenade lands, at most 400 ticks, and returns the tick it burst in.
fn until_burst(t: &mut TestSim) -> Tick {
    let before = bursts(t).len();
    for _ in 0..400 {
        t.step();
        if let Some(&(tick, _, _)) = bursts(t).get(before) {
            return tick;
        }
    }
    panic!("no burst in 400 ticks\n{}", t.ascii(None));
}

/// Unit `id`'s buffs: (kind, the first tick it no longer works in).
fn buffs(t: &TestSim, id: ObjectId) -> Vec<(BuffKind, Tick)> {
    let o = t.sim().object(id).unwrap_or_else(|| panic!("no unit {id:?}"));
    o.buffs.iter().map(|b| (b.ability, b.until)).collect()
}

/// The slow, until `until`.
fn slowed(until: Tick) -> Vec<(BuffKind, Tick)> {
    vec![(BuffKind::Area(SONIC), until)]
}

/// Unit `id`'s top speed and attack cycle now (`Object::max_speed`, `combat::cycling_weapon`): its AimDuration,
/// FiringDuration, CooldownDuration and ReloadDuration, frames.
fn speeds(t: &TestSim, id: ObjectId) -> (f32, u32) {
    let o = t.sim().object(id).unwrap_or_else(|| panic!("no unit {id:?}"));
    let research = t.sim().research();
    let attrs: AttackAttrs = sc_sim::combat::cycling_weapon(o, research).expect("armed");
    let cycle = attrs.aim_ticks + attrs.firing_ticks + attrs.cooldown_ticks + attrs.reload_ticks;
    (o.max_speed(research), cycle)
}

/// `(speed, cycle)` slowed: movement × 0.6, the attack cycle × 1.5.
fn slow((speed, cycle): (f32, u32)) -> (f32, u32) {
    (speed * 0.6, (cycle as f32 * 1.5).round() as u32)
}

#[track_caller]
fn assert_speeds(t: &TestSim, id: ObjectId, expected: (f32, u32)) {
    let (speed, cycle) = speeds(t, id);
    assert!(
        (speed - expected.0).abs() < 1e-3,
        "{id:?}: speed {speed}, not {}",
        expected.0
    );
    assert_eq!(cycle, expected.1, "{id:?}'s attack cycle");
}

/// A throw at a clump of player 2's infantry 240 su away: a Grenadier (2) and a Guard (3), heavy infantry, 20 su
/// either side of the point. The thrower doesn't move: its grenade leaves in the tick of the command, from where it
/// stands, at its grenade's 16 su a tick, and bursts 15 ticks later, without a blast. From then on both move at 60% of
/// their speed and fire 1.5 times slower (the Grenadier's cycle of 80 is 120), until 160 frames on; then they recover.
#[test]
fn a_burst_slows_a_clump_of_enemy_infantry_for_160_frames() {
    let (grenadier, guard) = (ObjectId(2), ObjectId(3));
    let mut t = game(&[
        (GRENADIER, P2, AT - Vec2::new(20.0, 0.0)),
        (GUARD, P2, AT + Vec2::new(20.0, 0.0)),
    ]);
    let bare = [speeds(&t, grenadier), speeds(&t, guard)];
    assert_eq!(bare[0].1, 80);
    t.at(2, P1, throw(&[THROWER], AT));
    let burst = until_burst(&mut t);
    assert_eq!(launches(&t), [(2, THROWER, FROM, AT, 2 + 15)], "15 ticks at 16 su");
    assert_eq!(bursts(&t), [(burst, THROWER, AT)]);
    assert_eq!(burst, 17);
    assert!(!(t.events().iter()).any(|(_, e)| matches!(e, SimEvent::Blast { .. } | SimEvent::Hit { .. })));
    let until = burst + SLOW;
    for (unit, bare) in [grenadier, guard].into_iter().zip(bare) {
        assert_eq!(buffs(&t, unit), slowed(until), "{unit:?}");
        assert_speeds(&t, unit, slow(bare));
    }
    assert_eq!(slow(bare[0]).1, 120);
    // The burst's tick is the first of its 160 and `until - 1` the last: the slow ends after it, as Inspire's does.
    t.run_until(until - 2);
    for (unit, bare) in [grenadier, guard].into_iter().zip(bare) {
        assert_speeds(&t, unit, slow(bare));
    }
    t.step();
    for (unit, bare) in [grenadier, guard].into_iter().zip(bare) {
        assert_eq!(buffs(&t, unit), [], "{unit:?}: over at {until}");
        assert_speeds(&t, unit, bare);
    }
}

/// The circle's units, whoever owns them, and only infantry: player 2's Shadebringer, a vehicle (2), at the point,
/// isn't slowed; player 1's own Grenadier (3) beside it is, the thrower being one more unit to it; player 2's Guard
/// (4), 60 su north of it (inside the circle by 4: the grenade bursts 15 ticks after it leaves, so a walk out must be
/// short), walks off east as the grenade leaves and is clear of the 64 su circle when it bursts: not slowed. The
/// thrower, far from its burst, isn't.
#[test]
fn vehicles_are_spared_own_infantry_slowed_and_a_walker_out_escapes() {
    let (vehicle, own, walker) = (ObjectId(2), ObjectId(3), ObjectId(4));
    let mut t = game(&[
        (SHADEBRINGER, P2, AT),
        (GRENADIER, P1, AT + Vec2::new(0.0, -40.0)),
        (GUARD, P2, AT + Vec2::new(0.0, 60.0)),
    ]);
    t.at(2, P1, throw(&[THROWER], AT));
    let away = Target::Point(Vec2::new(1400.0, 360.0));
    t.order_at(2, P2, &[walker], OrderKind::Move(away), false);
    let burst = until_burst(&mut t);
    assert_eq!(buffs(&t, own), slowed(burst + SLOW));
    assert_eq!(buffs(&t, vehicle), [], "a vehicle");
    let pos = t.sim().object(walker).expect("alive").pos;
    assert!(pos.distance(AT) > 64.0, "clear of the circle: {pos}");
    assert_eq!(buffs(&t, walker), [], "walked out");
    assert_eq!(buffs(&t, THROWER), []);
}

/// Two bursts on the same unit: player 1's second Grenadier (2), beside the first, throws its own 80 ticks after the
/// first at the same point, where player 2's Guard (3) stands. Its burst restarts the slow, 160 frames from it, one
/// slow still, its speed 60% of its own, not 36%.
#[test]
fn a_second_burst_restarts_the_slow_and_never_deepens_it() {
    let (second, guard) = (ObjectId(2), ObjectId(3));
    let mut t = game(&[(GRENADIER, P1, FROM + Vec2::new(0.0, 40.0)), (GUARD, P2, AT)]);
    let bare = speeds(&t, guard);
    t.at(2, P1, throw(&[THROWER], AT));
    t.at(82, P1, throw(&[second], AT));
    let first = until_burst(&mut t);
    assert_eq!(buffs(&t, guard), slowed(first + SLOW));
    let again = until_burst(&mut t);
    assert!(again > first + 60 && again < first + SLOW, "{first} then {again}");
    assert_eq!(buffs(&t, guard), slowed(again + SLOW), "restarted, one slow");
    assert_speeds(&t, guard, slow(bare));
    t.run_until(first + SLOW);
    assert_eq!(buffs(&t, guard), slowed(again + SLOW), "outlasts the first");
}

/// Out of range: a throw at a point 9 grid units east. The Grenadier walks east, throws as soon as the point is within
/// its grenade's Range of 5 grid units of its edge, from there, and stops; the grenade bursts at the point.
#[test]
fn out_of_range_the_grenadier_walks_into_range_then_throws() {
    let at = FROM + Vec2::new(576.0, 0.0);
    let mut t = game(&[]);
    t.at(2, P1, throw(&[THROWER], at));
    let burst = until_burst(&mut t);
    let [(tick, thrower, from, to, lands_at)] = launches(&t)[..] else {
        panic!("one launch: {:?}", launches(&t));
    };
    assert_eq!((thrower, to, lands_at), (THROWER, at, burst));
    assert!(tick > 2 + 60, "it walked first: {tick}");
    // Range from the thrower's edge to the point (`systems/combat.md > Range Measurement`).
    let gap = Shape::silhouette(GRENADIER, from, 0.0).distance_to(at);
    assert!(
        from.x > FROM.x + 200.0 && gap <= 320.0,
        "thrown from within range: {from}, {gap} su off"
    );
    assert_eq!(bursts(&t), [(burst, THROWER, at)]);
    let stood = t.sim().object(THROWER).expect("alive").pos;
    t.run(20);
    assert_eq!(t.sim().object(THROWER).expect("alive").pos, stood, "stopped");
}

/// Player 1 completes Concussive Charges in tick `tick` (`factions/syndicate/structures/chemical_plant.md > Research`).
fn concussive(t: &mut TestSim, tick: Tick) {
    let command = DebugCommand::CompleteResearch {
        player: P1,
        tech: sc_sim::Tech::ConcussiveCharges,
    };
    t.debug_at(tick, command);
}

/// A Guard of player 2's whose centre is 90 su from the burst is outside the 64 su circle, and inside the 96 su one
/// that Concussive Charges gives: slowed after the tech, not before. A grenade thrown before the tech completes and
/// bursting after it uses the wider circle.
#[test]
fn concussive_charges_widen_the_circle_to_96_su_at_the_burst() {
    let guard = ObjectId(2);
    for (tech_at, throw_at, slowed_at_burst) in [(None, 3, false), (Some(2), 3, true), (Some(12), 2, true)] {
        let mut t = game(&[(GUARD, P2, AT + Vec2::new(90.0, 0.0))]);
        if let Some(tick) = tech_at {
            concussive(&mut t, tick);
        }
        t.at(throw_at, P1, throw(&[THROWER], AT));
        let burst = until_burst(&mut t);
        assert!(tech_at.is_none_or(|tick| tick < burst), "the tech is in by the burst");
        let expected = if slowed_at_burst { slowed(burst + SLOW) } else { vec![] };
        assert_eq!(buffs(&t, guard), expected, "tech {tech_at:?}, thrown in {throw_at}");
    }
}
