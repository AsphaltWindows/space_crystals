//! The GDO side's research in the soak's fight (`super::fight`, [`Labs`]): its Arsenal, Career Campus, Advanced
//! Mechanics and Propulsion Labs (`factions/gdo/structures/propulsion_labs.md > Research`), among its extras, queue
//! their technologies at random through the real commands, paid, and some are cancelled
//! (`core/tech_and_research.md > Research > Shared Rules`); its Peacekeepers press Raise and Lower Shield at random,
//! before and after Shield Training (`factions/gdo/units/peacekeeper.md > Riot Shield`;
//! `core/tech_and_research.md > Tech Gates`), a press the gate refuses for want of it counted, not issued.

use std::collections::{BTreeMap, BTreeSet};

use sc_sim::combat::weapons_in_hand;
use sc_sim::defs::Tech;
use sc_sim::{
    Ability, Command, DebugCommand, Faction, Object, ObjectId, ObjectKind, PlayerCommand, PlayerId, ProductionCommand,
    Reject, Rng, Sim, SimEvent, TICKS_PER_SECOND,
};

use super::Tally;

/// What a GDO side keeps in the bank beside a technology's price before it queues one, in Space Crystals (as the
/// Carriers' arm does, `fight::RESERVE`) and in Supplies, so that the opening's commands of the same step are paid
/// first.
const RESERVE: u32 = 500;
const SUPPLY_RESERVE: u32 = 10;
/// One in how many ticks a side cancels the last entry of a lab's queue of two or more, and presses a Peacekeeper's
/// Riot Shield.
const CANCEL_ODDS: u32 = 12 * TICKS_PER_SECOND;
const PRESS_ODDS: u32 = 3 * TICKS_PER_SECOND;

/// The research and the Riot Shield presses of the fight's GDO sides, on their own random numbers.
pub(super) struct Labs {
    rng: Rng,
    /// Whether the sides queue Shield Training before any other technology (the seed's pick).
    shield_first: bool,
    /// The players granted the research's means in the step being prepared ([`Labs::granting`]), and what each
    /// player's research of that step paid, Space Crystals and Supplies, for the books.
    granting: BTreeSet<PlayerId>,
    paid: BTreeMap<PlayerId, (u32, u32)>,
    /// The presses the gate refused for want of a technology, and the Raises it took, since the last [`Labs::after`].
    gated: u32,
    raises: u32,
}

