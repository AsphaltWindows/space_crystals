//! The standing invariants: Y1, a unit that deploys, or a deployed one, doesn't move (`crate::vehicle_deploy`;
//! `systems/mechanics/modes.md > Archetype: Deploy (an order)`), and Z1, a mine stays where it was laid
//! (`factions/gdo/units/twister.md > Mines`; `systems/mechanics/spawned_objects.md > Common rules for spawned
//! objects`). A unit the tick's inputs teleported is exempt from both.
//!
//! - **Who deploys** is the defs' data alone: a unit with a deploy under way (`vehicle_deploy::is_deploying`), or of a
//!   type that has a deploy row and can't move (`vehicle_deploy::def_of`, `vehicle_deploy::immobile`: the deployed side
//!   of a pair, which undeploys).
//! - **Between two ticks** in which it deploys or is deployed, it keeps its position and has no momentum. Nothing
//!   pushes it and no carrier takes it while it deploys (`movement::yielding`); a carrier that took a deployed unit
//!   would take it off the map, where this check doesn't look. The one move allowed: a vehicle whose deploy started
//!   while it carried momentum brakes to a stop (`vehicle_deploy` module docs, `Mover::stop`), so it moves by at most
//!   the momentum it carried, which shrinks each tick until it is none.

use std::collections::BTreeMap;

use glam::Vec2;

use super::Violation;
use crate::combat::mines;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::Sim;
use crate::vehicle_deploy;

/// Where each unit that stood still (module docs) and each mine stood the tick before, and the momentum it carried.
#[derive(Clone, Debug, Default)]
pub(crate) struct Still(BTreeMap<ObjectId, Stand>);

#[derive(Clone, Copy, Debug)]
struct Stand {
    pos: Vec2,
    momentum: Vec2,
    mine: bool,
}

/// Whether `o` deploys now or is deployed (module docs).
fn stands(o: &Object) -> bool {
    vehicle_deploy::is_deploying(o) || (vehicle_deploy::def_of(o.kind).is_some() && vehicle_deploy::immobile(o.kind))
}

fn momentum(o: &Object) -> Vec2 {
    o.mover.as_ref().map_or(Vec2::ZERO, |mover| mover.momentum)
}

impl Still {
    pub(crate) fn of(sim: &Sim) -> Self {
        let standing = (sim.objects())
            .filter_map(|o| {
                let mine = mines::def_of(o.kind).is_some();
                (mine || stands(o)).then(|| {
                    let stand = Stand {
                        pos: o.pos,
                        momentum: momentum(o),
                        mine,
                    };
                    (o.id, stand)
                })
            })
            .collect();
        Self(standing)
    }
}

