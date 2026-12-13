# Task M8-ST: a unit put in stasis drops its orders; orders to a unit in stasis are refused (the sim; design change 0584, answering Q0253)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, the sections "How you work" and "M6 in the ruleset's form (T101): your checklist": their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **Keep your context tight**: read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7dfacecb7f95cc5a/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite, never quote)
- **`systems/mechanics/stasis.md > Rules`**, its "Orders are dropped" item (new; replaces the reading that orders resume and orders given meanwhile are held) and its "Frozen in time" item (an attack sequence under way is abandoned with its orders; a process pauses and resumes). It applies to **every stasis**, whatever its source: the Shield Battery's Stasis Shield (own or enemy) and the Psion's Preserve.
- `factions/colonists/units/psion.md > Preserve` (queued and pressed without Shift alike: the orders dropped as it enters stasis; idle when it ends).
- `systems/mechanics/disable.md > Rules`: Disable is unaffected (a disabled unit keeps its orders; orders given meanwhile are held).
- Design change 0584's verification: `artifacts/designer/changes/0584-stasis-drops-orders.md` (read its Verification section only).

## As built
- `crates/sim/src/stasis.rs`: the module docs ("Frozen in place": its orders don't run, kept for afterwards; its attack sequence and turret kept; the gate gives it no ability, `Reject::InStasis` from `Sim::check_ability` for a press on it alone), `holds` ~76, `pause` ~107, `breaks_channel` ~124; where a stasis starts: `Sim::stasis(target, time)` (grep), from Preserve (`sim/cast_self.rs`) and the Stasis Shield's cast.
- `crates/sim/src/sim/cast_self.rs` ~104-135 `preserve_clears` (M8-SQ1): queued, each order behind the Preserve dropped with `SimEvent::OrderDropped`; pressed, its orders cleared **silently**, its move stopped and its attack disengaged.
- Orders given to a unit in stasis are accepted today and held (find where the gate takes a `Command::Order` for a unit in stasis).
- The client (M8-SQ2b2, running beside you) shows one "Cannot act in stasis" message (`Reject::InStasis`'s) for all the `OrderDropped`s of a unit in stasis in a tick; so **each dropped order raises its `OrderDropped`**, and a unit with no orders raises none.

## Goal
1. **A unit put in stasis drops all its orders**, whatever the source (in or beside `Sim::stasis`): its current order and its queue, each with a `SimEvent::OrderDropped` (not the Preserve step that put it in stasis), its move stopped, its attack sequence abandoned (attack disengaged); kept as built: its modes (a raised Riot Shield), a process under way (paused, resumed), a drain toggle (on, paused), a channel broken. `preserve_clears` goes (or keeps only what the general rule doesn't cover); a Preserve pressed without Shift now raises the drops too. It is idle when the stasis ends.
2. **Orders and commands given to a unit in stasis are refused** with `Reject::InStasis`, following the gate's pattern for a group (as abilities: refused for a unit in stasis alone; in a group, the units in stasis left out, the others obeying). Disable as built.
3. **Docs**: the module docs (`stasis.rs`, `cast_self.rs`), `docs/architecture` (grep "stasis"), citing locations only.

## Tests (sim, beside the stasis, Preserve and Stasis Shield tests; grep `tests/` for them)
From 0584's verification: a Psion with Move A, a queued Preserve and Move B: in stasis at A, Move B dropped (its `OrderDropped`), idle 48 ticks later; a Preserve pressed without Shift with a Move: the Move dropped (its event); a Stasis Shield on an enemy tank attack-moving: no order left when it is released, idle, still auto-targeting in range as an idle unit; a Move given to an own unit in stasis: refused `InStasis`; the same Move to a group of it and another unit: the other moves; a Legionnaire mid-conversion put in stasis finishes converting after it; a Peacekeeper's raised Riot Shield stays raised; a unit with no orders: no event; save and load with a unit in stasis: the state hash unchanged. Fix the existing tests that expected orders to resume after a stasis (each such change named in your report).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end (the AI's tests included: it may now get `InStasis` refusals); `cargo test --workspace --test sim_golden` (**none may move without the Director**: if one does, report which and why, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M8-SQ2b2** (the client: `crates/game/src/command_ui/`, `crates/game/src/interface/`, `crates/game/tests/commands/`). **The client is not yours**: don't touch `crates/game`.

## Commit
One commit, `M8-ST: a unit put in stasis drops its orders, whatever the source; orders to a unit in stasis are refused (0584)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The client** (`crates/game`), **the AI's play** (only what its tests need), **the looks**.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: where a stasis now drops the orders and what it keeps; the gate's refusal (single unit, group); the tests added and changed; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for the client (what events arrive, in which tick) and MQ8 (invariants).
