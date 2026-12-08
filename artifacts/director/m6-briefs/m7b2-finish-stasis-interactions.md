# Task M7b-2: finish M7b, Stasis's interactions: 0562's buffs, the tests, the docs, the checks (design changes 0538, 0539, 0552, 0562)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs but M7b's (below). Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need: start from the functions named here.

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-a49a93dc9463ecd0d`, one commit, `M7b: ... WIP` (`ba9ddc9c`), whose author ran out of context. It builds, and `cargo test --workspace --lib -- stasis` passes (23); nothing else has been run. Its brief, for what was to be built and tested: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m7b-stasis-interactions.md` (its Goal and Tests; **not** its item 8, the Prism relay: its design changed (0563, 0564) and it is a later phase's).

## What its author built (read `git show ba9ddc9c --stat`, then these)
- **Orders:** `stasis::holds` in `Object::holds_orders` (`crates/sim/src/orders.rs`); `orders::run` already holds its orders, and `Orders::give` replaces or appends the queue as the design says (checked by reading only).
- **Targeted casts:** `stasis::untouched` checked once in `may_cast_on` (`crates/sim/src/sim/cast_on.rs`) for every targeted unit cast (so an Overcharge on a unit in stasis is refused: 0562); `stasis::takes` returns a `Result` naming a Transport's delay.
- **Carriers:** `check_load` refuses a unit in stasis and `step_loads` drops a Load of one not yet sent (`SimEvent::OrderDropped`) (`crates/sim/src/sim/holding/carriers.rs`); a carrier in stasis loads and unloads nothing; a unit in stasis boards and enters nothing (`step_entries`, `sim/network/entries.rs`).
- **Collisions:** `body_of` (`crates/sim/src/movement/scratch.rs`) makes a unit in stasis an idle obstacle (no velocity or heading, stationary, not crushable); `yielding::can_yield` false for it; `air::separate` doesn't push it.
- **Aircraft services:** in stasis, its landing frame kept (`step_landings`), no flight to land (`fly_to_structure`, `fly_to_runway`), no rearming (`landing::rearm`); a supply chopper does no run (`economy/supply_run::step`, `Sim::departure`).
- **Queued Stasis:** refused at its turn, dropped by `step_casts`; a Transporter in stasis: `step_transports` lands the unit at the frozen caster.
- **New `Reject`s** (`crates/sim/src/sim/gate/reject.rs`): `TargetInStasis`, `TargetBeingTransported`.

## Goal
1. **0562's buffs** (`artifacts/designer/changes/0562-nothing-affects-a-unit-in-stasis.md`): no new timed effect reaches a unit in stasis: skip it in `buffs::give` (`crates/sim/src/buffs.rs`, its `reached` filter), so a Prayer-mobile's Inspire or Suppress over it gives it nothing.
2. **The tests**, in a new file beside `crates/sim/src/sim/stasis/tests/frozen.rs` (with `sim/stasis/tests.rs`' helpers): every item of M7b's Tests list but the relay's, and 0562's Verification (an Overcharge on an own unit in stasis refused, energy unchanged; Inspire and Suppress over it give it nothing). Where a test shows a real bug, fix the code and say so in your report.
3. **The docs:** `crate::stasis`'s module docs, `docs/architecture/combat.md`'s Stasis entry, and the movement doc's crushing and yielding sections (`grep -rln 'Friendly yielding' docs/`).
4. **The checks**, once each, at the end:
   - `cargo test --workspace --no-fail-fast` to the end (no golden may move: one that does is a finding, report it, don't re-bless);
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - `cargo test --workspace --test sim_game design_citations` (it refuses quoted design text after a citation in comments: cite, don't quote).
   Fix what fails. **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.
5. **The commit:** amend M7b's one commit and drop ` WIP` from its subject; its message keeps ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Running beside you
- **E7** (the Star Portal and the Talon): new defs, `kind_registry!`, the portals' recipes, the client's kinds and panels, a new golden. Keep out of those.

## Don't
- **Not yours:** the Prism relay (`crate::relay`: a later phase, 0563 and 0564), the stasis shell's look and the client's refusal texts (E11).
- **The design:** don't change its rules or numbers.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: 0562's buffs; the tests (and any real bug found, with its fix); the docs; the checks and what you fixed; anything left.
