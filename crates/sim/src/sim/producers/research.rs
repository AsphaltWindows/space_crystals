//! Research in a game (`core/tech_and_research.md > Research`): a structure whose type offers technologies
//! (`StructureDef::research`; `defs/research.rs`) researches them on its production queue (`QueueEntry::Research`): a
//! Temple staffed by the Recruits inside it (`factions/cults/structures/temple.md > Recruit Staffing`).
//!
//! - **Queuing** ([`Sim::plan_research`], the gate of `ProductionCommand::Research`), checked in this order: no
//!   duplicate (`core/tech_and_research.md > Research > Shared Rules` 4; [`Reject::Researched`],
//!   [`Reject::ResearchUnderWay`]); the previous level completed (`core/tech_and_research.md > Tech Prerequisites >
//!   Research Prerequisites`; [`Reject::RequiresTech`]); the structures it requires, at queue only (**checked only when
//!   it is queued**; [`Reject::Requires`], `crate::tech`); the Syndicate's Tunnel tier, at queue only
//!   (`factions/syndicate/overview.md > Research`; [`Reject::RequiresTunnelTier`], `Sim::owns_tunnel_tier`); then room
//!   in a queue and the cost, its Space Crystals, Supplies, Flux, Alloys and Essence, deducted when the technology is
//!   queued (Shared Rules 2), as a unit's are. One structure takes it: of several, the one with the least work queued,
//!   ties by id (the order, `Sim::serve`'s).
//! - **Progress** (`Sim::step_production`): a staffed building's research gains one `RATIO_ONE` a frame for each unit
//!   staffing it ([`Sim::staff`]), none without one (`core/tech_and_research.md > Research > Faction Exceptions > Cults
//!   — research is staffed by Recruits`); an unstaffed building pauses. Exact in integers: Enhanced Constitution Level
//!   1's 960 frames take 320 with three Recruits. A research structure that holds no units researches as fast as its
//!   owner's power lets it, the speed ratio for a type of negative Power (`factions/gdo/overview.md > Power`;
//!   `PowerSummary::speed`), as any producer does.
//! - **One-off technologies** (`TechDef::line` `None`) queue and complete as a line's level does, and change no
//!   Augmentation's amounts.
//! - **Completion** ([`Sim::complete_research`]): the technology joins its owner's (`Player::techs`) as it leaves the
//!   queue, the next one starting in the next tick (Shared Rules 3: processed in queue order), and every unit of
//!   the owner's with the line's Augmentation, on the map or held, takes the new amounts at once
//!   (`factions/cults/augmentation.md > Research applies to everyone`). Its speed and its weapon follow by themselves,
//!   read through the accessors (`augmentation::Research`); its HP follows its MaxHP (`augmentation::follow_max`). In
//!   the producers' step, so before an Altar's unit that comes out in the same tick is augmented (`Sim::step_holding`,
//!   `Sim::augment`): the research level at that moment counts, including research finishing that frame.
//! - **X and destruction** are every entry's (`Sim::apply_production`, `Sim::refund_production`): the full cost back,
//!   every resource of it included (Shared Rules 6 and 7), the staff evacuated as from any building that holds units
//!   (`sim/holding/evacuation.rs`). Losing the Temple or the Cathedral later revokes nothing (Shared Rules 8, and
//!   `core/tech_and_research.md > Tech Prerequisites > Research Prerequisites`).

use super::{ProductionPlan, producer};
use crate::augmentation::{Levels, Research, follow_max};
use crate::defs::{PoolUse, ResearchDef, ResearchLine, Tech};
use crate::economy::price::tech_price;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::network::Place;
use crate::object::Object;
use crate::production::QueueEntry;
use crate::sim::{Reject, Sim};

/// What `o`'s type researches (`StructureDef::research`): `None` for anything but a research structure.
pub(in crate::sim) fn research_of(o: &Object) -> Option<&'static ResearchDef> {
    o.def().structure.as_ref()?.research.as_ref()
}

impl Sim {
    /// How many units staff `building` (module docs): those inside it that aren't on their way out (`Held::leaving`),
    /// Recruits all, the only kind a Temple takes in (research is staffed by Recruits only; `HoldsDef::accepts`). 0 for
    /// anything but a building that holds units. It allocates nothing.
    pub fn staff(&self, building: ObjectId) -> u32 {
        let inside = (self.held.values())
            .filter(|held| held.place == Place::Building(building) && held.leaving.is_none())
            .count();
        u32::try_from(inside).unwrap_or(u32::MAX)
    }

    /// Where `player`'s `tech` is queued or in progress: the structure of theirs whose queue holds it
    /// (`core/tech_and_research.md > Research > Shared Rules` 4: one at most). `None` while it is neither.
    pub fn research_site(&self, player: PlayerId, tech: Tech) -> Option<ObjectId> {
        let entry = QueueEntry::Research { tech };
        (self.objects.values())
            .find(|o| o.owner == Some(player) && o.production.as_ref().is_some_and(|p| p.queue.contains(&entry)))
            .map(|o| o.id)
    }

    /// The next level of `line` for `player`: the first of its technologies they haven't completed, what the Temple's
    /// keys offer (`factions/cults/structures/temple.md > Placeholder stats`: Q is the next Enhanced Constitution
    /// level, W the next Improved Metabolism level). `None` once both are completed, or for no player of the game.
    pub fn next_tech(&self, player: PlayerId, line: ResearchLine) -> Option<Tech> {
        let p = self.player(player)?;
        line.techs().iter().copied().find(|&tech| !p.has(tech))
    }

