//! `systems/mechanics/damage_ramp.md`: the tests give attacks a ramp with a cap, [`CAPPED`] (Placeholder (not in the
//! design: no type of the design has a cap, which the ramp supports): Damage 6, one hit every 8 ticks, 1.2 more a hit
//! up to 18), and the Lancer and the Demolisher their own. The sequence alone ([`Bench`]: range, vision and the
//! turret's arc), then the whole sim (`defs::test_defs`: the orders, deaths and saves).

use std::collections::BTreeMap;

use glam::Vec2;

use super::*;
use crate::combat::phases::{Volley, run};
use crate::defs::test_defs::TestDef;
use crate::defs::{
    Armor, AttackAttrs, AttackType, FullyConnectedSubtype, ObjectKind, TargetDomain, TargetType, TurretAttrs,
};
use crate::events::SimEvent;
use crate::ids::PlayerId;
use crate::map::Map;
use crate::math::PI;
use crate::object::Object;
use crate::orders::{OrderKind, Target};
use crate::sim::Sim;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::vision::Vision;

const ME: ObjectId = ObjectId(1);
const FOE: ObjectId = ObjectId(2);
const OTHER: ObjectId = ObjectId(3);
const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const CAPPED: RampDef = RampDef {
    step: 1.2,
    cap: Some(18.0),
};

/// The capped attack, Range 4, its cycle `reload + 4` ticks long.
fn attack(reload: u32) -> AttackAttrs {
    AttackAttrs {
        attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
        target_domain: TargetDomain::Ground,
        target_type: TargetType::SingleTarget,
        damage: 6.0,
        range: 4.0,
        aim_ticks: 2,
        firing_ticks: 1,
        cooldown_ticks: 1,
        reload_ticks: reload,
        ramp: Some(CAPPED),
        ..AttackAttrs::BASE
    }
}

