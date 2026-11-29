//! The patches on the ground (`crate::patches`): the Shadebringer's trails. A trail's own numbers, its patches'
//! radius, life and slow, are its field's def's (`defs::FieldDef`), and its tank's the unit's (`defs::TankDef`).

tunables! {
    /// The tunables of the patches (module docs).
    Patches;

    /// how far the point a trail is laid at moves between two of its patches, space units, half the sludge's 48 su
    /// across, so that the discs overlap by half and the trail has no gap. Until then its last patch is laid again
    /// (`crate::patches::lay`). **Placeholder (not in the design: how a trail is made of patches)**.
    spacing: f32 = 24.0,
}
