# Task SQ2: build and finish SQ, queued stock purchases as a production queue (design change 0504)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and its client notes on the generated files. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

SQ wrote the whole slice but ran out of budget before its first build. Its brief, `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/sq-stock-purchase-queue.md`, is yours: its goal, checks and rules stand. Your job is to make it compile, pass and match its brief. Don't redesign it.

## Start
- **Take SQ's work:** your worktree is fresh from master, so run `git reset --hard worktree-agent-ad91607e2adcc2b69`, then `git rebase master`. The branch is SQ's one WIP commit, `792254e0`, 22 files.
- **SQ's notes:**
  - **The sim:**
    - a new `Ability::CancelPurchase` (the last variant): `stock::cancel`, `Sim::cancel_purchase` in `sim/drones.rs`;
    - the refunds of a unit leaving the game: `stock::take_purchases`, `Sim::refund_stocks`, called from `sim/removal.rs` for the unit and its passengers;
    - the gate's `check_cancel_purchase` in `gate/orders.rs`, with `Reject::NothingQueued`;
    - `Reject::StockFull` now carries the stock's item, `StockFull(ObjectKind)`;
    - the new ability is in the all-commands list of `testing/commands.rs`.
  - **The client:**
    - `PanelCommand::CancelPurchase` on V (slot 11) for every stock, in `templates/parts.rs`, shown only while a purchase runs (`Conditions::shows`). `hint.rs` leaves it out of its every-command check;
    - the slot constant is `CANCEL_SLOT` in `templates/gdo/drone_operator.rs`;
    - `stock_full_text(item)`: the mine stock's "Already carries all its mines" (`MINES_FULL_TEXT`); the drone's text is unchanged;
    - its client tests assume `Panel::get` gives `None` for a hidden slot (as with `StopRelaying`) and that the new slot is `slot(2, 3)`: check both.
  - **Expect compile errors** at other exhaustive matches on `PanelCommand` or `Ability`, in the client or `sc_ai`, and at other `Reject::StockFull` sites (`grep -rn 'StockFull\b'`).
  - **The tests** (written, never run):
    - `stock/tests.rs`;
    - `tests/mines/lay.rs` (F three times pays 75, V gives 25 back, the Twister removed gives the other 50 back);
    - `tests/drone_operator/stock.rs`;
    - the client's `tests/twister.rs` and `tests/drone_operator.rs`.
  - **`check_buy`:** a Buy with nothing in stock and no stock def now gives `Reject::LacksAbility`, where it gave `StockFull`. If a test pins the old one, say so.
- **Merged since SQ started:**
  - **MQe:** `no_two_kinds_hash_under_one_tag` in `orders/registry.rs`;
  - **GM3**, in the Director's gate: it changed `LayMine`'s registry row and `lay_mine.rs`, and added tests to `tests/mines/lay.rs`. If GM3 merges while you work, the Director tells you: rebase on it then.

## Goal
1. **Build it:** `cargo build --workspace --all-targets`, and fix what fails.
2. **Run every check of SQ's brief** until it passes:
   - re-bless the panel snapshot and regenerate the controls doc;
   - check that only the Twister's and the Drone Operator's rows moved, and the refusal texts.
3. **Review SQ's code against its brief**, and say where it differs:
   - Cancel takes the last queued purchase, the one under way included if it is the only one, and refunds it in full;
   - a destroyed carrier refunds everything queued or under way;
   - the Drone Operator's build alike;
   - V shown only while a purchase is queued.

## Commits
- Amend SQ's commit, and drop "[WIP: unbuilt]" from its message once every check is green: `SQ: queued stock purchases work like a production queue (0504)`. The message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have, marked WIP, and list which checks haven't run.

## Running beside you
- **MQb3b**, a QA pass: `qa/walkthrough/m6/` only.
- **The Director's gate** on GM3.

## Don't
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- what failed to build or pass, and the fixes;
- where SQ's code differs from its brief, if anywhere;
- the snapshot's and the controls doc's rows that moved;
- any golden or `sc_ai` row that moved, and why;
- anything left.