/// The `n`th hit on one target (from 1), before armour: 6 + 1.2 × (n − 1), at most 18.
fn nth(n: u32) -> f32 {
    (6.0 + 1.2 * (n - 1) as f32).min(18.0)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

/// The sequence of a Peacekeeper of `P1` (`ME`) facing east, with [`attack`], engaging the neutral Guard `FOE` 100 su
/// east; another, `OTHER`, stands 100 su south. Each tick takes a new snapshot, so a test may move them.
struct Bench {
    map: Map,
    objects: BTreeMap<ObjectId, Object>,
    attrs: AttackAttrs,
    state: AttackState,
    facing: f32,
    tick: u32,
    /// The next tick, `P1` sees nothing.
    blind: bool,
}

impl Bench {
    fn new(attrs: AttackAttrs) -> Self {
        let at = Vec2::new(300.0, 300.0);
        let mut objects = BTreeMap::new();
        for o in [
            Object::new(ME, ObjectKind::Peacekeeper, Some(P1), at),
            Object::new(FOE, ObjectKind::Guard, None, at + Vec2::new(100.0, 0.0)),
            Object::new(OTHER, ObjectKind::Guard, None, at + Vec2::new(0.0, 100.0)),
        ] {
            objects.insert(o.id, o);
        }
        let mut state = AttackState::default();
        state.engage(Some(FOE));
        Self {
            map: Map::new(16, 16),
            objects,
            attrs,
            state,
            facing: 0.0,
            tick: 0,
            blind: false,
        }
    }

    /// One tick: the hit that landed, if any, before armour.
    fn step(&mut self) -> Option<(ObjectId, f32)> {
        self.tick += 1;
        let mut vision = Vision::new(&self.map, [P1]);
        if !std::mem::take(&mut self.blind) {
            vision.update(
                &self.map,
                self.objects.values(),
                self.tick,
                &crate::tech_effects::TechEffects::NONE,
            );
        }
        let targets = Targets::snapshot(&self.map, &self.objects, &vision, crate::augmentation::Research::NONE);
        let shooter = Shooter::new(&self.map, &self.objects[&ME], &self.attrs, vision.player(P1), 0.0);
        let mut volley = Volley::new(self.tick, false);
        let (state, facing) = (&mut self.state, &mut self.facing);
        run(state, facing, &shooter, &targets, &mut volley, &mut Vec::new());
        volley.hits.first().map(|hit| (hit.target, hit.damage))
    }

    /// The next `n` hits, each with its tick.
    fn hits(&mut self, n: usize) -> Vec<(u32, ObjectId, f32)> {
        let mut hits = Vec::new();
        while hits.len() < n {
            assert!(self.tick < 2000, "too few hits");
            if let Some((target, damage)) = self.step() {
                hits.push((self.tick, target, damage));
            }
        }
        hits
    }

    /// The damage of the next hit.
    fn next(&mut self) -> f32 {
        self.hits(1)[0].2
    }

    /// Hits until the ramp is past its start.
    fn climb(&mut self) {
        self.hits(3);
        assert!(self.state.ramp.is_some());
    }

    fn pos(&mut self, id: ObjectId) -> &mut Vec2 {
        &mut self.objects.get_mut(&id).unwrap().pos
    }
}

/// Each hit on the target deals the start plus one step for each hit before it: the capped attack's 6, 7.2, 8.4 … up to
/// 18 (the 11th hit); a faster attack lands the same hits sooner.
#[test]
fn the_hits_climb_with_each_hit_to_the_cap() {
    let hits = Bench::new(attack(4)).hits(14);
    let first = hits[0].0;
    let damage: Vec<f32> = hits.iter().map(|hit| hit.2).collect();
    assert_eq!(damage[0], 6.0);
    for (k, hit) in hits.iter().enumerate() {
        assert_eq!(hit.0 - first, 8 * k as u32, "one hit every 8 ticks");
        assert!(close(hit.2, nth(k as u32 + 1)), "{damage:?}");
    }
    assert!(close(damage[5], 12.0));
    assert_eq!(&damage[10..], [18.0; 4]);
    let fast = Bench::new(attack(0)).hits(14);
    assert_eq!(fast[1].0 - fast[0].0, 4, "one hit every 4 ticks");
    for (k, hit) in fast.iter().enumerate() {
        assert!(close(hit.2, nth(k as u32 + 1)));
    }
    assert_eq!(fast[10].0 - fast[0].0, 40, "the cap at its 11th hit, 40 ticks in");
    assert_eq!(fast[10].2, 18.0);
}

/// `systems/combat.md > DamageCalculation`: armour applies to the ramped damage.
#[test]
fn armour_applies_to_the_ramped_damage() {
    let _defs = sim_defs(3.0, 1000.0);
    let mut t = scene();
    t.order_at(2, P1, &[ME], OrderKind::Attack(FOE), false);
    let damage: Vec<f32> = (0..12).map(|_| next_hit(&mut t).1).collect();
    assert_eq!(damage[0], 3.0);
    assert_eq!(damage[11], 15.0);
}

/// A, then B, then A again: each starts from the start.
#[test]
fn another_target_resets_the_ramp() {
    let mut b = Bench::new(attack(4));
    b.climb();
    b.state.engage(Some(OTHER));
    assert_eq!(b.state.ramp, None);
    let hits = b.hits(2);
    assert_eq!((hits[0].1, hits[0].2), (OTHER, 6.0));
    b.state.engage(Some(FOE));
    assert_eq!(b.hits(1)[0].1, FOE);
    assert_eq!(b.state.ramp.map(|ramp| ramp.target), Some(FOE));
    assert_eq!(b.hits(1)[0].2, nth(2));
}

/// `systems/controls/command_behaviors.md > AttackingObject` 2: the target out of range, or out of its owner's sight,
/// for a tick: the next hit, once it is back, deals the start.
#[test]
fn leaving_range_or_vision_resets_the_ramp() {
    for out_of_sight in [false, true] {
        let mut b = Bench::new(attack(4));
        b.climb();
        let x = b.objects[&FOE].pos.x;
        if out_of_sight {
            b.blind = true;
        } else {
            b.pos(FOE).x += 600.0;
        }
        b.step();
        assert_eq!(b.state.ramp, None, "out of sight: {out_of_sight}");
        b.pos(FOE).x = x;
        assert_eq!(b.next(), 6.0);
        assert!(close(b.next(), nth(2)));
    }
}

/// The target destroyed (the removal path), then another: its first hit deals the start.
#[test]
fn the_target_s_removal_resets_the_ramp() {
    let mut b = Bench::new(attack(4));
    b.climb();
    b.objects.remove(&FOE);
    b.state.forget(&[FOE]);
    assert_eq!(b.state.ramp, None);
    b.state.engage(Some(OTHER));
    let hit = b.hits(1)[0];
    assert_eq!((hit.1, hit.2), (OTHER, 6.0));
}

/// The Peacekeeper given a turret of TurnAngle 60°, locked on `FOE`.
fn turreted() -> (TestDef, Bench) {
    turreted_with(attack(4))
}

fn turreted_with(attrs: AttackAttrs) -> (TestDef, Bench) {
    let def = TestDef::unit(ObjectKind::Peacekeeper, |unit| {
        unit.turret = Some(TurretAttrs {
            turn_angle: PI / 3.0,
            turn_rate: 0.2,
        })
    });
    let mut b = Bench::new(attrs);
    b.state.lock(Some(FOE));
    (def, b)
}

/// A unit's attack as its def has it, with its owner's Energy Weapons at `level`
/// (`crate::combat::upgrades::raised`: the bonus is added to the Damage the ramp starts from).
fn built(kind: ObjectKind, level: u8) -> AttackAttrs {
    let attrs = kind.def().unit.as_ref().unwrap().attack.unwrap();
    let lines = crate::augmentation::LineLevels::NONE.with(crate::defs::ResearchLine::EnergyWeapons, level);
    crate::combat::upgrades::raised(attrs, lines)
}

/// The Lancer's hits before armour, `n` of them (damage only).
fn lancer_hits(b: &mut Bench, n: usize) -> Vec<f32> {
    b.hits(n).iter().map(|hit| hit.2).collect()
}

/// `systems/mechanics/damage_ramp.md > Rules` and `factions/colonists/units/lancer.md`: 1, 2, 3 … a hit at any
/// distance within the Range (the first term 1, the step 1), and 1 again once the target leaves the turret's arc.
#[test]
fn a_lancer_s_hits_do_one_two_three_at_any_distance_and_start_again_out_of_the_arc() {
    let (_def, mut b) = turreted_with(built(ObjectKind::Lancer, 0));
    let mut damage = Vec::new();
    for (k, x) in [70.0, 100.0, 130.0, 100.0, 70.0, 130.0].into_iter().enumerate() {
        b.pos(FOE).x = 300.0 + x;
        damage.extend(lancer_hits(&mut b, 1));
        assert_eq!(damage[k], k as f32 + 1.0, "{damage:?}");
    }
    b.facing = PI / 2.0;
    b.step();
    assert_eq!(b.state.ramp, None, "out of the arc");
    b.facing = 0.0;
    assert_eq!(lancer_hits(&mut b, 3), [1.0, 2.0, 3.0]);
}

/// The Lancer's Energy Weapons at level 1 start its ramp at 2: 2, 3, 4 …
#[test]
fn a_lancer_with_energy_weapons_starts_higher() {
    let mut b = Bench::new(built(ObjectKind::Lancer, 1));
    assert_eq!(lancer_hits(&mut b, 4), [2.0, 3.0, 4.0, 5.0]);
}

/// A Lancer's ramp has no cap, on a unit or a structure (the hit counted, before armour): its 40th hit does 40.
#[test]
fn a_lancer_has_no_ceiling() {
    let mut b = Bench::new(built(ObjectKind::Lancer, 0));
    assert_eq!(lancer_hits(&mut b, 40)[39], 40.0);
}

/// `factions/colonists/units/lancer.md > AttackAttributes`: its hits are three quarters of a second apart.
#[test]
fn a_lancer_s_beam_hits_every_three_quarters_of_a_second() {
    let mut b = Bench::new(built(ObjectKind::Lancer, 0));
    let hits = b.hits(4);
    for pair in hits.windows(2) {
        assert_eq!(pair[1].0 - pair[0].0, crate::units::secs(0.75));
    }
}

/// The Demolisher's damage rises hit by hit on one target, 2, 4, 6, and is back at its start once the target left the
/// arc.
#[test]
fn a_demolisher_s_damage_rises_and_goes_back_to_its_start_out_of_the_arc() {
    let (_def, mut b) = turreted_with(built(ObjectKind::Demolisher, 0));
    assert_eq!(lancer_hits(&mut b, 3), [2.0, 4.0, 6.0]);
    b.facing = PI / 2.0;
    b.step();
    b.facing = 0.0;
    assert_eq!(lancer_hits(&mut b, 1), [2.0]);
}

/// An attack-speed buff brings the capped attack's hits sooner, not larger: the cap at the same 11th hit, in fewer
/// ticks.
#[test]
fn an_attack_speed_buff_reaches_the_cap_in_fewer_ticks_after_the_same_hits() {
    let base = attack(4);
    let fast = crate::combat::attack_speed::frames(&base, crate::combat::attack_speed::SpeedFactor::percent(100));
    let (slow, quick) = (Bench::new(base).hits(12), Bench::new(fast).hits(12));
    let at_cap = |hits: &[(u32, ObjectId, f32)]| hits.iter().position(|hit| hit.2 >= 18.0).unwrap();
    assert_eq!(at_cap(&slow), at_cap(&quick), "the same hit");
    let ticks = |hits: &[(u32, ObjectId, f32)]| hits[at_cap(hits)].0 - hits[0].0;
    assert!(
        ticks(&quick) < ticks(&slow),
        "{} against {}",
        ticks(&quick),
        ticks(&slow)
    );
}

/// Energy Weapons level 2, at +1 a level, start the capped attack's ramp at 8, a step more a hit (1.2), never past its
/// cap of 18.
#[test]
fn energy_weapons_start_a_capped_ramp_higher_and_it_stops_at_its_cap() {
    let upgrade = Some(crate::defs::WeaponUpgrade {
        line: crate::defs::ResearchLine::EnergyWeapons,
        per_level: 1.0,
    });
    let lines = crate::augmentation::LineLevels::NONE.with(crate::defs::ResearchLine::EnergyWeapons, 2);
    let mut b = Bench::new(crate::combat::upgrades::raised(
        AttackAttrs { upgrade, ..attack(4) },
        lines,
    ));
    let damage = lancer_hits(&mut b, 12);
    for (k, d) in damage.iter().enumerate() {
        assert!(close(*d, (8.0 + 1.2 * k as f32).min(18.0)), "{damage:?}");
    }
    assert_eq!(damage[11], 18.0);
}

/// `systems/mechanics/damage_ramp.md > Rules`: the target out of the turret's arc, in range, for a tick, even as the
/// hull turns back: the next hit deals the start. Kept in the arc while the unit drives and turns a little, it
/// climbs on.
#[test]
fn the_turret_s_arc_holds_the_ramp() {
    let (_def, mut b) = turreted();
    b.climb();
    b.facing = PI / 2.0;
    b.step();
    assert_eq!(b.state.ramp, None, "out of the arc");
    b.facing = 0.0;
    assert_eq!(b.next(), 6.0);
    let mut n = 1;
    for k in 0..12 {
        b.pos(ME).y += 2.0;
        b.facing = if k % 2 == 0 { 0.1 } else { -0.1 };
        if let Some((_, damage)) = b.step() {
            n += 1;
            assert!(close(damage, nth(n)));
        }
    }
    assert!(n > 1, "it hit while it drove");
    assert_eq!(b.state.ramp.map(|ramp| ramp.hits), Some(n), "held while it drives");
}

/// A mode change keeping the weapon (`AttackCapability::on_change_kind`) ends the ramp, and keeps the rest.
#[test]
fn a_mode_change_resets_the_ramp() {
    use crate::sim::capabilities::{Capability, KindChange};
    let mut b = Bench::new(attack(4));
    b.climb();
    let mut o = b.objects[&ME].clone();
    o.attack = Some(b.state.clone());
    let mut fresh = o.clone();
    let change = KindChange {
        from: o.kind,
        to: o.kind,
        tick: b.tick,
    };
    crate::combat::AttackCapability.on_change_kind(&mut o, &mut fresh, &change);
    let attack = o.attack.unwrap();
    assert_eq!(attack.ramp, None);
    assert_eq!(attack.target, Some(FOE));
}

// The whole sim: the Guard of `P1` (`ME`) with the capped attack, and two Peacekeepers of `P2` 1 grid unit away,
// `FOE` to the east and `OTHER` to the south.

/// The Guard's attack, and Peacekeepers of PointArmor `armor` and `hp` HP.
fn sim_defs(armor: f32, hp: f32) -> (TestDef, TestDef) {
    let mut target = ObjectKind::Peacekeeper.def().clone();
    (target.max_hp, target.armor) = (Some(hp), Armor { point: armor });
    (
        TestDef::unit(ObjectKind::Guard, |unit| unit.attack = Some(attack(4))),
        TestDef::set(target),
    )
}

/// The round Guard's radius and the round Peacekeeper's, and a grid unit.
const APART: f32 = (crate::defs::HEAVY_INFANTRY_DIAMETER + crate::defs::LIGHT_INFANTRY_DIAMETER) / 2.0 + 64.0;
const FROM: Vec2 = Vec2::new(300.0, 300.0);

fn scene() -> TestSim {
    let mut t = ScenarioBuilder::new(&format!("{}\n", "................\n".repeat(12))).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, P1, FROM)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, FROM + Vec2::new(APART, 0.0))
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, FROM + Vec2::new(0.0, APART));
    t
}

