//! Repair (`crate::repair`): how a repair's time and price follow from what built its target. Who repairs what, and
//! whether they pay, is each repairer's def (`defs::UnitDef::repairs`).

tunables! {
    /// The tunables of repair (module docs).
    Repair;

    /// (`factions/cults/units/recruit.md > Repair`, `factions/syndicate/units/agent.md > Repair`): the share of its
    /// build time that one repairer takes to restore a target's whole MaxHP. **Placeholder**.
    repair_time_share: f32 = 0.5,

    /// The same placeholder's: the share of its price that restoring a target's whole MaxHP costs. **Placeholder**.
    repair_cost_share: f32 = 0.5,
}
