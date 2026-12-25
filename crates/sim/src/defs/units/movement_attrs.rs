//! A unit type's movement numbers, one variant per movement model — `systems/units.md > Unit >
//! UnitBaseAttributes[UnitBase]`: what each model reads of them, and how a unit backs up.

use serde::{Deserialize, Serialize};

use super::MovementModel;

/// `systems/units.md > Unit > UnitBaseAttributes[UnitBase]`: a unit type's movement numbers, one variant per
/// movement model. An acceleration or deceleration of `None` is infinite: the unit reaches its speed, or stops,
/// within the tick.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MovementAttrs {
    /// `systems/units.md > TurnRateMovement`.
    TurnRate {
        /// Radians per tick.
        turn_rate: f32,
        acceleration: Option<f32>,
        deceleration: Option<f32>,
        /// Space units per tick.
        max_speed: f32,
    },
    /// `systems/units.md > StrideMovement`: the unit walks in the steps of its stride (`movement::stride`).
    Stride {
        /// Space units per tick: the average over a whole cycle.
        max_speed: f32,
        /// Radians per tick.
        turn_rate: f32,
        /// StrideCycle, seconds.
        stride_cycle: f32,
        /// StridePattern: the share of the cycle's distance each of its equal parts covers.
        stride_pattern: StridePattern,
    },
    /// `systems/units.md > FixedTurnRadiusMovement`.
    FixedTurnRadius {
        /// Space units.
        minimum_turn_radius: f32,
        forward_acceleration: Option<f32>,
        forward_max_speed: f32,
        reverse_acceleration: Option<f32>,
        reverse_max_speed: f32,
        deceleration: Option<f32>,
    },
    /// `systems/units.md > SpeedTurnRadiusMovement`: the tread law, which TrackWidth and ReverseMaxSpeed replace
    /// SpeedToTurnRadiusRatio for.
    SpeedTurnRadius {
        /// TrackWidth: the distance between the two treads' centre lines, space units.
        track_width: f32,
        /// The Silhouette's length, space units: the def's own footprint's, from one constant for both.
        length: f32,
        /// SpinFactor (k), [`DEFAULT_SPIN_FACTOR`] unless the vehicle's treads differ.
        spin_factor: f32,
        /// Speeding up either way, forward or backing up.
        acceleration: Option<f32>,
        deceleration: Option<f32>,
        /// Space units per tick: each tread's top speed, and the forward speed's.
        max_speed: f32,
        /// ReverseMaxSpeed, space units per tick.
        reverse_max_speed: f32,
    },
    /// `systems/units.md > DragMovement`: top speed is where thrust and drag balance.
    Drag {
        forward_acceleration: f32,
        omni_directional_acceleration: f32,
        /// DragRatio, the share of its velocity the unit loses a tick, written per second through
        /// [`per_sec`](crate::units::per_sec): thrust and drag balance at `(Omni + Forward) / DragRatio`, so the top
        /// speed in space units a second holds at any rate, and the velocity's decay a second within a few percent.
        drag_ratio: f32,
        /// Radians per tick.
        turn_rate: f32,
    },
    /// `systems/units.md > GliderMovement`.
    Glider {
        idle_speed: f32,
        max_speed: f32,
        acceleration: Option<f32>,
        deceleration: Option<f32>,
        max_centripetal_acceleration: f32,
        /// The radius of its idle circle, grid units; `None`: `Air::idle_circle_gu`.
        idle_circle_gu: Option<f32>,
    },
}

/// Space units: the grain a StrideMovement unit's step is a multiple of, the distance its stride covers from the
/// cycle's start rounded to it at each end of the step, so a walk along an axis
/// from a whole-numbered point stays exact in `f32`.
pub const STRIDE_STEP_GRAIN: f32 = 1.0 / 64.0;

/// A SpeedTurnRadiusMovement vehicle's SpinFactor where its doc gives none (`systems/units.md >
/// SpeedTurnRadiusMovement > SpinFactor (k)`).
pub const DEFAULT_SPIN_FACTOR: f32 = 3.0;

