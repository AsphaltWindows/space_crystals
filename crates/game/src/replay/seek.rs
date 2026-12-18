//! Seeking in a replay (`core/game_flow.md > Replays > Replay viewer`): a click on the viewer's progress bar jumps
//! to a tick, backward or forward (`crate::front_end::replay_viewer`).
//!
//! The playback keeps clones of the game every [`KEEP_INTERVAL`] ticks ([`KeptStates`]), as it plays and as a seek
//! passes them. A seek ([`Playback::seek_to`]) starts from the latest of the kept states, the game shown and the
//! seek under way that is at or before its target, and steps a game of its own with the recorded inputs, every
//! checkpoint passed verified as in play ([`Playback::check`]). It steps in [`advance_seek`], for at most
//! [`SeekBudget`] a frame, so a long seek takes several frames and the window keeps drawing, the progress bar
//! following the seek ([`Playback::shown_tick`]). Meanwhile the game shown stands still (`SimControl::seeking`).
//!
//! When the seek reaches its target, its game replaces the one shown (`SimRes::seek`): what was built from the
//! events of the ticks skipped starts over, since no event message is written for them; the view, the pace, the
//! pause and the selection of the objects still there stay. The recorded inputs (`RecordedInputs`) become the
//! recording's up to the tick reached, as if it had been played to it.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use sc_sim::{Sim, Tick, secs};

use super::Playback;
use crate::qa::QaState;
use crate::sim_driver::{PendingCommands, RecordedInputs, SimControl, SimRes};

/// Ticks between two kept states, 16 s: a multiple of the checkpoints' interval
/// (`sc_sim::replay::CHECKPOINT_INTERVAL`), so a kept state is a verified one. Placeholder (not in the design: a clone
/// of a computer-against-computer game of up to about 130 objects measured at about 300 KB, so a 60-minute game's 225
/// states take about 70 MB, under 200 MB with room for larger games; the test build steps 10 to 25 ticks a millisecond,
/// so a jump steps at most about 50 ms past its kept state).
pub const KEEP_INTERVAL: Tick = secs(16.0);

/// The longest a frame steps a seek, unless it is the frame's first step: the window keeps drawing meanwhile.
/// Placeholder (not in the design: a frame at 20 per second).
pub const SEEK_FRAME_BUDGET: Duration = Duration::from_millis(40);

/// How long a frame may step a seek ([`SEEK_FRAME_BUDGET`]); at least one tick a frame whatever it says.
#[derive(Resource, Copy, Clone, Debug, PartialEq, Eq)]
pub struct SeekBudget(pub Duration);

impl Default for SeekBudget {
    fn default() -> Self {
        SeekBudget(SEEK_FRAME_BUDGET)
    }
}

/// The game at every [`KEEP_INTERVAL`]-th tick the playback has reached.
#[derive(Debug, Default)]
pub struct KeptStates(BTreeMap<Tick, Sim>);

impl KeptStates {
    /// Keeps `sim` if its tick is one to keep and none is kept there yet.
    pub fn keep(&mut self, sim: &Sim) {
        let tick = sim.tick();
        if tick.is_multiple_of(KEEP_INTERVAL) && !self.0.contains_key(&tick) {
            self.0.insert(tick, sim.clone());
        }
    }

    /// The latest state kept at or before `tick`.
    pub fn at_or_before(&self, tick: Tick) -> Option<&Sim> {
        self.0.range(..=tick).next_back().map(|(_, sim)| sim)
    }

    /// The ticks kept, in order.
    pub fn ticks(&self) -> impl Iterator<Item = Tick> + '_ {
        self.0.keys().copied()
    }
}

/// A seek under way: its own game, stepped toward the target.
#[derive(Debug)]
pub struct Seek {
    pub target: Tick,
    sim: Sim,
}

impl Seek {
    /// The tick its game has reached.
    pub fn tick(&self) -> Tick {
        self.sim.tick()
    }
}

impl Playback {
    /// Jumps to `target`, clamped to the recording, from `shown`, the game shown: a seek from the latest state at or
    /// before it (module docs), or none if that is the game shown. A seek under way is retargeted.
    pub fn seek_to(&mut self, target: Tick, shown: &Sim) {
        let target = target.min(self.end_tick());
        let active = self.seek.take().filter(|seek| seek.tick() <= target);
        let shown_at = Some(shown.tick()).filter(|&tick| tick <= target);
        let kept = self.kept.at_or_before(target);
        let best = [active.as_ref().map(Seek::tick), shown_at, kept.map(Sim::tick)]
            .into_iter()
            .flatten()
            .max();
        let from = |sim: &Sim| {
            Some(Seek {
                target,
                sim: sim.clone(),
            })
        };
        self.seek = match (best, active) {
            _ if shown_at == Some(target) => None,
            (Some(at), Some(mut seek)) if seek.tick() == at => {
                seek.target = target;
                Some(seek)
            }
            (Some(at), _) if shown_at == Some(at) => from(shown),
            (Some(_), _) => kept.and_then(from),
            (None, _) => Some(Seek {
                target,
                sim: self.replay.start(),
            }),
        };
    }

    /// The seek under way.
    pub fn seeking(&self) -> Option<&Seek> {
        self.seek.as_ref()
    }

    /// The tick the progress bar shows while `shown` is the game's: the seek's, while one is under way.
    pub fn shown_tick(&self, shown: Tick) -> Tick {
        self.seek.as_ref().map_or(shown, Seek::tick)
    }

    /// The states kept.
    pub fn kept(&self) -> &KeptStates {
        &self.kept
    }
}

/// Steps the seek under way for this frame's [`SeekBudget`], with the recording's inputs, verifying and keeping
/// the states it passes; once at the target, or the recording's or the game's end, its game replaces the one shown
/// (module docs). The game shown stands still while there is a seek.
pub(crate) fn advance_seek(
    mut playback: ResMut<Playback>,
    mut shown: ResMut<SimRes>,
    mut recorded: ResMut<RecordedInputs>,
    mut pending: ResMut<PendingCommands>,
    mut control: ResMut<SimControl>,
    mut qa: ResMut<QaState>,
    budget: Res<SeekBudget>,
) {
    let Some(mut seek) = playback.seek.take() else {
        if control.seeking {
            control.seeking = false;
        }
        return;
    };
    control.seeking = true;
    let deadline = Instant::now() + budget.0;
    let done = loop {
        if seek.sim.tick() >= seek.target || seek.sim.outcome().is_some() || !playback.replay.step(&mut seek.sim) {
            break true;
        }
        playback.check(&seek.sim, &mut qa);
        playback.kept.keep(&seek.sim);
        if Instant::now() >= deadline {
            break false;
        }
    };
    if !done {
        playback.seek = Some(seek);
        return;
    }
    let tick = seek.sim.tick();
    playback.checked = Some(tick);
    shown.seek(seek.sim);
    recorded.ticks.clear();
    recorded
        .ticks
        .extend_from_slice(&playback.replay.inputs[..tick as usize]);
    pending.0.clear();
    control.seeking = false;
}