/// Runs to the Guard's next hit: its target and the damage it took.
fn next_hit(t: &mut TestSim) -> (ObjectId, f32) {
    let start = t.events().len();
    loop {
        assert!(t.sim().tick() < 1000, "it never hit\n{}", t.ascii(None));
        t.step();
        let hit = t.events()[start..].iter().find_map(|(_, e)| match *e {
            SimEvent::Hit {
                attacker: ME,
                target,
                damage,
                ..
            } => Some((target, damage)),
            _ => None,
        });
        if let Some(hit) = hit {
            return hit;
        }
    }
}

/// The Guard's ramp, as the sim holds it.
fn ramp_of(t: &TestSim) -> Option<Ramp> {
    t.sim().object(ME).unwrap().attack.as_ref().unwrap().ramp
}

/// Attacks `FOE` for 4 hits, then is given `then` at the next tick.
fn after_climb(then: OrderKind) -> TestSim {
    let mut t = scene();
    t.order_at(2, P1, &[ME], OrderKind::Attack(FOE), false);
    for _ in 0..4 {
        next_hit(&mut t);
    }
    assert!(ramp_of(&t).is_some());
    let now = t.sim().tick();
    t.order_at(now + 1, P1, &[ME], then, false);
    t
}

/// Stop, a Move and an Attack on another target end the attack: back on `FOE`, its first hit deals the start.
#[test]
fn an_order_that_ends_the_attack_resets_the_ramp() {
    let _defs = sim_defs(0.0, 1000.0);
    for then in [
        OrderKind::Stop,
        OrderKind::Move(Target::Point(FROM + Vec2::new(0.0, -20.0))),
        OrderKind::Attack(OTHER),
    ] {
        let mut t = after_climb(then);
        t.step();
        t.step();
        assert!(ramp_of(&t).is_none_or(|ramp| ramp.target != FOE), "{then:?}");
        if then == OrderKind::Attack(OTHER) {
            assert_eq!(next_hit(&mut t), (OTHER, 6.0));
        }
        let now = t.sim().tick();
        t.order_at(now + 1, P1, &[ME], OrderKind::Attack(FOE), false);
        assert_eq!(next_hit(&mut t), (FOE, 6.0), "{then:?}");
    }
}

