//! Spells (`crate::shroud`: the Disciple's Shroud, `factions/cults/units/disciple.md > Spells > Shroud`;
//! `crate::mirage`: its Mirage, `> Spells > Mirage`). A spell's own numbers, its radius, its drain and the energy it
//! needs, Mirage's cost, illusions and offset, are its caster's def's (`defs::SpellDef`).

use crate::units::Tick;

tunables! {
    /// The tunables of spells (module docs).
    Spells;

    /// `factions/cults/units/disciple.md > Spells > Shroud`: the ticks from a cloud's first absorbed hit to its
    /// release.
    release_delay: Tick = 8,

    /// The spacing of the square lattice on which a release's areas are counted, space units (`shroud::lattice`).
    lattice_step: f32 = 4.0,

    /// `factions/cults/units/disciple.md > Spells > Shroud`: the ticks from the tick a channel ends in to the tick its
    /// circle vanishes in (`shroud::Member::until`), which a 0 would make the tick it ends in, as before the linger.
    linger: Tick = 24,

    /// Placeholder (not in the design: how finely and how far a blocked illusion looks for its nearest free spot;
    /// `factions/cults/units/disciple.md > Spells > Mirage`): the spacing of the rings round the blocked spot that are
    /// searched, and of the points on each, space units (`Sim::cast_mirage`).
    mirage_search_step_su: f32 = 8.0,

    /// Placeholder (as `mirage_search_step_su`): how far from the blocked spot the search goes, grid units. An
    /// illusion with no free spot within it isn't made.
    mirage_search_radius_gu: f32 = 3.0,
}
