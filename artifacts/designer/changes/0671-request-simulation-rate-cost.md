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

## Implementation impact
None until the user decides. Don't change the rate yet.

## Verification
—