/// An Attack on the target held keeps the ramp.
#[test]
fn keeping_the_target_keeps_the_ramp() {
    let _defs = sim_defs(0.0, 1000.0);
    let mut t = after_climb(OrderKind::Attack(FOE));
    let hits = ramp_of(&t).unwrap().hits;
    assert!(next_hit(&mut t).1 > 6.0);
    assert_eq!(ramp_of(&t).unwrap().hits, hits + 1);
}

/// `systems/mechanics/damage_ramp.md > Rules` (not a reset): an AttackMove past `FOE`, which holds its ground
/// unarmed within the Guard's Range on the way, acquires it and keeps attacking it: the hits climb by the step.
#[test]
fn an_attack_move_that_keeps_its_target_keeps_the_ramp() {
    let _guard = TestDef::unit(ObjectKind::Guard, |unit| unit.attack = Some(attack(4)));
    let mut target = ObjectKind::Peacekeeper.def().clone();
    (target.max_hp, target.armor) = (Some(1000.0), Armor { point: 0.0 });
    target.unit.as_mut().unwrap().attack.as_mut().unwrap().damage = 0.0;
    let _target = TestDef::set(target);
    let mut t = ScenarioBuilder::new(&"................\n".repeat(12)).start();
    t.spawn_unit_at(1, ObjectKind::Guard, P1, FROM)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, FROM + Vec2::new(APART, 0.0))
        .order_at(2, P2, &[FOE], OrderKind::Hold, false)
        .order_at(2, P1, &[ME], OrderKind::AttackMove(FROM + Vec2::new(500.0, 0.0)), false);
    let hits: Vec<(u32, ObjectId, f32)> = (0..12)
        .map(|_| {
            let (target, damage) = next_hit(&mut t);
            (t.sim().tick(), target, damage)
        })
        .collect();
    for (k, &(_, target, damage)) in hits.iter().enumerate() {
        assert_eq!(target, FOE);
        assert!(close(damage, nth(k as u32 + 1)), "{hits:?}");
    }
    assert_eq!(hits[11].2, 18.0, "{hits:?}");
}

