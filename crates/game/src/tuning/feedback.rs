//! How long feedback shows, ticks: the flash of an order given, a refused command's message, a shot, a death, a blast
//! and a HUD notice, none of whose times the design gives; and the minimap's alerts, how long a ping
//! shows and how often an area pings, whose placeholders the design gives (`systems/controls/hud.md > Minimap >
//! Alerts`).

use sc_sim::{Tick, secs};

super::tunables! {
    /// How long feedback shows (module docs; `client/feedback.json`).
    FeedbackTuning;

    /// How long the flash of a given order lasts, ticks (`crate::command_ui::indicators`). Placeholder (not in the
    /// design): half a second.
    flash_ticks: u32 = secs(0.5),

    /// How long a refused command's message shows, ticks (2 s; `crate::command_ui::feedback`). Placeholder (not in the
    /// design): the design says "short".
    feedback_ticks: u32 = secs(2.0),

    /// How long a tracer shows, ticks (`crate::combat_effects`). Placeholder (not in the design) until the art
    /// direction.
    tracer_ticks: u32 = secs(0.3125),

    /// How long a death marker shows, ticks (`crate::combat_effects`). Placeholder (not in the design) until the art
    /// direction.
    death_marker_ticks: u32 = secs(2.5),

    /// How long a blast's ring shows, ticks (`crate::combat_effects::blasts`). Placeholder (not in the
    /// design) until the art direction.
    blast_ticks: u32 = secs(0.75),

    /// How long a HUD notice shows, ticks (5 s; `crate::hud::notices`). Placeholder (not in the design).
    notice_ticks: Tick = secs(5.0),

    /// How long a minimap alert's ping shows, ticks (2 s; `crate::hud::minimap::alerts`):
    /// `systems/controls/hud.md > Minimap > Alerts`. At most the throttle
    /// ([`FeedbackTuning::ping_throttle_ticks`]).
    ping_ticks: Tick = secs(2.0),

    /// The alerts' throttle, ticks (10 s): `systems/controls/hud.md > Minimap > Alerts`.
    ping_throttle_ticks: Tick = secs(10.0),

    /// The throttle's area, grid units: within this distance of a ping made in the last
    /// [`FeedbackTuning::ping_throttle_ticks`], a hit pings no more (`systems/controls/hud.md > Minimap >
    /// Alerts`, a placeholder).
    ping_area_gu: f32 = 8.0,

    /// How long a cast shows, ticks: a second (`crate::combat_effects::casts`). Placeholder (not in the
    /// design) until the art direction.
    cast_ticks: u32 = secs(1.0),

    /// How long a data directory's refusal shows in the feedback line, ticks (6 s; `crate::data`,
    /// `crate::command_ui::feedback`). Placeholder (not in the design): long enough to read a file's path and a
    /// member's.
    refusal_ticks: u32 = secs(6.0),
}
