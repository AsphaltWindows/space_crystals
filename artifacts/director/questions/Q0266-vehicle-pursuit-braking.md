# Q0266 — Vehicle pursuit braking: ideas A and B assessed, and a variant C

- **Date**: 2026-12-15T00:01:08-05:00
- **Blocking**: no — nothing is implemented until the user decides (the assessment 0670 asks for)
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject`; `systems/units.md` (MovementModels, Collision Response order); `systems/controls/commands.md` (turrets firing on the move)

## Question

Which rule should a turreted vehicle use when it chases a moving target: **A** (one-tick look-ahead), **B** (full-stop look-ahead), or **C**, the Director's variant (follow at the target's speed, holding it just inside Range)? If C, or A with a margin: how far inside Range should the chaser hold its target?

**The Director recommends C**, with a margin of about one tick of the chaser's top speed. A is a fair second. B doesn't fix the problem it was meant to fix: against a fleeing target it still stops dead once a cycle.

## Context

### What the code does today

- **The stop is a coast to a standstill.** Each tick (16 a second), an attacker whose target is in Range (the gap between their edges at most its weapon's Range) drops its move goal. It doesn't hold a speed: it brakes at its full deceleration until it stands still. A Seeker at full speed needs 8 ticks and 28 su to stop. Once the target is out of Range again, it restarts the chase from whatever speed it has left.
- **One tick late.** The decision uses positions from the end of the previous tick (orders run before movement), so every rule here predicts at least one tick ahead.
- **Firing on the move.** Turreted vehicles already fire while moving. A shot starts only while the target is in Range and in the turret's arc.
- **An existing look-ahead.** Narrow-arc wheeled vehicles (Raptor, Assault Bike) already sum their braking path, so that they stop with the target inside their arc.

The vehicles in scope (su: 64 to a grid unit; per tick):

| Vehicle | Model | Top speed | Accel | Decel | Range | Stop from top speed |
|---|---|---|---|---|---|---|
| Seeker (Cults) | wheeled | 8 | 1.0 | 1.0 | 4 gu | 8 ticks, 28 su |
| Raptor (GDO) | wheeled | 10 | 1.0 | 1.0 | 6 gu | 10 ticks, 45 su |
| Twister (GDO) | wheeled | 8 | 1.0 | 1.0 | 6 gu | 8 ticks, 28 su |
| Assault Bike (Syndicate) | wheeled | 12 | 1.0 | 1.0 | 5 gu (MinRange 1) | 12 ticks, 66 su |
| Demolisher (Colonists) | tracked | 3.5 | 0.3 | 1.0 | 8 gu | 4 ticks, 4.5 su |
| Lancer, Warden (Colonists); Phantom (Syndicate) | hover (drag) | about 10, 7, 9 | by thrust | no braking rate of its own | 4, 6 (MinRange 1), 5 gu | brakes by thrust against drag |

**On the entry's premise:** in today's numbers only the Demolisher brakes faster than it accelerates. The wheeled vehicles accelerate and brake at the same rate, and the hovers have no braking rate of their own. The stop-start happens anyway, because today's rule lets the vehicle coast all the way to a stop once the target is in Range.

### A worked example

A Seeker (top speed 8, Range 256 su) chases a target fleeing in a straight line at 4 su/tick, half its speed. This is worked tick by tick by hand from the rules above, not measured in a game; a test can confirm it if wanted.

| Rule | What the Seeker does | Full stops | Target out of Range |
|---|---|---|---|
| **Today** | Closes in, coasts to a dead stop within 8 ticks; the target drifts out of Range; it starts again from a standstill. | once a second (a 16-tick cycle) | about half the time |
| **A** | Rides the edge of Range at the target's speed. Its speed flickers ±1 su/tick around 4 (brake, thrust, thrust, brake), the gap 255 to 256 su of its 256. | none | never, but only just |
| **B** | Closes at full speed, brakes and comes to rest exactly at the edge. The fleeing target is out of Range the next tick, so it restarts from a standstill. | about every 18 ticks | about 45% of the time |
| **C** | Closes at full speed, eases off near its standoff point, and settles at exactly 4 su/tick a few su inside Range. | none | never |

B plans a clean stop. That is right against a target that stops, but against a target that keeps going, the planned stop is itself the problem.

### How each would look in play

- **Today:** chasers lurch, stopping and starting about once a second, and their turrets fall silent half the time.
- **A:** smooth chases at the target's speed, with a slight surge a few times a second (1 su/tick, probably invisible; perhaps visible behind slow targets). The target sits at the very edge of Range: when it speeds up or veers away, it is out of Range for a tick or two and the shot waits. A small margin (aiming a few su inside Range) fixes that.
- **B:** the cleanest arrival against a target that stops or stands still, but the same stop-start as today against a fleeing one.
- **C:** like an escort: the vehicle follows at the target's pace and keeps firing. It stops cleanly where the target stops, and brakes when the target turns toward it.

### Groups

Collisions are hard, nobody pushes, and moving units never yield. Today a stopped leader becomes a wall for the attackers behind it, which wait, creep or go round. A and C keep the leader rolling at the target's speed, so a column chasing one target keeps moving. B still stops the leader once per cycle.

### Cost

- **CPU:** negligible for all three: a few dozen arithmetic operations per chasing vehicle per tick. B's prediction is a loop of at most 12 steps (the Assault Bike's stop), like the existing arc look-ahead. The worry that B is expensive doesn't hold; its weakness is its behaviour.
- **Presumption:** B assumes the target keeps its velocity for the whole stop: up to 12 ticks (0.75 s) for the Assault Bike, 8 for the Seeker, 4 for the Demolisher. A and C assume it for one tick and correct every tick.
- **Work:** one phase each:
  - A is small: one check in the attack order, and the target's velocity added to what the order reads.
  - B is small: a stop prediction per movement model, the hovers' from thrust and drag.
  - C is a little larger: a "follow at the target's speed" goal for the three movement models with momentum (wheeled, tracked, hover), whose speed control already works toward a wanted speed; the standoff point; and a stopping profile for a target that stops.
- **Goldens:** every rule changes the recorded games where a vehicle chases a moving target (at least the six vehicle games, one or two per faction). They are re-recorded after the usual proof.
- **Infantry are unaffected:** they reach any speed within one tick, so they have no stop-start.

### Edge cases (all three rules)

1. **A target as fast as the chaser or faster** never comes into Range: unchanged.
2. **A target that stops:** B and C stop cleanly at their point. A coasts in like today, ending up to 28 to 66 su inside Range.
3. **A target turning toward the chaser:** all three brake; vehicles don't reverse. Minimum ranges (Assault Bike, Warden: 1 gu) keep today's handling.
4. **A target that jinks:** A and C correct each tick. B mispredicts within its horizon and corrects late.
5. **Out of sight:** while the chaser follows a path round an obstacle, the new rule doesn't apply. It applies only while the chaser steers straight at its target.
6. **Narrow-arc turrets** (Raptor, Assault Bike): following straight behind a fleeing target keeps it ahead, in arc. Their arc look-ahead stays for when they stop.
7. **Hovers** have no braking rate. Each rule computes their braking from thrust and drag, as their arrivals already do.
8. **Determinism** is unaffected: the same arithmetic, on the previous tick's positions only.

## Options

- **A — one-tick look-ahead.** Fixes the stop-start against fleeing targets. Slight speed flicker. The target rides the very edge of Range unless a small margin is added. Small work.
- **B — full-stop look-ahead.** Clean stops against targets that stop. **Does not fix the stop-start against fleeing targets**: it stops at the edge, the target walks out of Range, and it restarts from rest. Small work.
- **C — follow at the target's speed, holding it just inside Range (recommended).** The chaser's wanted speed is the target's speed away from it, corrected by its distance from its standoff point (a margin inside Range), within its acceleration and braking. It stops cleanly where the target stops. Smooth, keeps firing, keeps groups moving. A little more work than A or B.
- **Scope:** as the entry suggests, the turreted vehicles above. Gliders keep strafing; infantry and hull-aimers keep today's rule.
- **The margin, for C or for A with one:** the Director suggests one tick of the chaser's top speed (8 su for a Seeker, 12 for an Assault Bike, at most a fifth of a tile), so that a target's one-tick surprise doesn't take it out of Range.