/// `FOE` dies; the queued Attack on `OTHER` starts from the start.
#[test]
fn a_destroyed_target_s_successor_starts_from_one() {
    let _defs = sim_defs(0.0, 25.0);
    let mut t = scene();
    t.order_at(2, P1, &[ME], OrderKind::Attack(FOE), false)
        .order_at(2, P1, &[ME], OrderKind::Attack(OTHER), true);
    for _ in 0..4 {
        assert_eq!(next_hit(&mut t).0, FOE);
    }
    assert!(t.sim().object(FOE).is_none(), "dead after 4 hits");
    assert_eq!(next_hit(&mut t), (OTHER, 6.0));
}

/// Saved and loaded mid-ramp: the same state, the same hash, and the same game on.
#[test]
fn a_ramp_survives_a_save() {
    let _defs = sim_defs(0.0, 1000.0);
    let mut t = scene();
    t.order_at(2, P1, &[ME], OrderKind::Attack(FOE), false);
    for _ in 0..4 {
        next_hit(&mut t);
    }
    assert!(ramp_of(&t).is_some());
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(t.sim()).unwrap()).unwrap();
    assert_eq!(&loaded, t.sim());
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    for _ in 0..24 {
        t.step();
        loaded.step(t.replay().inputs.last().unwrap());
        assert_eq!(loaded.state_hash(), t.sim().state_hash());
    }
}

