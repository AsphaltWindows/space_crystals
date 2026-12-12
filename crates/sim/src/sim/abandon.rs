//! A leaver's buildings (`core/game_rules.md > End of Game`, leaving a game is a defeat;
//! `core/game_rules.md > On Defeat`). A player defeated by the structure count owns none, so only a leaver can be
//! defeated with buildings. Placeholder (Q0250): they become neutral in the tick of leaving, as the leaver's units do
//! (`economy::defeat`); this module is the one place that decides it. Each building is left as a destroyed Tunnel
//! leaves its expansions (`sim/tunnels.rs`, [`Sim::abandon_building`]): its work in progress lost, its queue refunded
//! to its owner, its rally point cleared, a pop-up turret lowered and every attack dropped; a completed Syndicate
//! expansion also starts to decay, as any neutral expansion does (`factions/syndicate/tunnels.md > Losing Tunnels`).
//! The units of a Syndicate leaver's network go as any defeated Syndicate player's do (`Sim::clear_defeated_networks`).

use super::Sim;
use crate::combat::AttackState;
use crate::defs::Category;
use crate::ids::ObjectId;
use crate::popup::{self, PopUp};
use crate::tunnel;

impl Sim {
    /// Right after the defeat check (`economy::defeat::step`): every building of a defeated player becomes neutral
    /// (module docs), in id order.
    pub(super) fn abandon_buildings(&mut self) {
        if !self.players.iter().any(|p| p.is_defeated()) {
            return;
        }
        let defeated = |owner: Option<_>| {
            owner
                .and_then(|owner| self.player(owner))
                .is_some_and(|player| player.is_defeated())
        };
        let abandoned: Vec<(ObjectId, bool)> = (self.objects.values())
            .filter(|o| o.def().category == Category::Structure && defeated(o.owner))
            .map(|o| (o.id, tunnel::is_expansion(o.kind) && !o.is_site()))
            .collect();
        for (id, expansion) in abandoned {
            match expansion {
                true => self.neutralise(id),
                false => self.abandon_building(id),
            }
        }
    }

    /// Building `id` becomes neutral: its work in progress lost, its queue refunded, its rally point cleared
    /// (`Sim::abandon_work`). A pop-up turret is down at once, and its attack goes: no target, and no shot or reload
    /// under way, so that it never fires again while neutral (`crate::popup`).
    pub(super) fn abandon_building(&mut self, id: ObjectId) {
        self.abandon_work(id);
        if let Some(o) = self.objects.get_mut(&id) {
            o.owner = None;
            if popup::def_of(o.kind).is_some() {
                o.popup = Some(PopUp::LOWERED);
            }
            if let Some(attack) = &mut o.attack {
                *attack = AttackState::default();
            }
        }
    }
}
