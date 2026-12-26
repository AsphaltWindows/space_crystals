//! Damage and death (`systems/combat.md > SingleTargetDamage`, `systems/combat.md > DamageModifierOrder`,
//! `systems/combat.md > MinimumDamage`, `docs/architecture/combat.md > Combat`): armor and the rugged-terrain bonus,
//! the tick's hits applied together, death at 0 HP and the one removal path that leaves no reference to the dead
//! behind.
//!
//! Idle units fight on their own (`systems/controls/behaviors.md > BaseAutoTargeting`), so a unit that must not
//! shoot is put on Hold Position beyond its own Range, or spawned only when its turn comes.

use sc_sim::combat::{self, AttackPhase};
use sc_sim::testing::{self, ScenarioBuilder, TestSim};
const DIRECTIONAL_FRONT: f32 = sc_sim::tuning::combat::BUILTIN.directional_front;
const DIRECTIONAL_REAR: f32 = sc_sim::tuning::combat::BUILTIN.directional_rear;
const DIRECTIONAL_SIDE: f32 = sc_sim::tuning::combat::BUILTIN.directional_side;
const MINIMUM_DAMAGE: f32 = sc_sim::tuning::combat::BUILTIN.minimum_damage;
use sc_sim::vision::Hiding;
use sc_sim::{DebugCommand, ObjectId, ObjectKind, OrderKind, PlayerId, Sim, SimEvent, Target, Tick, Vec2};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

/// 16 × 8 tiles; tiles (2..=3, 1..=2) are Rugged.
const MAP: &str = "
    ................
    ..rr............
    ..rr............
    ................
    ................
    ................
    ................
    ................
";

/// Spawns `units` (kind, owner, position) in tick 1, as ids 1, 2, …
fn spawned(units: &[(ObjectKind, PlayerId, Vec2)]) -> TestSim {
    let mut t = ScenarioBuilder::new(MAP).start();
    for &(kind, owner, pos) in units {
        t.spawn_unit_at(1, kind, owner, pos);
    }
    t
}

fn ids(ids: &[u32]) -> Vec<ObjectId> {
    ids.iter().map(|&i| ObjectId(i)).collect()
}

fn attack(t: &mut TestSim, tick: Tick, player: PlayerId, units: &[u32], target: u32, queue: bool) {
    t.order_at(tick, player, &ids(units), OrderKind::Attack(ObjectId(target)), queue);
}

fn hp(t: &TestSim, id: u32) -> Option<f32> {
    t.sim().object(ObjectId(id)).and_then(|o| o.hp)
}

/// The damage of each hit on `target`, with its tick.
fn hits_on(t: &TestSim, target: u32) -> Vec<(Tick, f32)> {
    t.events()
        .iter()
        .filter_map(|(tick, e)| match e {
            SimEvent::Hit {
                target: hit, damage, ..
            } if *hit == ObjectId(target) => Some((*tick, *damage)),
            _ => None,
        })
        .collect()
}

fn died(t: &TestSim) -> Vec<(Tick, ObjectId)> {
    t.events()
        .iter()
        .filter_map(|(tick, e)| match e {
            SimEvent::Died { id, .. } => Some((*tick, *id)),
            _ => None,
        })
        .collect()
}

