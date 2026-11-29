//! The Healing area's docked service (`systems/mechanics/hp_restoration.md > Archetype: Healing area`, its docked
//! variant; `HealDef::docked`): an aircraft down on a structure whose `StructureDef::heals` is docked is restored at the
//! repairers' rate, free. The Supply Chopper on its attached Supply Tower (`factions/gdo/economy.md > SupplyTower >
//! Landing and Attachment`), stepped by the supply loop (`economy::supply_run`), which knows which chopper is down on
//! which tower.

use std::collections::BTreeMap;

use crate::augmentation::Research;
use crate::defs::{HealDef, HealRate, ObjectKind};
use crate::economy::RATIO_ONE;
use crate::hp_restoration::repair;
use crate::ids::ObjectId;
use crate::object::Object;

/// The docked service of a structure of `kind` (`StructureDef::heals`, docked), if it has one.
pub(crate) fn service(kind: ObjectKind) -> Option<&'static HealDef> {
    (kind.def().structure.as_ref()?.heals.as_ref()).filter(|heals| heals.docked)
}

/// Aircraft `id`, down on a structure whose docked service is `heals`, gains a tick of its rate at `speed`, the
/// structure's speed by its owner's Power (`PowerSummary::speed`): at the repairers' rate, its MaxHP over its repair's
/// frames (`repair::terms`) a tick, up to its MaxHP.
pub(crate) fn restore(
    objects: &mut BTreeMap<ObjectId, Object>,
    heals: &HealDef,
    research: Research,
    id: ObjectId,
    speed: u32,
) {
    let HealRate::Repairers = heals.rate else {
        return;
    };
    let Some(o) = objects.get(&id) else {
        return;
    };
    let (Some((hp, max)), Some(terms)) = (repair::damage(o, research), repair::terms(o.kind)) else {
        return;
    };
    let rate = max / terms.frames * speed as f32 / RATIO_ONE as f32;
    let restored = (hp + rate).min(max);
    if let Some(o) = objects.get_mut(&id) {
        o.hp = Some(restored);
    }
}