/// A toggle's press (`patches::switch`, the Shadebringer's Sludge) is a mode change: it ends the ramp.
#[test]
fn a_toggle_resets_the_ramp() {
    let mut o = Object::new(ME, ObjectKind::Shadebringer, Some(P1), Vec2::ZERO);
    o.attack = Some(AttackState {
        ramp: Some(Ramp { target: FOE, hits: 1 }),
        ..AttackState::default()
    });
    crate::patches::switch(&mut o, crate::defs::PatchKind::Sludge, true);
    assert_eq!(o.attack.unwrap().ramp, None);
}

// The whole sim with the Demolisher's own beam: `ME` a Demolisher of `P1`, `FOE` a Peacekeeper of `P2` that outlives
// its 30 hits.

/// The Demolisher (`ME`) facing east, at Energy Weapons `level`, ordered to attack a Peacekeeper (`FOE`) 4 grid units
/// east of it, whose PointArmor is 0 and HP 2000 (Placeholder (not in the design: a target that outlives 30 hits)).
fn demolisher_scene(level: u8) -> (TestDef, TestSim) {
    let mut target = ObjectKind::Peacekeeper.def().clone();
    (target.max_hp, target.armor) = (Some(2000.0), Armor { point: 0.0 });
    let def = TestDef::set(target);
    let mut t = ScenarioBuilder::new(&format!("{}\n", "................\n".repeat(12)))
        .faction(P1, crate::player::Faction::Colonists)
        .start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Demolisher, P1, FROM)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, FROM + Vec2::new(256.0, 0.0));
    if level > 0 {
        t.grant_at(1, P1, crate::defs::Tech::EnergyWeaponsL1);
    }
    t.order_at(2, P1, &[ME], OrderKind::Attack(FOE), false);
    (def, t)
}