impl Labs {
    pub(super) fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed, 0);
        let shield_first = rng.below(2) == 1;
        Self {
            rng,
            shield_first,
            granting: BTreeSet::new(),
            paid: BTreeMap::new(),
            gated: 0,
            raises: 0,
        }
    }

    /// Whether `player` is granted the research's means in the step being prepared: their books skip it.
    pub(super) fn granting(&self, player: PlayerId) -> bool {
        self.granting.contains(&player)
    }

    /// What `player`'s research of the step being prepared pays, in Space Crystals and in Supplies.
    pub(super) fn paid(&self, player: PlayerId) -> (u32, u32) {
        self.paid.get(&player).copied().unwrap_or((0, 0))
    }

    /// Forgets the last step's grants and payments, as the fight prepares the next.
    pub(super) fn clear(&mut self) {
        self.granting.clear();
        self.paid.clear();
    }

    /// `player`'s commands for the step to `tick`, `first` its first played one, each one the gate takes now: on the
    /// first, the means of the research (a GDO side starts with one Supply, and nothing in the soak brings it more);
    /// then at most one research command a step (a queue, or a cancel of a queue's last entry, so that the research
    /// under way goes on), the bank covering the price and [`RESERVE`], and now and then a Riot Shield press.
    pub(super) fn commands(
        &mut self,
        sim: &Sim,
        player: PlayerId,
        faction: Faction,
        first: bool,
        army: &[&Object],
    ) -> Vec<PlayerCommand> {
        let mut commands = Vec::new();
        let Some(p) = sim.player(player) else {
            return commands;
        };
        if faction != Faction::Gdo {
            return commands;
        }
        let labs: Vec<&Object> = (army.iter().copied())
            .filter(|o| o.def().structure.as_ref().is_some_and(|s| s.research.is_some()))
            .collect();
        let offered = |lab: &Object| -> Vec<Tech> {
            (lab.def().structure.as_ref())
                .and_then(|s| s.research.as_ref())
                .map_or(Vec::new(), |r| r.techs.to_vec())
        };
        let mut give = |command: Command| {
            let c = PlayerCommand { player, command };
            let takes = sim.validate(&c);
            if takes.is_ok() {
                commands.push(c);
            }
            takes
        };
        if first {
            // Every technology's price once, whatever is cancelled and queued again being refunded.
            let techs: Vec<Tech> = labs.iter().flat_map(|lab| offered(lab)).collect();
            let crystals: u32 = techs.iter().map(|t| t.def().cost).sum();
            let supplies: u32 = techs.iter().map(|t| t.def().supplies).sum();
            let grant = DebugCommand::SetResources {
                player,
                crystals: p.crystals + crystals,
                supplies: p.supplies + supplies + SUPPLY_RESERVE,
                alloys: p.alloys,
                essence: p.essence,
                flux: p.flux,
            };
            if give(Command::Debug(grant)).is_ok() {
                self.granting.insert(player);
            }
            return commands;
        }
        let cancel = self.rng.below(CANCEL_ODDS) == 0;
        let long = (labs.iter()).find(|lab| lab.production.as_ref().is_some_and(|p| p.queue.len() >= 2));
        if cancel && let Some(lab) = long {
            give(Command::Production {
                objects: vec![lab.id],
                command: ProductionCommand::CancelProduction,
            })
            .ok();
        } else {
            let affordable =
                |t: &Tech| p.crystals >= t.def().cost + RESERVE && p.supplies >= t.def().supplies + SUPPLY_RESERVE;
            let queue = |lab: ObjectId, tech: Tech| PlayerCommand {
                player,
                command: Command::Production {
                    objects: vec![lab],
                    command: ProductionCommand::Research(tech),
                },
            };
            let choices: Vec<(ObjectId, Tech)> = (labs.iter())
                .flat_map(|lab| offered(lab).into_iter().map(|t| (lab.id, t)))
                .filter(|&(lab, t)| affordable(&t) && sim.validate(&queue(lab, t)).is_ok())
                .collect();
            let shield = (choices.iter()).find(|&&(_, t)| t == Tech::ShieldTraining);
            let pick = match shield {
                Some(&choice) if self.shield_first => Some(choice),
                _ if choices.is_empty() => None,
                _ => Some(choices[self.rng.below(choices.len() as u32) as usize]),
            };
            if let Some((lab, tech)) = pick
                && give(queue(lab, tech).command).is_ok()
            {
                let paid = self.paid.entry(player).or_default();
                paid.0 += tech.def().cost;
                paid.1 += tech.def().supplies;
            }
        }
        let peacekeepers: Vec<&Object> = (army.iter().copied())
            .filter(|o| matches!(o.kind, ObjectKind::Peacekeeper | ObjectKind::PeacekeeperShielded))
            .collect();
        if !peacekeepers.is_empty() && self.rng.below(PRESS_ODDS) == 0 {
            let pk = peacekeepers[self.rng.below(peacekeepers.len() as u32) as usize];
            let raise = pk.kind == ObjectKind::Peacekeeper;
            match give(Command::Ability {
                units: vec![pk.id],
                ability: Ability::RiotShield { raise },
            }) {
                Ok(_) if raise => self.raises += 1,
                Err(Reject::RequiresTech(_)) => self.gated += 1,
                _ => {}
            }
        }
        commands
    }

    /// After the step: the technologies completed, the hits raised by a weapon line and those on armour raised by a
    /// line (`core/tech_and_research.md > Research`), and the presses.
    pub(super) fn after(&mut self, sim: &Sim, tally: &mut Tally) {
        tally.gated += std::mem::take(&mut self.gated);
        tally.raises += std::mem::take(&mut self.raises);
        let research = sim.research();
        for e in sim.events() {
            match *e {
                SimEvent::ResearchCompleted { .. } => tally.researched += 1,
                SimEvent::Hit { attacker, target, .. } => {
                    if let Some(a) = sim.object(attacker) {
                        let levels = research.lines_of(a);
                        let raised =
                            (weapons_in_hand(a).iter()).any(|w| w.upgrade.is_some_and(|u| levels.level(u.line) > 0));
                        tally.weapon_line_hits += u32::from(raised);
                    }
                    if let Some(t) = sim.object(target) {
                        let raised =
                            (t.def().armor_upgrade.as_ref()).is_some_and(|u| research.lines_of(t).level(u.line) > 0);
                        tally.armour_line_hits += u32::from(raised);
                    }
                }
                _ => {}
            }
        }
    }
}