/// `systems/combat.md > SingleTargetDamage`: (Damage × pre-armor multipliers − PointArmor) × directional multiplier, at
/// least 0.5. A Peacekeeper (Damage 8) takes 7 from a Guard's 120 HP (PointArmor 1); a Guard (Damage 8) takes 7 from
/// a Peacekeeper's 75, and on Rugged ground the Peacekeeper's RuggedTerrainDefenseBonus halves the damage before the
/// armor: 8 × 0.5 − 1 = 3. The Guard, heavy infantry, has no such bonus. (Guard 5, with no order, fights back at the
/// Peacekeeper on the Rugged ground too. The Peacekeepers' hits land in tick 7, after their Aim of 4 ticks; the Guards'
/// in tick 6, after their 3, but for Guard 2, which first turns to face west: tick 7.)
#[test]
fn armor_and_the_rugged_terrain_bonus() {
    let mut t = spawned(&[
        (ObjectKind::Peacekeeper, P1, Vec2::new(800.0, 400.0)), // 1, plain, out of sight of the others
        (ObjectKind::Guard, P2, Vec2::new(950.0, 400.0)),       // 2, plain
        (ObjectKind::Peacekeeper, P1, Vec2::new(160.0, 100.0)), // 3, Rugged
        (ObjectKind::Guard, P2, Vec2::new(160.0, 280.0)),       // 4, plain
        (ObjectKind::Guard, P2, Vec2::new(220.0, 160.0)),       // 5, Rugged
    ]);
    attack(&mut t, 2, P1, &[1], 2, false);
    attack(&mut t, 2, P2, &[2], 1, false);
    attack(&mut t, 2, P2, &[4], 3, false);
    attack(&mut t, 2, P1, &[3], 5, false);
    t.run_until(11);
    assert_eq!(hits_on(&t, 2), [(7, 7.0)]);
    assert_eq!(hits_on(&t, 1), [(7, 7.0)]);
    assert_eq!(hits_on(&t, 3), [(6, 3.0), (6, 3.0)], "rugged: halved before the armor");
    assert_eq!(hits_on(&t, 5), [(7, 7.0)], "heavy infantry: no bonus");
    assert_eq!(
        [hp(&t, 1), hp(&t, 2), hp(&t, 3), hp(&t, 5)],
        [Some(68.0), Some(113.0), Some(69.0), Some(113.0)]
    );
    // The attack event carries both positions, for the client's tracer.
    assert!(t.events().contains(&(
        7,
        SimEvent::Attacked {
            attacker: ObjectId(1),
            target: ObjectId(2),
            from: Vec2::new(800.0, 400.0),
            to: Vec2::new(950.0, 400.0),
        }
    )));
}

/// `factions/colonists/units/slinger_missile.md > UnitBase` (the Slinger is HeavyInfantry: no rugged-terrain defence
/// bonus; `systems/units.md > LightInfantry` has it): a Guard's first hit on a Slinger (either form) on the Rugged
/// tiles is the same as on one on open ground; the control, a Peacekeeper (LightInfantry) on the Rugged tiles, takes
/// less.
#[test]
fn a_slinger_on_rugged_ground_takes_the_same_hit_as_on_open_ground() {
    // The first hit's damage of a Guard on `kind` at `pos`, the Guard 180 su south of it.
    let first_hit = |kind: ObjectKind, pos: Vec2| {
        let mut t = spawned(&[(kind, P1, pos), (ObjectKind::Guard, P2, pos + Vec2::new(0.0, 180.0))]);
        attack(&mut t, 2, P2, &[2], 1, false);
        t.run_until(16);
        hits_on(&t, 1)
            .first()
            .map(|&(_, damage)| damage)
            .expect("the Guard hits")
    };
    let (rugged, open) = (Vec2::new(160.0, 100.0), Vec2::new(800.0, 200.0));
    for kind in [ObjectKind::SlingerMissile, ObjectKind::SlingerRifle] {
        assert_eq!(first_hit(kind, rugged), first_hit(kind, open), "{kind:?}");
    }
    let control = (
        first_hit(ObjectKind::Peacekeeper, rugged),
        first_hit(ObjectKind::Peacekeeper, open),
    );
    assert!(control.0 < control.1, "the control: LightInfantry on Rugged takes less");
}

/// `systems/combat.md > MinimumDamage`, `systems/combat.md > DirectionalArmor` (no M1 unit has directional armor or
/// out-armors a hit).
#[test]
fn minimum_damage_and_directional_armor() {
    assert_eq!(combat::hit_damage(3.0, 1.0, 5.0, 1.0), MINIMUM_DAMAGE);
    assert_eq!(combat::hit_damage(3.0, 0.5, 1.0, DIRECTIONAL_REAR), 0.625);
    assert_eq!(combat::hit_damage(10.0, 1.0, 2.0, DIRECTIONAL_FRONT), 6.0);
    let facing_east = 0.0;
    assert_eq!(
        combat::directional_multiplier(facing_east, Vec2::new(-10.0, 1.0)),
        DIRECTIONAL_REAR
    );
    assert_eq!(
        combat::directional_multiplier(facing_east, Vec2::new(0.0, 10.0)),
        DIRECTIONAL_SIDE
    );
}

