//! A Shift-queued Disable (`systems/mechanics/disable.md > Rules`), on the game of `super` with its caster's Disable
//! made queueable, and a queue of every Psion cast step through save and load.

use super::*;
use crate::units::gu;

/// Player 2's Prospector beyond the walk's end, seen by player 1's Observer beside it.
const FAR: ObjectId = ObjectId(2);
/// Player 2's Prospector in range of the caster where it starts.
const NEAR: ObjectId = ObjectId(3);

/// The caster's def with [`disable`] Shift-queueable, its cooldown `cooldown`: declared after the game's defs, so
/// dropped first.
fn queueable(cooldown: u32) -> TestDef {
    let mut spells = disable().to_vec();
    if let SpellDef::OnUnit(def) = &mut spells[0] {
        def.queueable = true;
        def.cooldown = cooldown;
    }
    let mut def = ObjectKind::SabreLegionnaire.def().clone();
    def.unit.as_mut().unwrap().spells = Vec::leak(spells);
    TestDef::set(def)
}

/// The caster at the west, a Prospector far east, seen by an Observer beside it, and one in the caster's range: no
/// weapon among them.
fn queue_game() -> (Vec<TestDef>, Sim) {
    game(&[
        (ObjectKind::SabreLegionnaire, P1, at(300.0, 700.0)),
        (ObjectKind::Prospector, P2, at(300.0 + gu(30.0), 700.0)),
        (ObjectKind::Prospector, P2, at(300.0 + gu(4.0), 700.0)),
        (ObjectKind::Observer, P1, at(300.0 + gu(30.0), 700.0 + gu(3.0))),
    ])
}

/// The walk's end, short of the far Prospector by more than the Disable's range.
fn a() -> Vec2 {
    Vec2::new(300.0 + gu(12.0), 700.0)
}

/// Move to A, then a Disable of a Prospector beyond A Shift-queued: the caster walks to A first, then approaches and
/// disables it, its cooldown starting then.
#[test]
fn a_queued_disable_runs_after_the_move_approaching_first() {
    let (_defs, mut sim) = queue_game();
    let _queueable = queueable(COOLDOWN);
    step(&mut sim, vec![move_to(P1, CASTER, a())]);
    assert_eq!(sim.validate(&cast(P1, CASTER, FAR, true)), Ok(()));
    step(&mut sim, vec![cast(P1, CASTER, FAR, true)]);
    let mut closest = f32::MAX;
    let mut events = Vec::new();
    for _ in 0..1200 {
        events = step(&mut sim, Vec::new());
        if sim.disabled_of(FAR).is_some() {
            break;
        }
        closest = closest.min(pos(&sim, CASTER).distance(a()));
    }
    assert!(sim.disabled_of(FAR).is_some(), "disabled");
    assert!(closest < gu(1.0), "walked to A first: {closest}");
    // Its range is to the Prospector's Silhouette: from its centre, half its length more.
    let half = ObjectKind::Prospector.def().silhouette().expect("a Silhouette").x / 2.0;
    let off = pos(&sim, CASTER).distance(pos(&sim, FAR));
    assert!(off <= gu(7.0) + half + gu(0.5), "approached into range: {off}");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SimEvent::Disabled { caster: CASTER, .. }))
    );
    assert_eq!(sim.ability_cooldown(CASTER, DISABLE), Some((COOLDOWN - 1, COOLDOWN)));
}

/// A queued Disable whose cooldown still runs at its turn is dropped: nothing disabled, no cooldown restarted.
#[test]
fn a_queued_disable_cooling_down_at_its_turn_is_dropped() {
    let (_defs, mut sim) = queue_game();
    // Longer than the walk and the approach.
    const LONG: u32 = 3000;
    let _queueable = queueable(LONG);
    step(&mut sim, vec![cast(P1, CASTER, NEAR, false)]);
    assert!(sim.disabled_of(NEAR).is_some());
    let t = sim.tick();
    step(&mut sim, vec![move_to(P1, CASTER, a())]);
    assert_eq!(
        sim.validate(&cast(P1, CASTER, FAR, true)),
        Ok(()),
        "queued while cooling down"
    );
    step(&mut sim, vec![cast(P1, CASTER, FAR, true)]);
    let mut dropped = Vec::new();
    for _ in 0..2000 {
        let events = step(&mut sim, Vec::new());
        dropped.extend(events.iter().filter_map(|e| match *e {
            SimEvent::OrderDropped { unit: CASTER, order } => Some(order),
            _ => None,
        }));
        if !dropped.is_empty() {
            break;
        }
    }
    let spell = OnUnitEffect::Disable;
    assert_eq!(dropped, vec![OrderKind::CastOn { spell, target: FAR }]);
    assert_eq!(sim.disabled_of(FAR), None);
    let left = LONG - 1 - (sim.tick() - t);
    assert_eq!(
        sim.ability_cooldown(CASTER, DISABLE),
        Some((left, LONG)),
        "the first still running, none restarted"
    );
}

/// A Psion's queue holding each cast step, its anchor flying, survives save and load: the same state hash, then and
/// after running on.
#[test]
fn a_queue_of_every_cast_step_survives_save_and_load() {
    let (_defs, mut sim) = game(&[
        (ObjectKind::Psion, P1, at(300.0, 700.0)),
        (ObjectKind::Prospector, P2, at(300.0 + gu(30.0), 700.0)),
        (ObjectKind::Prospector, P2, at(300.0 + gu(4.0), 700.0)),
        (ObjectKind::Observer, P1, at(300.0 + gu(30.0), 700.0 + gu(3.0))),
    ]);
    let psion = CASTER;
    let order = |kind: OrderKind, queue: bool| PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![psion],
            kind,
            queue,
        },
    };
    let launch = PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![psion],
            ability: Ability::PhaseAnchor {
                at: Vec2::new(300.0, 700.0 - gu(4.0)),
            },
        },
    };
    let research = PlayerCommand {
        player: P1,
        command: Command::Debug(crate::command::DebugCommand::CompleteResearch {
            player: P1,
            tech: crate::defs::Tech::Preservation,
        }),
    };
    step(&mut sim, vec![research, launch]);
    assert!(sim.anchor_of(psion).is_some());
    let steps = [
        (OrderKind::Move(Target::Point(a())), false),
        (
            OrderKind::CastSelf {
                spell: crate::defs::OnSelfEffect::Stasis,
            },
            true,
        ),
        (
            OrderKind::PhaseAnchor {
                at: a() + Vec2::new(0.0, gu(3.0)),
            },
            true,
        ),
        (OrderKind::PhaseShift, true),
        (
            OrderKind::CastOn {
                spell: OnUnitEffect::Disable,
                target: FAR,
            },
            true,
        ),
    ];
    for (kind, queue) in steps {
        let command = order(kind, queue);
        assert_eq!(sim.validate(&command), Ok(()), "{kind:?}");
        step(&mut sim, vec![command]);
    }
    let orders = sim.object(psion).unwrap().orders.clone().unwrap();
    assert_eq!(orders.queue.len(), 4, "the four cast steps queued");
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(&sim).unwrap()).unwrap();
    assert_eq!(loaded.object(psion).unwrap().orders.as_ref(), Some(&orders));
    assert_eq!(loaded.state_hash(), sim.state_hash());
    run(&mut loaded, 200);
    run(&mut sim, 200);
    assert_eq!(loaded.state_hash(), sim.state_hash());
}
