//! Shields (`systems/combat.md > Shields`; `crate::shields`). The MaxShields are the defs'.

tunables! {
    /// The tunables of shields (module docs).
    Shields;

    /// `systems/combat.md > Shields > ShieldRegenRate`. A power of two: Shields that start whole stay exact as they
    /// regenerate.
    shield_regen_per_tick: f32 = 0.25,

    /// What each level of the Colonists' Shield Generators adds to ShieldRegenRate, per tick: 1 Shield a second, a
    /// sixteenth of a Shield (`factions/colonists/structures/fusion_core.md > Research`; `systems/combat.md >
    /// ShieldRegenRate`). A power of two, as the base rate is.
    shield_regen_per_level_per_tick: f32 = 0.0625,
}
