//! Deterministic math helpers.
//!
//! Basic float arithmetic and `sqrt` are IEEE-exact everywhere, but the platform's
//! `sin`/`cos`/`atan2`/`powf`… are not. The sim must call these wrappers (pure-Rust
//! `libm`) instead, so results match across machines. `glam` is built with its
//! `libm` feature for the same reason.

use glam::Vec2;

pub const PI: f32 = core::f32::consts::PI;
pub const TAU: f32 = core::f32::consts::TAU;

pub fn sin(x: f32) -> f32 {
    libm::sinf(x)
}

pub fn cos(x: f32) -> f32 {
    libm::cosf(x)
}

pub fn atan2(y: f32, x: f32) -> f32 {
    libm::atan2f(y, x)
}

/// The arcsine of `x`, radians, `[-PI/2, PI/2]`; NaN outside `[-1, 1]`.
pub fn asin(x: f32) -> f32 {
    libm::asinf(x)
}

/// The tangent of `x`, radians.
pub fn tan(x: f32) -> f32 {
    libm::tanf(x)
}

/// The square root of `x`, through `libm` like the rest of this module (IEEE-exact everywhere, as `f32::sqrt` is).
pub fn sqrt(x: f32) -> f32 {
    libm::sqrtf(x)
}

/// The cube root of `x` (the surges' `used^(2/3)`, `crate::surge::damage`), through `libm` like the rest of this
/// module.
pub fn cbrt(x: f32) -> f32 {
    libm::cbrtf(x)
}

/// `x` to the power `y`, through `libm` like the rest of this module.
pub fn pow(x: f32, y: f32) -> f32 {
    libm::powf(x, y)
}

pub fn degrees_to_radians(deg: f32) -> f32 {
    deg * (PI / 180.0)
}

/// Normalize an angle to `(-PI, PI]`.
pub fn wrap_angle(a: f32) -> f32 {
    let mut a = libm::remainderf(a, TAU);
    if a <= -PI {
        a += TAU;
    }
    a
}

/// Unit vector for a facing angle (0 = east, positive = clockwise on screen, +y south).
pub fn facing_vector(angle: f32) -> Vec2 {
    Vec2::new(cos(angle), sin(angle))
}

/// Facing angle of a direction vector.
pub fn vector_angle(v: Vec2) -> f32 {
    atan2(v.y, v.x)
}

/// One turn towards a direction ([`turn_toward`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Turn {
    /// The angle turned, radians: at most the budget (a turn completed over it by a rounding counts the budget).
    pub angle: f32,
    /// Whether the facing is now the wanted direction, else it turned the whole budget and has further to go.
    pub done: bool,
}

/// How far a turn's remainder may be over the tick's budget and still complete, radians: the rounding the turn's
/// earlier ticks left in the facing. Four quarter-pi steps sum a hair short of pi, so without it a U-turn at pi/4 a
/// tick would take a fifth tick. The error is absolute, from angles up to pi (an f32's step there is 2.4e-7) and from
/// each tick's sum, so it does not shrink with a slow turner's budget; 1e-5 covers a long turn's and is far below any
/// turn a tick.
pub(crate) const TURN_ROUNDING: f32 = 1e-5;

/// Turns `facing` towards `wanted` (both in `(-PI, PI]`) the shorter way, by at most `budget` radians (`f32::INFINITY`
/// for no limit): exactly onto `wanted` when it is within the budget, or over it by no more than [`TURN_ROUNDING`].
pub fn turn_toward(facing: &mut f32, wanted: f32, budget: f32) -> Turn {
    let turn = wrap_angle(wanted - *facing);
    if turn.abs() <= budget + TURN_ROUNDING {
        *facing = wanted;
        Turn {
            angle: turn.abs().min(budget),
            done: true,
        }
    } else {
        *facing = wrap_angle(*facing + budget.copysign(turn));
        Turn {
            angle: budget,
            done: false,
        }
    }
}

#[cfg(test)]
mod tests;