/// Runs until `ME` has hit `FOE` `n` more times, at most 30 ticks a hit: each hit's tick and the HP it took.
fn demolisher_hits(t: &mut TestSim, n: usize) -> Vec<(crate::units::Tick, f32)> {
    let (start, end) = (t.events().len(), t.sim().tick() + 30 * n as u32 + 60);
    loop {
        let hits: Vec<_> = (t.events()[start..].iter())
            .filter_map(|(tick, e)| match *e {
                SimEvent::Hit {
                    attacker: ME,
                    target: FOE,
                    damage,
                    ..
                } => Some((*tick, damage)),
                _ => None,
            })
            .collect();
        if hits.len() >= n {
            return hits[..n].to_vec();
        }
        assert!(t.sim().tick() < end, "{} of {n} hits by tick {end}", hits.len());
        t.step();
    }
}

/// `factions/colonists/units/demolisher.md > Placeholder stats`: its beam held on one unarmoured target deals 2, 4, 6,
/// 8 … a hit, 0.75 s apart, its 30th hit 60. The target shoved a quarter turn round it, off its line straight ahead
/// (`systems/mechanics/damage_ramp.md > Rules`), the ramp ends, and its next hits deal 2, 4 again. With Energy Weapons
/// 1 (2 more on every hit) its hits run 4, 6, 8 ….
#[test]
fn the_demolisher_s_beam_climbs_by_2_a_hit_and_starts_again_off_its_line() {
    {
        let (_def, mut t) = demolisher_scene(0);
        let held = demolisher_hits(&mut t, 30);
        for (k, &(tick, damage)) in held.iter().enumerate() {
            assert_eq!(damage, 2.0 * (k + 1) as f32, "hit {}: {held:?}", k + 1);
            if k > 0 {
                assert_eq!(tick - held[k - 1].0, crate::units::secs(0.75), "{held:?}");
            }
        }
        assert_eq!(held[29].1, 60.0);
        t.shove(FOE.0, FROM + Vec2::new(0.0, 256.0));
        t.step();
        assert_eq!(ramp_of(&t), None, "off its line");
        let again: Vec<f32> = demolisher_hits(&mut t, 2).iter().map(|hit| hit.1).collect();
        assert_eq!(again, [2.0, 4.0]);
    }
    let (_def, mut t) = demolisher_scene(1);
    let upgraded: Vec<f32> = demolisher_hits(&mut t, 4).iter().map(|hit| hit.1).collect();
    assert_eq!(upgraded, [4.0, 6.0, 8.0, 10.0]);
}