    /// The gate's rule for a `ProductionCommand::Research` of `tech` from `player` to `producers`, theirs (module
    /// docs): [`Reject::CannotResearch`] if none of them offers it, then its checks, each refusing the whole command,
    /// then the structure that takes it, the one with room in its queue (`ResearchDef::queue`, else
    /// [`Reject::QueueFull`]) and the least work queued, if the banks cover the cost in every resource
    /// (`economy::price::tech_price`; [`Reject::insufficient`]: the first bank short).
    pub(super) fn plan_research(
        &self,
        player: PlayerId,
        producers: &[ObjectId],
        tech: Tech,
    ) -> Result<ProductionPlan, Reject> {
        let offering: Vec<&Object> = (producers.iter())
            .map(|id| &self.objects[id])
            .filter(|o| research_of(o).is_some_and(|research| research.offers(tech)))
            .collect();
        if offering.is_empty() {
            return Err(Reject::CannotResearch(tech));
        }
        let p = self.player(player).ok_or(Reject::UnknownPlayer(player))?;
        if p.has(tech) {
            return Err(Reject::Researched(tech));
        }
        if self.research_site(player, tech).is_some() {
            return Err(Reject::ResearchUnderWay(tech));
        }
        let def = tech.def();
        if let Some(previous) = def.requires.filter(|&previous| !p.has(previous)) {
            return Err(Reject::RequiresTech(previous));
        }
        self.check_requires(player, def.requires_structures.iter().copied())?;
        if !self.owns_tunnel_tier(player, def.requires_tunnel_tier) {
            return Err(Reject::RequiresTunnelTier(def.requires_tunnel_tier));
        }
        let with_room = (offering.into_iter()).filter_map(|o| {
            let ((production, production_def), research) = (producer(o)?, research_of(o)?);
            (production.queue.len() < research.queue).then(|| (production.remaining_work(production_def), o.id))
        });
        let Some((_, id)) = with_room.min() else {
            return Err(Reject::QueueFull);
        };
        if let Some(short) = Reject::insufficient(tech_price(tech).shortfall(p.purse())) {
            return Err(short);
        }
        Ok(ProductionPlan::Train {
            entry: QueueEntry::Research { tech },
            accepted: vec![(id, Vec::new())],
            refused: Vec::new(),
        })
    }

    /// `building` completed `tech`, which has left its queue, in the producers' step (module docs): its owner has it
    /// from now on ([`Sim::give_tech`]). A `SimEvent::ResearchCompleted` says so.
    pub(in crate::sim) fn complete_research(&mut self, building: ObjectId, tech: Tech) {
        let Some(owner) = self.objects.get(&building).and_then(|o| o.owner) else {
            return;
        };
        if !self.give_tech(owner, tech) {
            return;
        }
        self.events.push(SimEvent::ResearchCompleted {
            producer: building,
            tech,
        });
    }

    /// `owner` has `tech` from now on, by a structure's research or a debug command (`DebugCommand::CompleteResearch`),
    /// and each of its units with the Augmentation of `tech`'s line, on the map or held, takes the new amounts, its HP
    /// following its MaxHP ([`follow_max`]: a rise in MaxHP raises HP by the same amount; one that goes down only caps
    /// it): an Enhanced Constitution Recruit at 40/60 goes to 60/80 with Level 1. Each of its objects whose pool `tech`
    /// raises gains the room empty (`Effect::Capacity`, `crate::tech_effects`): a Shadebringer's full tank of 200 holds
    /// 200 of 250 with Pressurized Tanks. Each of its objects whose MaxHP `tech` raises (`Effect::MaxHp`) gains as much
    /// HP, by the same rule: a Pilgrim at 300/600 goes to 500/800 with Reliable Frames. False for a player not in the
    /// game.
    pub(in crate::sim) fn give_tech(&mut self, owner: PlayerId, tech: Tech) -> bool {
        let Some(p) = self.players.iter_mut().find(|p| p.id == owner) else {
            return false;
        };
        let before = Levels::of(p);
        let new = p.techs.insert(tech);
        let after = Levels::of(p);
        let line = tech.def().line;
        let research = Research::new(&self.players);
        let held = self.held.values_mut().map(|held| &mut held.object);
        for o in self.objects.values_mut().chain(held) {
            if o.owner != Some(owner) {
                continue;
            }
            if new && let Some(tank) = &mut o.tanks {
                let room = crate::tech_effects::capacity(tech.def().effects, o.kind, PoolUse::Tank);
                if room > 0.0 {
                    tank.raise(crate::pool::units(room));
                }
            }
            if new && o.energy.is_some() {
                let room = crate::tech_effects::capacity(tech.def().effects, o.kind, PoolUse::Energy);
                o.energy_raised = o.energy_raised.saturating_add(crate::pool::units(room));
            }
            // What its MaxHP rose by: its line's levels' amounts and `tech`'s own; its MaxHP now is with its owner's
            // research, every technology's effects among it.
            let raised = if new {
                crate::tech_effects::max_hp_gain(tech.def().effects, o.kind)
            } else {
                0.0
            };
            let levels = match line.is_some_and(|line| line.improves(o.augmentation)) {
                true => {
                    let max = |levels| o.max_hp_with(Research::at(levels));
                    max(after)
                        .zip(max(before))
                        .map_or(0.0, |(after, before)| after - before)
                }
                false => 0.0,
            };
            if raised == 0.0 && levels == 0.0 {
                continue;
            }
            if let (Some(hp), Some(max)) = (o.hp, o.max_hp_with(research)) {
                o.hp = Some(follow_max(hp, max - levels - raised, max));
            }
        }
        true
    }
}
