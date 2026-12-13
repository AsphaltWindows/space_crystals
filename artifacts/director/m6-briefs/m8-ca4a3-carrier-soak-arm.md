# Task M8-CA4a3: the Carrier's arm in the Colonists' soak, with its counters

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs.

**Context: M8-CA4a filled 140k in 50 calls by reading whole files.** `crates/sim/tests/pairings/soak/fight.rs` is about 650 lines: never read it whole. Find what you need with `grep -n`:
- the Colonists' `EXTRAS`;
- the Psion's arm (its 10 s cycle and its tally counters: `disables`, `anchors`, `shifts`, `psion_taken`, `psion_refused`, `psion_preserves`), the model for yours;
- where the tally is printed.

Read only those, 40 lines at a time. Cut long lines (`| cut -c1-200`). Grep a run's output, never read it whole.

**Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works.

## Your first command
Your worktree starts at origin/master (the Carrier whole in the sim). Seed your build cache from an idle one (built at master's code) and build the soak in release, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad412dab19f6e1af2/target target && cargo test --workspace --release --test sim_game --no-run -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`factions/colonists/units/carrier.md` (Carrying Talons, Rally into the Carrier, Service aboard, Launch Talons, Destroyed, In stasis).

## As built
- **The soak**: `crates/sim/tests/pairings/soak/fight.rs` and `soak.rs`; run the Colonists' with `SOAK_ONLY=colonists cargo test --workspace --release --test sim_game pairings::soak -- --ignored --nocapture` (the filter is lowercase).
- **The Carrier in the sim**:
  - orders: `OrderKind::Enter(Target::Object(carrier))` for a Talon; `OrderKind::LaunchTalons(Target)` (an enemy object: Attack; a point: Attack-move; Shift queues);
  - the Star Portal's rally on a Carrier (`SetRally`) delivers its Talons aboard (`Boarded` in the tick of their `UnitProduced`);
  - events: `SimEvent::Boarded`, `TalonLaunched`, `ThrownOut`, `OrderDropped`;
  - `Sim::passengers(carrier)` and `held.charge.is_charged()`; an overcharged unit: `sc_sim::overcharge::raise(o) > 0`;
  - destruction: the Talons aboard are thrown out (`sim/holding/hangar.rs`; check that a `DebugCommand::Remove` of a Carrier goes through that path, or let the fight destroy one).
- **A risk M8-CA4a saw**: training at a Star Portal spends crystals, which may break the soak's books check (`testing/build_order.rs`, its `close`). Check how the soak's other arms pay for anything before you train in it; if it can't, give the Talons by the soak's own way of adding units and test the rally another way, or leave the rally out and say so.

## Goal, in this order (amend after each)
1. **Carriers and Talons in the Colonists' `EXTRAS`**, and an arm on a cycle (as the Psion's), each step a command a player gives:
   - Talons Enter a Carrier (some while it is full, so they follow it);
   - Launch Talons at the nearest enemy, and at a point;
   - a Move with a Launch Shift-queued behind it;
   - the Star Portal's rally into a Carrier, if the books allow;
   - now and then a loaded Carrier destroyed (or removed by the path that throws out).
2. **Tally counters**, each printed with the others:
   - boardings, and Talons delivered aboard;
   - launches, and Talons launched;
   - launches stopped (a launch whose enemy is lost with Talons still aboard);
   - Talons Charged as they leave (a snapshot of who was Charged the tick before), and overcharged after leaving;
   - Talons thrown out;
   - refusals (`NothingInside`, `InStasis`).
3. **Run the Colonists' soak**: green, and **every new counter above zero**. A counter at zero means the arm doesn't reach it: fix the arm, or say why it can't be reached. The invariants run in the soak: a failure is a finding (report it with its tick and a failing test), not a reason to weaken the arm.

## Checks, once each at the end
The Colonists' soak (above); `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA4a2** (the Carrier's golden: `crates/sim/tests/golden/`, `crates/game/tests/replay.rs`, two docs). Keep out of those.

## Commit
One commit, `M8-CA4a3: the Carrier's arm in the Colonists' soak`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the sim's code** (a bug the soak finds goes in your report with its tick and a failing test), the goldens, the client, the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the arm (its cycle; the rally in or out, and why); each counter's value; anything the soak found; design gaps; the checks (each, green or not).