/// The Limit of the turning law (`systems/units.md > SpeedTurnRadiusMovement`): a vehicle this many times longer than
/// its TrackWidth, or more, has no spin.
pub const PIVOT_LIMIT: f32 = 3.0;

impl MovementAttrs {
    pub fn model(&self) -> MovementModel {
        match self {
            MovementAttrs::TurnRate { .. } => MovementModel::TurnRate,
            MovementAttrs::Stride { .. } => MovementModel::Stride,
            MovementAttrs::FixedTurnRadius { .. } => MovementModel::FixedTurnRadius,
            MovementAttrs::SpeedTurnRadius { .. } => MovementModel::SpeedTurnRadius,
            MovementAttrs::Drag { .. } => MovementModel::Drag,
            MovementAttrs::Glider { .. } => MovementModel::Glider,
        }
    }

    /// How many times its MaxSpeed a tick's step may be: a StrideMovement unit's stride steps up to its longest
    /// part's share of the cycle's distance in a tick, its MaxSpeed the average (`systems/units.md > StrideMovement`);
    /// 1 for every other model.
    pub fn stride_peak(&self) -> f32 {
        match self {
            MovementAttrs::Stride { stride_pattern, .. } => {
                let shares = stride_pattern.shares();
                shares.iter().copied().fold(0.0, f32::max) * shares.len() as f32
            }
            _ => 1.0,
        }
    }

    /// The distance a whole cycle of a StrideMovement unit's stride covers, space units: MaxSpeed × StrideCycle
    /// (`systems/units.md > StrideMovement`); 0 for every other model.
    pub fn stride_length(&self) -> f32 {
        match self {
            MovementAttrs::Stride {
                max_speed,
                stride_cycle,
                ..
            } => max_speed * (stride_cycle * crate::units::TICKS_PER_SECOND as f32),
            _ => 0.0,
        }
    }

    /// How far a tick's step may be off its share of the cycle's distance, space units: a StrideMovement unit's steps
    /// are multiples of [`STRIDE_STEP_GRAIN`] (each end of a step rounded to it); 0 for every other model.
    pub fn stride_grain(&self) -> f32 {
        match self {
            MovementAttrs::Stride { .. } => STRIDE_STEP_GRAIN,
            _ => 0.0,
        }
    }

    /// The top forward speed, space units per tick. `DragMovement`: `(OmniDirectionalAcceleration +
    /// ForwardAcceleration) / DragRatio` (`systems/units.md > DragMovement`).
    pub fn max_speed(&self) -> f32 {
        match *self {
            MovementAttrs::TurnRate { max_speed, .. }
            | MovementAttrs::Stride { max_speed, .. }
            | MovementAttrs::SpeedTurnRadius { max_speed, .. }
            | MovementAttrs::Glider { max_speed, .. } => max_speed,
            MovementAttrs::FixedTurnRadius { forward_max_speed, .. } => forward_max_speed,
            MovementAttrs::Drag {
                forward_acceleration,
                omni_directional_acceleration,
                drag_ratio,
                ..
            } => (omni_directional_acceleration + forward_acceleration) / drag_ratio,
        }
    }

    /// The most the unit turns per tick, radians, for the models with a fixed turn rate
    /// (`systems/combat.md > LocomotionOrientationConstraints`); `None` for the models whose turning depends on
    /// their speed.
    pub fn turn_rate(&self) -> Option<f32> {
        match *self {
            MovementAttrs::TurnRate { turn_rate, .. }
            | MovementAttrs::Stride { turn_rate, .. }
            | MovementAttrs::Drag { turn_rate, .. } => Some(turn_rate),
            MovementAttrs::FixedTurnRadius { .. }
            | MovementAttrs::SpeedTurnRadius { .. }
            | MovementAttrs::Glider { .. } => None,
        }
    }