/// `factions/colonists/units/lancer.md` and `factions/gdo/units/raptor.md`: PointArmor 0. A Seeker's hit, its Damage 5
/// (`factions/cults/units/seeker.md`), on the front of a Lancer whose Shields are down, and of a Raptor, which has
/// none, takes 5 × 0.75, 3.75 (`systems/combat.md > DirectionalArmor`). Each faces east, two Seekers 3 grid units east
/// of it, side by side, firing in the same ticks: the Lancer's Shields regenerate between hits
/// (`systems/combat.md > ShieldRegenRate`), and the first Seeker's hit takes them, the second's meets none. Every hit
/// takes the Shields it meets and (5 less those) × 0.75 HP. With auto-targeting off, the target doesn't fight back.
#[test]
fn a_seeker_s_hit_on_the_front_of_a_lancer_without_shields_or_a_raptor_deals_3_75() {
    for kind in [ObjectKind::Lancer, ObjectKind::Raptor] {
        let mut t = spawned(&[
            (kind, P1, Vec2::new(300.0, 416.0)),
            (ObjectKind::Seeker, P2, Vec2::new(492.0, 380.0)),
            (ObjectKind::Seeker, P2, Vec2::new(492.0, 452.0)),
        ]);
        t.without_auto_targeting();
        attack(&mut t, 2, P2, &[2, 3], 1, false);
        t.run(200);
        let hits: Vec<(f32, f32)> = (t.events().iter())
            .filter_map(|(_, e)| match *e {
                SimEvent::Hit {
                    target,
                    damage,
                    shield_damage,
                    ..
                } if target == ObjectId(1) && damage > 0.0 => Some((shield_damage, damage)),
                _ => None,
            })
            .collect();
        let bare: Vec<f32> = (hits.iter())
            .filter(|&&(shields, _)| shields == 0.0)
            .map(|&(_, hp)| hp)
            .collect();
        assert!(bare.len() >= 3, "{kind:?}: {hits:?}");
        assert!(bare.iter().all(|&hp| hp == 3.75), "{kind:?}: {hits:?}");
        let front = |shields: f32| (5.0 - shields) * DIRECTIONAL_FRONT;
        assert!(
            hits.iter().all(|&(shields, hp)| hp == front(shields)),
            "{kind:?}: {hits:?}"
        );
    }
}

/// An Agent's hit (5 on an Agent, which has no armour) and nineteen more from another bring an Agent's 100 HP to
/// exactly 0, the last in the tick the test finds: that is death. (No hit of a Peacekeeper's 8 adds up to 100, so the
/// attackers are Agents. The first Agent stops after its first hit. With auto-targeting off, the target doesn't fight
/// back.)
#[test]
fn zero_hp_is_death() {
    let mut t = spawned(&[
        (ObjectKind::Agent, P2, Vec2::new(440.0, 300.0)), // 1
        (ObjectKind::Agent, P2, Vec2::new(480.0, 380.0)), // 2
        (ObjectKind::Agent, P1, Vec2::new(550.0, 300.0)), // 3
    ]);
    t.without_auto_targeting();
    attack(&mut t, 2, P2, &[1, 2], 3, false);
    t.order_at(20, P2, &ids(&[1]), OrderKind::Stop, false);
    while hits_on(&t, 3).len() < 19 {
        assert!(t.sim().tick() < 700, "nineteen hits never landed");
        t.step();
    }
    assert_eq!(hp(&t, 3), Some(5.0));
    while t.sim().object(ObjectId(3)).is_some() {
        assert!(t.sim().tick() < 800, "the twentieth hit never landed");
        t.step();
    }
    let last = t.sim().tick();
    assert_eq!(hits_on(&t, 3).len(), 20);
    assert_eq!(died(&t), [(last, ObjectId(3))]);
    assert!(t.sim().object(ObjectId(3)).is_none());
    let last: Vec<&SimEvent> = t
        .events()
        .iter()
        .filter(|(tick, _)| *tick == last)
        .map(|(_, e)| e)
        .collect();
    assert_eq!(
        last[1..],
        [
            &SimEvent::Hit {
                attacker: ObjectId(2),
                target: ObjectId(3),
                damage: 5.0,
                shield_damage: 0.0,
            },
            &SimEvent::Died {
                id: ObjectId(3),
                kind: ObjectKind::Agent,
                owner: Some(P1),
                pos: Vec2::new(550.0, 300.0),
                hiding: Hiding::default(),
            },
            &SimEvent::Removed(ObjectId(3)),
        ],
        "attack, hit, death, removal: {last:?}"
    );
    // The Agent's order is complete, and its attack has nothing left to aim at.
    let pk = t.sim().object(ObjectId(2)).unwrap();
    assert!(pk.orders.as_ref().unwrap().is_idle());
    assert_eq!(pk.attack.as_ref().unwrap().target, None);
}

