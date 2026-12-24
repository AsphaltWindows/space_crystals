//! The patches on the ground (`crate::patches`): the Shadebringer's trails. A trail's own numbers, its patches'
//! radius, life and slow, are its field's def's (`defs::FieldDef`), and its tank's the unit's (`defs::TankDef`).

tunables! {
    /// The tunables of the patches (module docs).
    Patches;

    /// how far a trail's head moves on from the patch behind it before it leaves another, space units: under half
    /// the trails' 64 su across, so that the discs overlap by more than half, with no gap (`crate::patches::lay`).
    /// **Placeholder (not in the design: how a trail is made of patches)**.
    spacing: f32 = 24.0,
}
