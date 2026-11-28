//! Shields (`systems/combat.md > Shields`; `crate::shields`). The MaxShields are the defs'.

tunables! {
    /// The tunables of shields (module docs).
    Shields;

    /// `systems/combat.md > Shields > ShieldRegenRate`. A power of two: Shields that start whole stay exact as they
    /// regenerate.
    shield_regen_per_tick: f32 = 0.25,
}