/// The tick's hits are applied together, once every unit has acted. Two hits of 8 in one tick take a Field Engineer
/// with 10 HP down although neither would alone; and two Peacekeepers in a duel kill each other in the same tick, each
/// one's last shot landing although it dies in that tick. The target is a Field Engineer, which carries no weapon, so
/// it never fires: a Guard within the Peacekeepers' Range (3 grid units) would be within its own (4).
#[test]
fn hits_in_one_tick_all_count() {
    let mut t = spawned(&[
        (ObjectKind::Peacekeeper, P1, Vec2::new(400.0, 300.0)),   // 1
        (ObjectKind::FieldEngineer, P2, Vec2::new(560.0, 300.0)), // 2: a gap of 136 su
    ]);
    t.order_at(2, P2, &ids(&[2]), OrderKind::Hold, false);
    attack(&mut t, 2, P1, &[1], 2, false);
    // Unit 1 hits in ticks 7, 39, 71, 103 and 135 (5 hits: 40 of its 50 HP) and 167; unit 3 arrives in tick 161 and,
    // ordered in 162, hits in 167 too.
    t.spawn_unit_at(161, ObjectKind::Peacekeeper, P1, Vec2::new(400.0, 400.0));
    attack(&mut t, 162, P1, &[3], 2, false);
    t.run_until(166);
    assert_eq!(hp(&t, 2), Some(10.0));
    t.run_until(167);
    let last: Vec<(Tick, f32)> = hits_on(&t, 2).into_iter().filter(|&(tick, _)| tick == 167).collect();
    assert_eq!(last, [(167, 8.0), (167, 8.0)]);
    assert_eq!(died(&t), [(167, ObjectId(2))]);

    let mut duel = spawned(&[
        (ObjectKind::Peacekeeper, P1, Vec2::new(400.0, 300.0)),
        (ObjectKind::Peacekeeper, P2, Vec2::new(550.0, 300.0)),
    ]);
    attack(&mut duel, 2, P1, &[1], 2, false);
    attack(&mut duel, 2, P2, &[2], 1, false);
    duel.run_until(340);
    // 7 per hit on 75 HP: the eleventh, in tick 7 + 10 × 32, is fatal to both.
    assert_eq!(died(&duel), [(327, ObjectId(1)), (327, ObjectId(2))]);
    assert_eq!(duel.sim().objects().count(), 0);
}

/// The objects holding a reference to `id` ([`testing::referenced_ids`]).
fn references_to(sim: &Sim, id: ObjectId) -> Vec<ObjectId> {
    sim.objects()
        .filter(|o| testing::referenced_ids(o).contains(&id))
        .map(|o| o.id)
        .collect()
}

