# Task A5: The Laser Battery's surge as one normal attack cycle (0494); the Relay's golden, docs and perf (SRa's leftovers); the Relay's marks (0498)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on phases, reading, tests, comments, budget and handoff apply. **This is a mechanic phase, mostly in `crates/sim`, with one client rule. Your budget is 100 tool calls, a hard limit.** SRb, after you, builds the Relay's client.

## Where things stand
- **The Laser Battery** (SLa, SLc): its attack's surges spend from its battery (`crates/sim/src/surge.rs`).
  - It aims once on engaging (AimDuration 8), then surges every 16 frames (Firing 1, Cooldown 1, Reload 14) without aiming again. That is `Shooter::beam_on` in `crates/sim/src/combat/phases.rs`.
  - Its def is `LASER_BATTERY_DEPLOYED` (`crates/sim/src/defs/syndicate/units/laser_battery.rs`).
  - The client draws its beam from the end of its aim while it holds a locked target (`crates/game/src/combat_effects/beams.rs`).
- **The Relay** (SRa, merged): `crates/sim/src/relay.rs` and `orders/relay.rs`; the order is `OrderKind::Relay { prism }`.
  - `relay::step` runs right before tick phase 5e. Each Battery locks onto its nearest Prism that leads to the target, and the chain is found again each tick.
  - The armed Prism's attack is `PRISM_RELAY.attack` (`defs/syndicate/units/prism.rs`). SRa copied the Battery's timings into it (8, 1, 1, 14).
  - Each armed surge sums its Batteries' own (`relay::Feed`), and each Battery's share is spent through `Volley::surges`.
  - Its tests are in `crates/sim/tests/relay/`.
  - **SRa ran out of budget** before the golden, the docs and the perf check.

## The design
- `factions/syndicate/units/laser_battery.md > Attack: constant beam with surges`, and its Placeholder stats' attack line.
- The change entry `artifacts/designer/changes/0494-laser-battery-aims-every-surge.md`, with its Verification section.
- For the golden: `laser_battery.md > Relay (ability, deployed only)`.
- `artifacts/designer/changes/0498-relay-ranges-and-prism-choice.md`, with its Verification section.

## Goal
1. **One normal attack cycle per surge (0494):**
   - Aim 2 + Firing 2 + Cooldown 2 + Reload 10 = 16 frames. Each surge aims again, and Aiming is interruptible, as it is for every weapon.
   - A new target is aimed at like any attack. Its first surge comes one cycle after the last surge at the old target, plus any turret turn.
   - Remove `beam_on`'s aim-once path. The battery's arithmetic is unchanged: a normal surge still draws twice one interval's charge.
2. **The armed Prism's attack takes the same cycle.** Share the Battery's timing constants with `PRISM_RELAY.attack`, so that the two can't drift apart.
3. **The client:** while the target is held, the beam stays drawn between surges, aim phases included (0494: "The beam stays drawn between surges while the target is held").
4. **The goldens:** `syndicate_lasers` will move. Re-bless it, and give the reason in your report. No other golden may move.
5. **SRa's leftovers:**
   - **The golden `syndicate_relay`,** made after the cycle change, as the other Syndicate goldens are (`crates/sim/tests/golden/main.rs`). Two deployed Batteries relay through a chain of three Prisms, and the armed Prism fires at a Peacekeeper. Then a Prism on the chain is destroyed, which ends the relay. Raise the golden count in `crates/game/tests/replay.rs` from 38 to 39.
   - **Docs:** the tick pipeline's line for `relay::step`, and the Relay's paragraphs in the combat and behaviour docs under `docs/architecture/` (find them with `grep -rln`).
   - **Perf:** the relay step passes once over every object each tick, and phases 5a and 5e each add a field check per unit. Measure `movement_perf` against the perf binary of master before the Relay, `/home/iv/dev/space_crystals/target/perf/cd549b89`. If a game with no relay running pays for it measurably, skip the step while no player has a relay.

6. **The Relay's marks (0498, answering Q0205, as built):** the link ranges are measured centre to centre, and each Battery locks onto the nearest Prism that leads to the target. Replace SRa's placeholder marks with citations of `laser_battery.md > Relay (ability, deployed only) > The relay`.

## Tests
- **0494's Verification:**
  - held on one target, a surge every 16 frames;
  - the target killed with another enemy in the arc: the next surge 16 frames after the last;
  - a new Battery shows 100/100 and fires full surges at once.
- **Aiming is interruptible:** a Stop during the aim fires no surge and spends no charge.
- **The armed Prism** surges every 16 frames too. Update SRa's relay tests if they assumed the old timings.
- **The client:** the beam is drawn through an aim phase at the same target.
- **0498's Verification:** a Prism whose centre is 8 GU from a Battery's centre can be relayed to, and one at 8.1 GU can't. With a nearer, unconnected Prism and a farther one on the chain, the Battery locks onto the farther one.

## Don't
- No Relay client: the panel, the highlights, the relay beams and the four placeholder match arms in `crates/game` are SRb's.
- Don't change the Relay's chain or gate, the surge's damage formula, or Amplify.
- Don't edit anything under `artifacts/`.

## Report
At most 10 lines, then the goldens and the perf numbers. Then **Handoff** for SRb, at most 5 lines: what the client reads to draw a Battery's beam and a relay's beams, and the golden's ticks where the relay starts, where the armed Prism fires and where the chain breaks.
