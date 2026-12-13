//! The Tech gate invariant T2 (`core/tech_and_research.md > Tech Gates`), over every toggle with a gate
//! (`ModeToggleDef::gate`): from a check to the next, an object in the game at both, on the map or held, whose type
//! changed into the form its toggle's gate guards (`forms[1]`, `crate::toggle::gate`) belongs now to a player who has
//! the gate's technology. A press is the only way into that form, and the gate refuses one without the technology
//! (`Sim::check_ability`); a neutral object takes no presses, so it fails. An object new at the second check made no
//! change: one spawned in the gated form keeps T2.

use std::collections::BTreeMap;

use super::Violation;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::Sim;
use crate::{ObjectKind, toggle};

/// The objects' types at a check, on the map and held, for T2 at the next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Kinds(BTreeMap<ObjectId, ObjectKind>);

/// Every object in the game, on the map or held.
fn all(sim: &Sim) -> impl Iterator<Item = &Object> {
    sim.objects().chain(sim.held().map(|h| &h.object))
}

impl Kinds {
    pub(crate) fn of(sim: &Sim) -> Self {
        Self(all(sim).map(|o| (o.id, o.kind)).collect())
    }

    /// T2 (module docs), from these, the last check's, to `sim` now.
    pub(crate) fn check(&self, sim: &Sim) -> Result<(), Violation> {
        for o in all(sim) {
            let Some(&was) = self.0.get(&o.id) else {
                continue;
            };
            let Some(def) = toggle::def_of_kind(o.kind) else {
                continue;
            };
            let Some(tech) = def.gate.filter(|_| was != o.kind && o.kind == def.forms[1]) else {
                continue;
            };
            let Some(p) = o.owner.and_then(|owner| sim.player(owner)) else {
                return Err(fail(
                    o,
                    format!("became it from a {was:?} for no player, past its gate {tech:?}"),
                ));
            };
            if !p.has(tech) {
                let message = format!("became it from a {was:?}, player {} lacking its gate {tech:?}", p.id.0);
                return Err(fail(o, message));
            }
        }
        Ok(())
    }
}

fn fail(o: &Object, problem: String) -> Violation {
    Violation {
        invariant: "T2",
        message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
        at: o.pos,
    }
}