/// A death goes through the removal path: the object is gone, and so is every reference to it. The orders naming it
/// complete (the current one) or are dropped (queued ones), and the next order starts; attacks on it stop. A debug
/// removal takes the same path. The targets are Field Engineers, which carry no weapon, so they never fire (a Guard
/// within the Peacekeepers' Range would be within its own); Peacekeeper 4 holds out of everyone's range; 7 and 8
/// arrive just before their orders.
#[test]
fn death_removes_the_object_and_every_reference_to_it() {
    let mut t = spawned(&[
        (ObjectKind::Peacekeeper, P1, Vec2::new(400.0, 200.0)),   // 1
        (ObjectKind::Peacekeeper, P1, Vec2::new(400.0, 260.0)),   // 2
        (ObjectKind::Peacekeeper, P1, Vec2::new(400.0, 320.0)),   // 3
        (ObjectKind::Peacekeeper, P1, Vec2::new(100.0, 450.0)),   // 4
        (ObjectKind::FieldEngineer, P2, Vec2::new(560.0, 260.0)), // 5
        (ObjectKind::FieldEngineer, P2, Vec2::new(560.0, 330.0)), // 6
    ]);
    t.order_at(2, P2, &ids(&[5, 6]), OrderKind::Hold, false);
    t.spawn_unit_at(66, ObjectKind::Peacekeeper, P1, Vec2::new(400.0, 140.0)); // 7
    t.spawn_unit_at(70, ObjectKind::Peacekeeper, P1, Vec2::new(400.0, 80.0)); // 8
    // 1–3 attack Field Engineer 5 (24 a volley on its 50 HP: dead on the third, in tick 71); 2 then attacks 6.
    attack(&mut t, 2, P1, &[1, 2, 3], 5, false);
    attack(&mut t, 2, P1, &[2], 6, true);
    attack(&mut t, 2, P1, &[2], 5, true);
    // 4 holds, with an attack on 5 and a move to it queued behind.
    t.order_at(2, P1, &[ObjectId(4)], OrderKind::Hold, false);
    attack(&mut t, 2, P1, &[4], 5, true);
    t.order_at(
        2,
        P1,
        &[ObjectId(4)],
        OrderKind::Move(Target::Object(ObjectId(5))),
        true,
    );
    // When 5 dies, 7 is about to fire at it and 8 has just begun to aim.
    attack(&mut t, 67, P1, &[7], 5, false);
    attack(&mut t, 71, P1, &[8], 5, false);
    t.run_until(70);
    assert_eq!(references_to(t.sim(), ObjectId(5)), ids(&[1, 2, 3, 4, 7]));
    t.run_until(71);
    assert_eq!(died(&t), [(71, ObjectId(5))]);
    assert!(t.sim().object(ObjectId(5)).is_none());
    assert_eq!(references_to(t.sim(), ObjectId(5)), []);
    assert_eq!(testing::dangling_references(t.sim()), []);
    let phase = |t: &TestSim, id: u32| t.sim().object(ObjectId(id)).unwrap().attack.clone().unwrap().phase;
    assert_eq!(
        phase(&t, 7),
        Some(AttackPhase::Firing { target: None }),
        "it fires at nothing"
    );
    assert_eq!(phase(&t, 8), None, "the aim is cancelled");
    let orders = |t: &TestSim, id: u32| t.sim().object(ObjectId(id)).unwrap().orders.clone().unwrap();
    assert!(orders(&t, 1).is_idle());
    assert_eq!(
        orders(&t, 2).queue.len(),
        1,
        "the order on 6 is next; the second one on 5 is dropped"
    );
    assert_eq!(orders(&t, 4).queue.len(), 0);
    assert_eq!(orders(&t, 4).current.map(|a| a.order.kind), Some(OrderKind::Hold));
    t.run_until(72);
    assert_eq!(
        t.sim().object(ObjectId(2)).unwrap().attack.as_ref().unwrap().target,
        Some(ObjectId(6)),
        "unit 2 engages its next target"
    );
    t.run_until(73);
    assert_eq!(phase(&t, 7), Some(AttackPhase::Cooldown));
    let shots_by_7 = t
        .events()
        .iter()
        .filter(|(_, e)| matches!(e, SimEvent::Attacked { attacker, .. } if *attacker == ObjectId(7)))
        .count();
    assert_eq!(shots_by_7, 0);

    t.debug_at(86, DebugCommand::Remove { id: ObjectId(6) });
    t.run_until(86);
    assert!(t.sim().object(ObjectId(6)).is_none());
    assert_eq!(references_to(t.sim(), ObjectId(6)), []);
    assert!(orders(&t, 2).is_idle());
    assert_eq!(died(&t), [(71, ObjectId(5))], "a removal is not a death");
    assert!(t.events().contains(&(86, SimEvent::Removed(ObjectId(6)))));
}
