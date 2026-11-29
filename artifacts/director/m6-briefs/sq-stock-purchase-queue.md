# Task SQ: queued stock purchases work like a production queue (design change 0504)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and its client notes on the generated files. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 55 tool calls, a hard limit.**

Design change 0504 (`artifacts/designer/changes/0504-stock-purchases-like-production.md`, answering Q0208) makes a carrier's queued purchases a production queue. It replaces the rule as built, where a press is final and lost when the carrier dies.

## Why
- **The design:**
  - `systems/mechanics/spawned_objects.md > Stock and purchase`, with `systems/mechanics/production.md > Common rules`;
  - `factions/gdo/units/twister.md > Placeholder stats`, its panel's V Cancel Purchase;
  - `factions/gdo/units/drone_operator.md`, its Build Drone and its panel.
- **As built:** `crates/sim/src/stock.rs` (`Stock`, `refusal`, `start_buying`, `step`), `Ability::Buy`, and the Twister's and the Drone Operator's panel templates in `crates/game/src/command_ui/interface/templates/gdo/`. The tests are in `crates/sim/tests/mines/` and `crates/sim/tests/drone_operator/`.

## Goal
1. **The sim:**
   - **Cancel** removes the last queued purchase, the one under way included if it is the only one, and refunds its full cost;
   - **a destroyed carrier** refunds every purchase still queued or under way;
   - **the Drone Operator** buys one at a time, by the same rules: cancelling a build under way refunds it, and so does dying.
2. **The client:**
   - the Twister's **V: Cancel Purchase**, shown while a purchase is queued;
   - the Drone Operator's panel: its cancel as its doc's panel has it. If the doc names no key, give it the Twister's V, marked as a placeholder of ours;
   - **a bug from M6's walkthrough:** the Twister's F (Buy Mine) on a full stock is refused with "Already carries a drone". Each kind gets its own refusal text, by its doc;
   - re-bless the panel snapshot and regenerate the controls doc (m6-common's client notes). Check that only the Twister's and the Drone Operator's rows moved.
3. **Tests,** by 0504's Verification, in the sim (and the panel's in the client):
   - with 0 of 3 mines, F pressed three times: 75 SC paid;
   - V: 25 SC back, and two purchases left;
   - the Twister destroyed mid-purchase: the remaining 50 SC refunded;
   - the Drone Operator's Build Drone cancelled, and its Operator killed mid-build: refunded each time;
   - V shown only while a purchase is queued, and the full stock's refusal text.
- **The hash:** a new command or state may need a tag. Take the next above the highest in its namespace (`artifacts/director/hash-tags.md`, the rule since 2026-11-29), and name it in your report.
- **The order tag test** (`orders/registry.rs`, `no_two_kinds_hash_under_one_tag`, MQe's) covers every `OrderKind`: add any new variant to it.

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the mines and drone tests (`grep -lE 'mines|drone_operator' crates/sim/tests/sim_*.rs`) and `cargo test -p sc_sim --test sim_game`;
- `cargo test --workspace --test sim_golden`: a golden that buys and loses a carrier mid-purchase may move. Re-bless only that one, and say why it moved;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- `cargo test -p space_crystals`, the lib and `--test game`;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `SQ: queued stock purchases work like a production queue (0504)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **GM3** (design change 0503, a group's Lay Mine): `OrderKind::LayMine`, the magic box's code and `sim/mines.rs`. Keep out of them.

## Don't
- **The mines' laying, trigger or damage:** GM3 and the built code own them.
- **QA shots:** a later QA pass takes them.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the sim's queue, cancel and refund, and the Drone Operator's;
- the client's keys, the refusal text, and the snapshot and controls doc;
- the tests, the hash, and any golden or `sc_ai` row that moved, and why;
- anything left.