    /// How the unit backs up on the Reverse order (`systems/controls/command_behaviors.md > ReversingToLocation`), for
    /// the models that reverse: a FixedTurnRadiusMovement unit by its ReverseMaxSpeed and ReverseAcceleration, a
    /// SpeedTurnRadiusMovement unit by its ReverseMaxSpeed and its one Acceleration (reverse is capped at
    /// ReverseMaxSpeed). `None` for the others.
    pub fn reverse_speed(&self) -> Option<ReverseSpeed> {
        match *self {
            MovementAttrs::FixedTurnRadius {
                reverse_max_speed,
                reverse_acceleration,
                ..
            } => Some(ReverseSpeed {
                max_speed: reverse_max_speed,
                acceleration: reverse_acceleration,
            }),
            MovementAttrs::SpeedTurnRadius {
                reverse_max_speed,
                acceleration,
                ..
            } => Some(ReverseSpeed {
                max_speed: reverse_max_speed,
                acceleration,
            }),
            MovementAttrs::TurnRate { .. }
            | MovementAttrs::Stride { .. }
            | MovementAttrs::Drag { .. }
            | MovementAttrs::Glider { .. } => None,
        }
    }

    /// SpinRate, radians per tick, for SpeedTurnRadiusMovement: the rate it turns at when stopped, treads in opposite
    /// directions (`systems/units.md > SpeedTurnRadiusMovement`): `k × 2 × MaxSpeed ÷ Length` scaled by
    /// `1 − (Length ÷ TrackWidth) ÷ PIVOT_LIMIT`, and none at or past that limit. `None` for the other models.
    pub fn spin_rate(&self) -> Option<f32> {
        match *self {
            MovementAttrs::SpeedTurnRadius {
                track_width,
                length,
                spin_factor,
                max_speed,
                ..
            } => {
                let pivot = (1.0 - length / track_width / PIVOT_LIMIT).max(0.0);
                Some(spin_factor * 2.0 * max_speed / length * pivot)
            }
            _ => None,
        }
    }
}

/// The most equal parts a stride cycle has (`systems/units.md > StrideMovement > StridePattern`: any number).
/// Placeholder (not in the design: a technical bound, which keeps the defs `Copy`).
pub const MAX_STRIDE_PARTS: usize = 8;

/// `systems/units.md > StrideMovement > StridePattern`: the share of the cycle's distance each of its equal parts
/// covers, in order; a list of up to [`MAX_STRIDE_PARTS`], read and written as a list of its shares.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct StridePattern {
    shares: [f32; MAX_STRIDE_PARTS],
    parts: u8,
}

impl StridePattern {
    /// The pattern of these shares. Panics with more than [`MAX_STRIDE_PARTS`] of them.
    pub const fn new(shares: &[f32]) -> Self {
        assert!(
            shares.len() <= MAX_STRIDE_PARTS,
            "a stride has at most MAX_STRIDE_PARTS parts"
        );
        let mut pattern = StridePattern {
            shares: [0.0; MAX_STRIDE_PARTS],
            parts: shares.len() as u8,
        };
        let mut i = 0;
        while i < shares.len() {
            pattern.shares[i] = shares[i];
            i += 1;
        }
        pattern
    }

    /// The shares, one a part.
    pub fn shares(&self) -> &[f32] {
        &self.shares[..self.parts as usize]
    }
}

impl Serialize for StridePattern {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.shares().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for StridePattern {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let shares = Vec::<f32>::deserialize(deserializer)?;
        if shares.len() > MAX_STRIDE_PARTS {
            return Err(serde::de::Error::invalid_length(shares.len(), &"at most 8 parts"));
        }
        Ok(StridePattern::new(&shares))
    }
}

/// The stride every infantry type walks by, StrideCycle in seconds and StridePattern. Placeholder
/// (`systems/units.md > StrideMovement`: the default stride, which every infantry type shares for now).
pub const DEFAULT_STRIDE_CYCLE: f32 = 0.5;
pub const DEFAULT_STRIDE_PATTERN: StridePattern = StridePattern::new(&[0.4, 0.1, 0.4, 0.1]);

/// A model's numbers for backing up ([`MovementAttrs::reverse_speed`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ReverseSpeed {
    /// The top speed backwards, space units per tick: ReverseMaxSpeed.
    pub max_speed: f32,
    /// Space units per tick per tick; `None` where the design gives none.
    pub acceleration: Option<f32>,
}
