//! Restoring HP (`systems/mechanics/hp_restoration.md`): one part per archetype.
//!
//! - [`repair`]: a repairer's work on a damaged target of its owner's (`> Archetype: Repair (by a repairer)`), its
//!   order in `orders::repair` and its step in `Sim::step_repairs`.
//! - [`healing`]: a structure's Healing area (`> Archetype: Healing area`; `StructureDef::heals`), stepped in the
//!   buffs phase right after the buffs.
//! - [`docked`]: the Healing area's docked service (`HealDef::docked`): an aircraft down on the structure that serves
//!   it, restored at the repairers' rate, free; stepped in the supply loop's part of the economy phase
//!   (`economy::supply_run`).
//! - [`regeneration`]: HP an object regains by itself, a share of its MaxHP or a flat amount a second
//!   (`> Archetype: Regeneration`), for every caller that holds its condition: the Tunnel Network
//!   (`network::Held::regenerate`), the Tunnel expansions (`sim/expansions.rs`), a Health buff (`crate::buffs`) and
//!   the Healing area.

pub(crate) mod docked;
pub(crate) mod healing;
pub(crate) mod regeneration;
pub mod repair;
