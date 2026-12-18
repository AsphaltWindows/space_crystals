//! Construction and the transformations it is made of: the Colonists' Warp In and Beacon Deployment
//! (`factions/colonists/economy.md > Warp In`, `> Beacon Deployment`; `crate::transform`), the GDO's construction
//! (`crate::construction`). The costs and times are the defs' recipes (`defs::Recipe`).

use crate::units::{Tick, secs};

tunables! {
    /// The tunables of construction (module docs).
    Construction;

    /// After a cancel the HP is max(1, original_max × current_before ÷ max_before), so that a nearly dead transforming
    /// object survives.
    min_hp_after_cancel: f32 = 1.0,

    /// `factions/syndicate/tunnel_menus.md > Expansions under construction`: the share of an expansion's Space Crystals
    /// cost that cancelling its construction gives back, in percent, rounded down (`economy::Refund::Expansion`).
    expansion_cancel_refund: u32 = 75,

    /// (`factions/cults/economy.md > Cults Building Mechanics > Group construction rules`): a Recruit builds from
    /// within its reach of the edge, as for mining, the reach of its mining and drop-off
    /// (`factions/cults/units/recruit.md > Gathering`), space units, edge to edge: a worker on an Assist builds its
    /// site in each tick it stands this near the footprint, and a group's site starts once one of its Recruits has got
    /// this near (`crate::spot_work`). The builders' wall round a footprint (`placement::Wall`,
    /// [`Construction::build_standoff_su`] off it) is within it, even at its corners; the rows further out are not.
    build_reach_su: f32 = 8.0,

    /// **Placeholder (not in the design: how far from the footprint and from each other builders stand)**, space units:
    /// a builder (`crate::spot_work`) keeps this much room round its box, so that it stands this far clear of the
    /// footprint, on the builders' wall within [`Construction::build_reach_su`], and twice this far from the builders
    /// beside it. Against the footprint and each other, as the spots of a unit put on the map are, a Recruit walking up
    /// to a spot between two builders already there found no room to get in, and one walking along the wall to a spot
    /// further round was pressed against them (runs of 8 to 30 Recruits); the walk into a building avoids the same snag
    /// by the same margin, half the reach (`Holding::entry_standoff_su`).
    build_standoff_su: f32 = 8.0 / 2.0,

    /// **Placeholder (not in the design: how finely a builder looks along the wall for room)**, space units: the
    /// wall-hug (`placement::Wall::hug`) tries the points of the wall this far apart, from the part of the footprint
    /// closest to the builder, so that a builder stands within this of the room the one beside it keeps
    /// ([`Construction::build_standoff_su`]): a little over a Recruit's longest step, 205/64 su
    /// (`systems/units.md > StrideMovement`).
    hug_step_su: f32 = 4.0,

    /// **Placeholder (not in the design: how soon a builder that couldn't get within reach looks again)**: in the ticks
    /// that are multiples of this, a worker working from a spot beside a footprint whose walk is over out of reach of
    /// the footprint looks again for a free spot within reach, and walks there (`crate::spot_work`). The gatherers'
    /// re-check (`tuning::gathering::Gathering::recheck_ticks`).
    respot_ticks: Tick = secs(1.0),
}
