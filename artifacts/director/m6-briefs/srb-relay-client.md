# Task SRb: The Relay in the client, and its QA

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 90 tool calls, a hard limit.** This is a client phase. The sim's Relay is built, so change no rule of it.

## Why
- **The design:** read these as they stand:
  - `factions/syndicate/units/laser_battery.md > Relay` and `> Placeholder stats`;
  - `factions/syndicate/units/prism.md`;
  - the change entries 0434 (the Prism's panel: Q Move, R Thrust, X Stop, and A Attack while armed) and 0498 (the link ranges are measured centre to centre; each Battery locks onto the nearest Prism that leads to the target).
- **The sim is built:**
  - **SRa** built the order, the chain, the lock, the armed Prism and its summed surges. Read its Built entry in `artifacts/director/plan.md` ("SRa The Relay, as a sim mechanic"): `OrderKind::Relay { prism }`, `relay::check` (the gate's search through the owner's Prisms), `Object::relay` (`Relay::Lock(chain)`, `Relay::Armed(batteries)`), and the rejects `RelayUnreachable`, `Relaying` and `NoRelayTarget`.
  - **A5** aligned the surge with 0494 and blessed the golden `syndicate_relay` ("A5: merged" in the same file; its handoff names `HeldBeams`).
- **The old brief** `artifacts/director/m6-briefs/m6sr-relay.md` is the source of the client's part: its Goal, its "The design: answers since the plan" and its QA screenshots. SC hasn't merged, so skip its 0433 point on smoke.

## The client since that brief
- **Order rows:** `crates/game/src/command_ui/orders.rs` has one row per order kind (`ROWS`, `orders::row(kind)`). SRa left the Relay's client handling as placeholders; it is now that row.
- **Panels:** they are built from the def's parts (`command_ui/interface/templates/parts.rs`, `PARTS`). The snapshot test of every kind's panel is `interface/tests/panels.snapshot.txt`; bless it with `SC_BLESS=1`, for your changes only.

## Goal
1. **The targeting:**
   - **Relay** on the deployed Batteries' panel starts a target pick.
   - **While it picks,** it highlights the Prisms that every selected Battery can reach. That set is the gate's: a Prism whose centre is within the reach of a Battery's centre, and every Prism chained to one of those at the link range. Take it from the sim (`relay::check`'s search, exposed read-only if needed), never a copy of the rule.
   - **A click on a highlighted Prism** sends `Relay { prism }`. Any other click follows the row's pattern for a target the order can't take.
2. **The beams:** while Batteries relay, draw each Battery's beam to its locked Prism and along the chain to the armed Prism, from `Object::relay`'s chain. Also draw the armed Prism's shots, as the Battery's beam is drawn (SLc's `ShotStyle`).
3. **The panels:**
   - **A relaying Battery** offers Stop Relaying, Relay (another target Prism) and Amplify. Amplify is live only while the armed Prism has a target; otherwise it is greyed with the gate's reason (`NoRelayTarget`).
   - **The armed Prism** gets A Attack (0434), live only while it is armed, and greyed or absent otherwise, as the row's convention does.
4. **The controls doc:** regenerate it, as m6-common says.

## Tests
- **Client tests:**
  - the highlight set against the sim's: 0498's Verification 1, a Prism at exactly 8 GU centre to centre is highlighted and one at 8.1 GU isn't;
  - a click on a highlighted Prism sends `Relay { prism }`;
  - the relaying Battery's panel, and the armed and the unarmed Prism's panels.
- **The panel snapshot:** blessed, with only the Battery's and the Prism's rows changed.
- **QA screenshots,** as m6-common says:
  - the highlights over a chain of two Prisms;
  - the beams from two Batteries through the chain;
  - the armed Prism's panel with A;
  - the relaying Battery's panel.
- **No golden moves:** `cargo test --workspace --test sim_golden`.
- `cargo test -p space_crystals`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
- **AQf:** six sim test files.
- **R4:** the stock's purchase rule, in `crates/sim/src/stock.rs`. It may touch the client's Buy condition in `command_ui/interface/`.

Keep to the Relay's rows and parts.

## Don't
- **The sim:** don't change its relay rules, ranges or rejects. A read-only accessor for the client is fine.
- **Other kinds:** don't change any other kind's panel or rows.
- **Other paths:** don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 8 lines:
- the targeting and the highlight set: where the client gets it;
- the beams;
- the panels, and the snapshot's changed rows;
- the screenshots' paths;
- anything the docs don't settle, as a placeholder, which the Director files as a question.

Commit in your worktree: `Relay: the client (targeting, highlights, beams, panels) and its QA`.
