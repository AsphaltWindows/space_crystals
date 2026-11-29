# Task GM3: a group's Lay Mine follows the magic box (design change 0503)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 50 tool calls, a hard limit.**

Design change 0503 (`artifacts/designer/changes/0503-mines-group-lay-trigger-clearing.md`, answering Q0210) changes how a group of Twisters lays mines. Its points 2 and 3, the trigger by the centre and hard clearing, are as built. Its point 1 is yours.

## Why
- **The design:**
  - `factions/gdo/units/twister.md > Mines`, the group's Lay Mine;
  - `systems/controls/commands.md > Group Destinations (Magic Box)`.
- **As built (GMa):** `OrderKind::LayMine(at)` (`orders/registry.rs`, tag 45). Every Twister given it goes to the one point `at` and lays there (`sim/mines.rs`, `Sim::step_lays`), so a group's mines stack.
- **The magic box for a Move:** the sim gives each unit of a group its destination at the command, and stores them (`sim/commands.rs`, `orders/travel.rs`, `nav/serve.rs`). Lay Mine is to work the same way: read how Move does it and reuse it, rather than writing a second box.

## Goal
1. **A group's Lay Mine by the magic box,** by the doc's rule:
   - every selected Twister with a mine lays one, and those without one don't take part;
   - **a click outside the box:** each lays at the click point plus its own offset, so that the mines keep the group's shape;
   - **a click inside the box:** they converge as a Move does, and each lays where it stops, as near as the crowd lets it get (the MovingToLocation stop rule). The mines end up round the point, not stacked;
   - the destinations are stored at the click, as for Move.
2. **The client:** if the client sends one Lay Mine for the group and the sim spreads it, nothing changes there. If the client builds one order per unit, follow Move's path instead, so that the box is computed in one place. Say which it was.
3. **Tests** in `crates/sim/tests/mines/`, by 0503's Verification:
   - three Twisters in a line, Lay Mine well ahead of them: three mines in a line with the same spacing;
   - Lay Mine on a point among the group: they cluster, each lays where it stops, none stacked on another;
   - a Twister with no mine left is given the group's order and lays none;
   - its point 3, about 80 grenades a mine for a Grenadier at the mine's armour, if no test pins it yet (`grep -rn -i grenad crates/sim/tests/mines/`).
- **The hash:** if `LayMine`'s payload changes, its tag stays 45. If you need a new tag, take the next above the highest in its namespace (`artifacts/director/hash-tags.md`, the rule since 2026-11-29), and name it in your report.
- **The order tag test** (`orders/registry.rs`, `no_two_kinds_hash_under_one_tag`, MQe's): update its `LayMine` value if the payload changes.

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the mines tests (`grep -lE 'mines' crates/sim/tests/sim_*.rs`) and `cargo test -p sc_sim --test sim_game`;
- `cargo test --workspace --test sim_golden`: a golden whose Twisters lay as a group may move. Re-bless only that one, and say why it moved;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- `cargo test -p space_crystals`, if you change the client;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `GM3: a group's Lay Mine follows the magic box (0503)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **SQ** (design change 0504, the stock purchases): `crate::stock`, the Twister's and the Drone Operator's panels, the panel snapshot and the controls doc. Keep out of `stock.rs` and the panel templates.

## Don't
- **The mines' trigger, damage or clearing:** they are as built.
- **QA shots:** a later QA pass takes them.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- how the box is computed for Lay Mine, and the client's part;
- the tests;
- the hash, and any golden or `sc_ai` row that moved, and why;
- anything left.