/// Y1 and Z1 (module docs), against where they stood the tick before.
pub(super) fn still(sim: &Sim, before: &Still, teleported: &[ObjectId]) -> Result<(), Violation> {
    for o in sim.objects() {
        let Some(b) = before.0.get(&o.id) else {
            continue;
        };
        if teleported.contains(&o.id) {
            continue;
        }
        let fail = |invariant, problem: String| {
            Err(Violation {
                invariant,
                message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
                at: o.pos,
            })
        };
        if b.mine {
            if o.pos != b.pos {
                return fail("Z1", format!("was laid at {} and is now at {}", b.pos, o.pos));
            }
            continue;
        }
        if !stands(o) {
            continue;
        }
        let (moved, carried, now) = ((o.pos - b.pos).length(), b.momentum.length(), momentum(o).length());
        let slack = if carried > 0.0 { 1e-3 } else { 0.0 };
        if moved > carried + slack {
            return fail(
                "Y1",
                format!(
                    "deploys or is deployed and moved from {} to {}, carrying {carried}",
                    b.pos, o.pos
                ),
            );
        }
        if now > 0.0 && now >= carried {
            return fail(
                "Y1",
                format!("deploys or is deployed and its momentum grew from {carried} to {now}"),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::command::{Command, DebugCommand, PlayerCommand, TickInputs};
    use crate::defs::ObjectKind;
    use crate::ids::PlayerId;
    use crate::orders::OrderKind;
    use crate::scenario::SpawnAt;
    use crate::testing::ScenarioBuilder;
    use crate::testing::invariants::Invariants;

    const P1: PlayerId = PlayerId(1);

    /// Player 1's Artillery Rig (1) deploying, its Mine (2) and its Artillery Rig (Deployed) (3), as saved.
    fn saved() -> serde_json::Value {
        let mut t = ScenarioBuilder::new(&format!("{}\n", ".".repeat(30)).repeat(20))
            .spawn(
                ObjectKind::ArtilleryRig,
                Some(P1),
                SpawnAt::Point(Vec2::new(600.0, 600.0)),
            )
            .spawn(ObjectKind::Mine, Some(P1), SpawnAt::Point(Vec2::new(300.0, 300.0)))
            .spawn(
                ObjectKind::ArtilleryRigDeployed,
                Some(P1),
                SpawnAt::Point(Vec2::new(900.0, 300.0)),
            )
            .start();
        t.run_until(1);
        let into = ObjectKind::ArtilleryRigDeployed;
        let (units, kind, queue) = (vec![ObjectId(1)], OrderKind::VehicleDeploy { into }, false);
        t.at(2, P1, Command::Order { units, kind, queue });
        t.run_until(3);
        assert!(vehicle_deploy::is_deploying(t.sim().object(ObjectId(1)).unwrap()));
        serde_json::to_value(t.sim()).expect("a state serializes")
    }

    fn object(json: &mut serde_json::Value, n: u32) -> &mut serde_json::Value {
        let objects = json["objects"].as_array_mut().expect("the objects are a list");
        objects.iter_mut().find(|o| o["id"] == n).expect("in the state")
    }

    fn load(json: serde_json::Value) -> Sim {
        serde_json::from_value(json).expect("the edited state loads")
    }

    /// `n` moved by 8 su along x.
    fn moved(n: u32) -> serde_json::Value {
        let mut json = saved();
        let pos = &mut object(&mut json, n)["pos"];
        pos[0] = json!(pos[0].as_f64().unwrap() + 8.0);
        json
    }

    /// The invariant `json`'s state breaks after the state as saved, if any.
    fn broken(json: serde_json::Value, inputs: &TickInputs) -> Option<&'static str> {
        let before = load(saved());
        let result = Invariants::new(&before).check_rules(&load(json), inputs);
        result.err().map(|violation| violation.invariant)
    }

    fn teleport(n: u32, json: &serde_json::Value) -> TickInputs {
        let to = &json["objects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["id"] == n)
            .unwrap()["pos"];
        let to = Vec2::new(to[0].as_f64().unwrap() as f32, to[1].as_f64().unwrap() as f32);
        let command = Command::Debug(DebugCommand::SetPosition {
            id: ObjectId(n),
            pos: to,
        });
        TickInputs {
            commands: vec![PlayerCommand { player: P1, command }],
        }
    }

    /// The negative test: a deploying unit or a deployed one that moved, or whose momentum grew, breaks Y1, and a mine
    /// that moved breaks Z1; each teleported doesn't.
    #[test]
    fn a_deploy_or_a_mine_that_moves_breaks_y1_or_z1() {
        let none = TickInputs::default();
        assert_eq!(broken(saved(), &none), None, "as saved");
        assert_eq!(broken(moved(1), &none), Some("Y1"), "the deploying Rig moved");
        assert_eq!(broken(moved(3), &none), Some("Y1"), "the deployed Rig moved");
        assert_eq!(broken(moved(2), &none), Some("Z1"), "the mine moved");
        let mut sliding = saved();
        object(&mut sliding, 1)["mover"]["momentum"] = json!([2.0, 0.0]);
        assert_eq!(broken(sliding, &none), Some("Y1"), "the deploying Rig took momentum");
        for n in [1, 2, 3] {
            let json = moved(n);
            assert_eq!(broken(json.clone(), &teleport(n, &json)), None, "#{n} teleported");
        }
    }
}
