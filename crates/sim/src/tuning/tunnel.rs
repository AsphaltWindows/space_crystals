//! The Tunnel Network's ways in and out (`factions/syndicate/tunnels.md > Tunnel Network`, `> EjectMenu`;
//! `crate::network`): where Side A's paths lie, how near a unit goes in, how far it walks out, and where the Tier 3 air
//! doors lie, how big they are and how often an aircraft passes one. The transit delay and the regeneration inside are
//! the Tunnel's def's (`defs::TunnelDef`), and how long an aircraft rises and descends at a door its type's
//! (`defs::UnitDef::air_door_ticks`). And the decay of the expansions a lost Tunnel leaves neutral
//! (`factions/syndicate/tunnels.md > Losing Tunnels`, `sim/tunnels.rs`), and the regeneration of those it keeps.

use crate::units::{SU_PER_GU, Tick, secs};

tunables! {
    /// The tunables of tunnel (module docs).
    Tunnel;

    /// How wide each of Side A's two paths is at Tier 1, space units: the exit path's on its half nearer Side B, the
    /// entry path's on the half nearer Side D, each from the side's middle towards its corner, and its spot the middle
    /// of its width (`factions/syndicate/tunnels.md > Tunnel > Look by tier`, Path widths). The client draws each at
    /// its width (`object_render::tunnel`, which reads this).
    path_width_su: f32 = 64.0,

    /// How wide each of Side A's two paths is at Tier 2 and Tier 3, space units (as `Tunnel::path_width_su`).
    /// **Placeholder (the design's: the Tier 2 width is to be decided)**.
    wide_path_width_su: f32 = 96.0,

    /// The most two units' Silhouette widths may add up to, space units, for them to go side by side through a Tier 2+
    /// path (`factions/syndicate/tunnels.md > Tunnel > Look by tier`; `network::pair`).
    abreast_width_su: f32 = 88.0,

    /// **Placeholder (not in the design)**: the reach within which a unit enters the Tunnel.
    entry_reach_su: f32 = 8.0,

    /// `factions/syndicate/tunnel_menus.md > EjectMenu`.
    walk_out_su: f32 = SU_PER_GU,

    /// `factions/syndicate/tunnels.md > Losing Tunnels`: a neutral expansion slowly loses HP until destroyed: whole
    /// percents of its MaxHP per second (`sim/tunnels.rs`, which counts it out exactly per tick). **Placeholder**.
    decay_percent_per_second: u32 = 1,

    /// `factions/syndicate/structures/README.md > Tunnel Expansions`: expansions are not repaired but regenerate
    /// gradually while their Tunnel is alive, in combat too: the share of its MaxHP regained a second
    /// (`sim/expansions.rs`, `crate::hp_restoration::regeneration`). **Placeholder**.
    expansion_regen_per_second: f32 = 0.01,

    /// How far each of a Tunnel's two air doors lies from its centre, space units, on the line across it from Side D to
    /// Side B, halfway between Side A and Side C (`network::Paths::air_entry`, `network::Paths::air_exit`): the entry
    /// door towards D, the exit door towards B. Each door so lies in the middle of its half, clear of the tag in the
    /// middle and of the hatches, where the client draws it (`object_render::tunnel`, which reads this). Only a Tier 3
    /// Tunnel has them (`factions/syndicate/tunnels.md > Tunnel > Look by tier`). **Placeholder (not in the design:
    /// the points)**.
    air_door_offset_su: f32 = 52.0,

    /// The radius of an air door, space units: an aircraft is over a door while its centre is within it, and the client
    /// draws it so: a 48 su disc, for the Phantom's 44 su. **Placeholder (not in the design: the doors' size)**.
    air_door_radius_su: f32 = 24.0,

    /// `factions/syndicate/tunnel_menus.md > EjectMenu`: the ticks from one aircraft's coming out of a Tunnel's air
    /// exit door to the next's (`TunnelState::air_out`), and from one aircraft's descent into its air entry door to the
    /// next's (`TunnelState::air_in`). **Placeholder** (the design's).
    air_door_interval_ticks: Tick = secs(0.5),

    /// `factions/syndicate/tunnels.md > SymmetryType`: how far beyond the end of the exit path,
    /// grid units, an ejected wheeled or tracked vehicle with no order drives (`network::Paths::vehicle_stop`).
    /// A designer placeholder.
    vehicle_clear_gu: f32 = 3.0,
}
