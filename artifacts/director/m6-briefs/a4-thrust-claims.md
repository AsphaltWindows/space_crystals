# Task A4: The Prism's thrusts claim their charges, and refuse their own position (0492, 0493); a test of 0489

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on phases, reading, tests, comments, budget and handoff apply. **This is a small phase, in `crates/sim` with one client check, and your budget is 70 tool calls, a hard limit.**

## Where things stand
- **The thrusts** are `crates/sim/src/thrust.rs`. Read its module comment first: the order, the burst, the store, and three placeholder marks that the design now answers.
- **The gate's check** is `check_thrust` in `crates/sim/src/sim/gate/orders.rs`: `Reject::LacksAbility`, then `Reject::NoCharges` (`thrust::charges_left`).
- **The panel's R** greys through the gate's probe (`crates/game/src/command_ui/interface/conditions/probes.rs`, the `PanelCommand::Thrust` branch). Its tests are in `crates/game/src/command_ui/interface/tests/prism.rs`.

## The design
- `factions/syndicate/units/prism.md > Placeholder stats`: the Thrust line and the three lines after it (`grep -n -i 'thrust' ...`).
- The change entries `artifacts/designer/changes/0492-prism-queued-thrusts-claim-charges.md` and `0493-prism-burst-unstoppable-no-zero-thrust.md`, with their Verification sections.
- For the test of 0489: `artifacts/designer/changes/0489-unfinished-drop-offs-take-no-deliveries.md`.

## Goal
1. **Claims (0492):** each thrust given or queued claims one remaining charge; a charge is still spent only when its thrust starts.
   - Derive the claims from the unit's queue: its Thrust orders that haven't spent their charge yet. No new state, so a cancelled thrust releases its claim by itself, whether it was cancelled by a new order without Shift or by Stop.
   - While every charge left is claimed, the gate refuses a Thrust with the unavailable-command feedback (`Reject::NoCharges`, or a new `Reject` if its text doesn't fit), and R greys. The design greys R, so the gate refuses a Thrust without Shift too.
   - Remove the "a thrust that starts with no charge left ends at once" path: it can no longer happen.
2. **A thrust at its own position (0493, point 2):** a Thrust aimed at a point the unit stands on is refused, with the unavailable-command feedback (a new `Reject` with its text). No charge is spent or claimed. This replaces the thrust along its facing.
   - A queued thrust whose point the unit stands on when it starts isn't in the design. As a placeholder, it ends at once without spending its charge. Say so in your report.
3. **An order during a burst (0493, point 1):** as built. Move and Stop steer only the drift, and a new thrust waits for the burst to end. Replace that placeholder mark with the design's line.
4. **The placeholder marks:** settle Q0198's (`thrust.rs` and the gate) and the two "not in the design" marks in `thrust.rs`, citing `prism.md > Placeholder stats`.
5. **The hash:** no new state. No golden should move; if one does, find out why.
6. **0489's test**, in `crates/sim/tests/recruit_gathering/`: a Recruit carrying 2 crystals, right-clicked onto an unfinished own Storage, assists it and still carries 2. Once the Storage completes, its next delivery there counts. The resolution's test is already in `rules.rs`; don't repeat it.

## Tests
- **0492's Verification:**
  - with 3 charges, R and Shift-clicks on three points: R greys at once, and a fourth Shift-click is refused;
  - Stop during the first burst: the burst still carries the full 3 GU, and R is available again, with 2 charges left;
  - a new order without Shift releases the claims too.
- **0493's Verification:**
  - a thrust, then Stop at once: the full 3 GU;
  - a second thrust given mid-burst starts when the first ends;
  - R on the Prism's own position is refused, and the charge count is unchanged.
- **The client:** R greys once every charge left is claimed, in `tests/prism.rs`.
- Update the existing tests of the removed path and of the thrust along its facing.

## Don't
- Don't touch the scans (phase AQ may run beside you) or the Laser Battery (A5).
- Don't change the burst, the drift or the charges' count.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines: the claims, both `Reject`s and their texts, the placeholder, the tests, and whether any golden moved.
