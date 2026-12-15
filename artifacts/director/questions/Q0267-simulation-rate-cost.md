# Q0267 — Raising the simulation rate to 24 or 32: cost, risks, and the start jitter

- **Date**: 2026-12-15T00:06:54-05:00
- **Blocking**: no — nothing changes until the user decides (the assessment 0671 asks for)
- **Docs**: `core/scale.md > SimulationFrame`

## Question

1. **The rate:** stay at 16, or move to 24 or 32? **The Director recommends 32 if the rate changes at all**, done in the two steps below, and soon: every week of work adds more per-tick numbers and tests to convert.
2. **The start jitter:** (b), a random stride phase with no delay, works at any rate. (a), Brood War's 0–2 frame delay, is acceptable in the Director's view at 24 or 32, not at 16.
3. **The docs' units** (for the Designer and the user): after the change, should the design write timings in seconds and speeds per second, which makes the rate a technical constant that can change again for free? Or should it write frames at the new rate?

## Context

### Where the rate lives today

- **One constant, 16, and a rounding helper from seconds.** Only the Cults' abilities and two rearm times are written in seconds; energy and HP regeneration are written per second. All of these convert themselves.
- **Almost everything else is written per tick, by hand:**
  - 39 weapons, each with 4 phase lengths in ticks (aim, firing, cooldown, reload), some only 1 to 3 ticks long;
  - about 195 other durations in ticks (landing, take-off, pick-up, unfolding…);
  - 162 build, training and research times in frames;
  - speeds in su per tick (85), accelerations and decelerations per tick² (72), turn rates per tick (51), projectile speeds (52), drag ratios per tick;
  - 12 timings in the computer players;
  - a few cadences on the tick counter (path re-checks, replay checkpoints every 64 ticks).
- **Tests:** about 9,000 lines of tests mention ticks, in some 630 of 680 test files. Only 98 use the rate constant; the rest hard-code tick counts and per-tick distances. All 109 recorded games (goldens) would change.
- **Replays** store inputs per tick and state checks every 64 ticks, with no rate or version field. An old replay would load, then fail its checks.

### 1. Conversion work

- **32 is exact; 24 is not.** At 32 every whole tick count doubles and stays whole. Speeds halve and accelerations quarter exactly in the sim's floating point. At 24, 46 of the 175 phase and duration counts become fractions (a 1-tick firing phase becomes 1.5), and speeds and accelerations round everywhere. The numbers being placeholders makes rounding acceptable, but 24 turns a mechanical conversion into hundreds of small judgement calls, and makes every test that computes its expectation by hand harder to redo.
- **What doesn't scale by a factor, at either rate:**
  - drag, which multiplies speed each tick (its ratio converts by an exponent, and its thrust with it, to keep the same top speed);
  - the energy pools' fixed-point arithmetic;
  - the counter cadences;
  - the computer players' timings;
  - the "creep" of a blocked unit, which is one tick's acceleration;
  - stop distances and turning arcs, which are sums over ticks and come out slightly different at a finer step.

### 2. Runtime cost

- **CPU per second of game rises in proportion:** ×1.5 at 24, ×2 at 32. Movement, collisions, combat and the computer players all run every tick. Path searches run per order or re-check, and their cadence would be converted to stay per second.
- **The recorded worst case is a 250 v 250 battle:** 0.49 ms per tick on average and 4.4 ms at worst. At 32 that is about 16 ms of CPU per second of game on average (under 2% of a core), and a worst tick of 4.4 ms in a 31 ms tick (14%).
- **No headroom concern for large battles.** These numbers come from earlier perf runs; the sim has grown since, so the Director would measure again before deciding.

### 3. Behaviour risk

- **Movement changes a little everywhere.** At a finer step, stop distances, wheeled turning arcs, glider loops and collision responses (which act on one tick's acceleration) come out slightly different. With placeholder numbers that is acceptable, but every recorded game and many tests move.
- **Determinism is unaffected:** the same arithmetic, the same order of phases.
- **Old replays won't play back.** The Director would add the rate to the replay and scenario format, so that an old replay is refused with a clear message instead of failing its checks. The recorded games are simply recorded again.

### The start jitter

| Rate | One tick | (a) 0–2 frames, worst case | (a) plus the wait for the next tick, worst case |
|---|---|---|---|
| 16 | 62.5 ms | 125 ms | about 190 ms |
| 24 | 42 ms | 83 ms | about 125 ms |
| 32 | 31 ms | 62.5 ms | about 94 ms |

- **(a) at 16 is too slow for micro.** Up to about 190 ms from the click to the first step is noticeable when dodging or retreating infantry. At 24 it matches Brood War's own feel, which ran at about 24 frames a second. At 32 it is comfortably quick.
- **(b) costs no reaction time at any rate.** Every walker sets off on the next tick, each at a random point of its stride cycle, so footsteps and, with real stride steps, positions desync at once. It gets most of the visual effect for free. A blend is possible at 32: (b), plus a 0–1 frame delay (at most 31 ms) if more spread is wanted.
- **Determinism, either way:** draw the random value from a hash of the game's seed, the unit and the tick (a stateless draw). It is the same on every machine and in every replay, independent of the order units are processed in, and needs nothing new in replays.
- **Delayed orders under (a):** a unit whose start is delayed holds its new order pending for those ticks. The client should still show the order's marker at once, so the click feels answered.

### The size of the job, and how to do it safely

1. **Step 1, at 16, no change in play.** Unit-aware helpers (seconds, per second, per second², drag per second, turn per second) are added. The defs, the sim's constants and the computer players' timings are rewritten in them, and the tests' tick counts where they can be. **Proof: every recorded game and test passes unchanged at 16.** About 2 to 3 phases.
2. **Step 2, the switch.** The constant goes to 32 (or 24). Then: the drag and fixed-point conversions; the tests whose expectations are hand-computed sums are fixed; every recorded game is recorded again; the rate goes into replays. About 4 to 8 phases, mostly tests (about 4,500 of them).

In all, roughly 6 to 11 phases, a few days at today's pace. Step 2 touches most files, so other sim work pauses while it lands, which is the real cost. Step 1 alone already makes any later change of rate cheap, and could be done first, whatever the decision.

## Options

- **Stay at 16.** No cost. The stride step stays 62.5 ms. Use (b) for the jitter.
- **24.** ×1.5 CPU. An inexact conversion: many rounding calls, harder test fixes. (a) is acceptable.
- **32 (recommended if the rate changes).** ×2 CPU, still well within budget. An exact conversion of every whole tick count. Half the command latency. (a) is comfortable; (b) or a blend work too.
- **Either way:** step 1 (rate-independent defs at 16) is worth doing first, and is provably free of play changes.
