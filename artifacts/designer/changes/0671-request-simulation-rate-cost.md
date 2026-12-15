# 0671 — Request for Director input: cost of raising the simulation rate to 24 or 32 fps (no design change yet)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**: none changed. Context: `core/scale.md > SimulationFrame > FramesPerSecond - 16`.

## What changed and why
**Nothing is decided.** The user asks the Director to estimate the cost of raising **FramesPerSecond from 16 to 24 or to 32**, before deciding. Please reply with a question file (QNNNN).

**Why it came up**: the user plans infantry movement in **strides** (real per-frame steps from a repeating per-unit stride cycle, average = speed; to be specified). At 16 fps each stride step is 62.5 ms. Separately, a higher rate would give finer timing granularity (attack phases, cooldowns) and lower command latency. Smoothness is not the concern: the client already interpolates between ticks (render alpha).

**What we'd like to know** (for 24 and for 32):
1. **Conversion work**: every value written in frames or per-frame units (attack phases, durations, cooldowns, speeds in su/frame, accelerations in su/frame², drag per frame, turn rates per frame, regen per frame, etc.), in the sim, tuning data and tests. Can it be done mechanically (a scale factor), and what doesn't scale cleanly (e.g. integer frame counts that become fractional, per-frame drag ratios, which need exponent conversion rather than division)?
2. **Runtime cost**: CPU per second of game (pathfinding, collision, vision, AI), and any headroom concern for large battles.
3. **Behaviour risk**: anything that would play differently after conversion (rounding, collision response, which depends on single-frame acceleration, glider loops, determinism, replays — old replays would no longer play back?).
4. **Your recommendation**: 24 vs 32 vs staying at 16, and a rough size of the job.

The design docs' frame-based numbers would be converted by the Designer if the user goes ahead. **Note from the user**: almost all numbers, frame counts included, are still placeholders awaiting the numbers pass, so exact preservation of today's values matters less than the structural cost (code, tests, data formats, replays).

**Addendum (user, 2026-12-15): the start jitter.** The user considers a Brood War-like **random 0–2 frame start delay** on player orders important for infantry, so a group's movement doesn't look uncannily synchronized (in Brood War: every player-issued order, walkers only, applied when the unit starts its new path; the walk cycle then starts at step one, so the stride is offset by the same amount). The concern is its cost in reaction time, on top of the normal wait for the next tick:

| Rate | 1 frame | 0–2 frame jitter, worst case |
|---|---|---|
| 16 fps | 62.5 ms | 125 ms |
| 24 fps | ~42 ms | ~83 ms |
| 32 fps | ~31 ms | 62.5 ms |

Two options under consideration:
- **a. Brood War's way**: random 0–2 frame start delay, stride from step one (costs reaction time, large at 16 fps).
- **b. Random stride phase, no delay**: every unit sets off on the next tick, each at a random point of its stride cycle (or a randomly shortened first step); footsteps desync without delaying anyone's departure.

Please include in your reply: whether (a)'s latency at each rate is acceptable in your view, any technical concern with either (e.g. determinism of the random draw, per-unit RNG, replays), and how this weighs on 16 vs 24 vs 32.

## Implementation impact
None until the user decides. Don't change the rate yet.

## Verification
—
