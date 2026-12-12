//! Ability cooldowns in a game (`crate::ability_cooldown`): the client's query ([`Sim::ability_cooldown`]). The casts
//! start them (`Sim::cast_on`) and the economy phase steps them (`crate::ability_cooldown::step`).

use super::Sim;
use crate::ability_cooldown;
use crate::defs::SpellKey;
use crate::ids::ObjectId;
use crate::units::Tick;

impl Sim {
    /// `unit`'s cooldown of `spell` while one is under way (`crate::ability_cooldown`): the ticks left, in each of
    /// which the spell is still refused, and the whole wait, its type's Cooldown of the spell now (never less than the
    /// ticks left, should the rules have shortened it since the cast).
    pub fn ability_cooldown(&self, unit: ObjectId, spell: SpellKey) -> Option<(Tick, Tick)> {
        let o = self.objects.get(&unit)?;
        let left = ability_cooldown::left(o, spell)?;
        let spells = o.def().unit.as_ref().map_or(&[][..], |u| u.spells);
        let total = (spells.iter().find(|s| s.key() == Some(spell))).map_or(0, |s| s.cooldown());
        Some((left, total.max(left)))
    }
}

#[cfg(test)]
mod tests;
