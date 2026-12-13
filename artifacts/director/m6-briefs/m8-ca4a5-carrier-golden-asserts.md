# Task M8-CA4a5: the Carrier's golden `colonists_carrier`: its moments as asserts, its `.json`, the counts, the docs' lists, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs.

**Context: the last two agents on this golden filled 140k by reading and running too much.** The scenario is done and timed. Don't re-derive or retime it:
- read only `colonists::carrier()`'s `during` and `expect`, its `PREV` map and its gain check (the end of `crates/sim/tests/golden/colonists.rs`), by `grep -n` then `sed -n 'A,Bp'`, 40 lines at most;
- never open a golden's `.json`;
- cut long lines (`| cut -c1-200`);
- grep a run's output, never read it whole.

**Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works.

## Your first command
Your worktree starts at origin/master. Bring in the work in progress (one commit, `828f2595`), seed your build cache from M8-CA4a2's worktree (idle, built at that commit), and build, in the background:
`git cherry-pick 828f2595 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad2fc9c13a8d9eada/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`factions/colonists/units/carrier.md`; design changes 0586 (its Verification), 0587, 0589, 0590.

## The moments, as M8-CA4a2's last run showed them (debug prints, not asserted)
The ids: P1's Talons A = 6 and B = 7; the trained Carrier 14 and Talons 15 and 16. P2: the Dragonfly 8, the Raptor 9, the Peacekeeper 10, Rocketmen 11 to 13.

1. **Delivered aboard**: 15 at t1362 and 16 at t1762 (`Boarded` in the tick of its `UnitProduced`).
2. **Boarding**: 6 and 7 Enter at t1420 and t1430, aboard at t1446 and t1454.
3. **Charged** in the order they boarded: 15 at about t1490, then 6, then 7.
4. **The launch on the Raptor**, ordered at t1850: 15, 6, 7 and 16 leave at t1850, 1858, 1866 and 1874. The Charged ones leave overcharged (`sc_sim::overcharge::raise(o) > 0`); 16, mid-charge, doesn't. The Raptor dies at t2044.
5. **The re-entry**: at about t2200 the Dragonfly 8 hits Talon 16 (71 HP, 10 Shields). All four Enter at t2250 and board in this order: 16 at t2370, 7 at t2375, 6 at t2380, 15 at t2393. 16 is repaired to full HP aboard; 7 is Charged first (about t2503, not yet seen).
6. **The aura**: 16 gains the natural 0.25 a tick outside it (t2170 to 2342) and 0.375 inside it (t2344 to 2369, and t2522 to 2539). One tick right at the 6 grid unit boundary read 0.375 while outside. Check with a margin: inside under 5.5 grid units from the Carrier, outside over 6.5; leave out the ticks in between.
7. **The stopped launch**: the launch on the Peacekeeper at t2522: 16 and 7 leave at t2522 and t2530, then the stream stops. At about t2560: the passengers are exactly [6, 15], and the Peacekeeper 10 is alive but not visible to P1.
8. **The destruction**: the Carrier moves at t2600 to (15,20) over the Rocketmen and dies at t3121. 6 and 15 are thrown out, both Charged by then, so both overcharged as they leave.

The ticks may shift by a few once the debug prints go. Read them from your own run.

## Goal, in this order (amend after each)
1. **The record**: in `during`, a `thread_local` record reset at t1, holding:
   - each `Boarded`, `TalonLaunched` and `ThrownOut` with its tick (the last two with `raise(o) > 0` for the Talon);
   - each Talon's first tick Charged aboard (`sim.passengers(ObjectId(14))[i].charge.is_charged()`);
   - the tick 16 reaches its maximum HP aboard;
   - the aura's counts, from the existing `PREV` map and gain check: inside and gaining 0.375, outside and gaining 0.25;
   - the passengers and the Peacekeeper's visibility to P1 at about t2560.
   Remove every debug `eprintln!` (the event print, the gain trace, the `t % 16` trace).
2. **Run once** (`cargo test --workspace --test sim_golden golden_colonists_carrier -- --nocapture`, with one temporary print of the record at the end), and read the ticks.
3. **`expect`**: assert each moment above against those ticks as constants (each with a short comment saying which moment it is, citing the design's location where it helps, never quoting it). Remove the temporary print.
4. **Bless**: `SC_BLESS=1 cargo test --workspace --test sim_golden golden_colonists_carrier`, then the whole `sim_golden` (green, no other golden moved).
5. **The counts and docs**:
   - `golden/main.rs`' module docs: sixty to sixty-one, the Colonists' fifteen to sixteen;
   - `crates/game/tests/replay.rs`: 60 to 61;
   - `colonists_carrier` added to the two docs' lists as M8-7 added the Psion's (`git show eb9233a1 -- docs/architecture/replays-and-golden-hashes.md docs/architecture/sim-scenarios-and-tests-factions.md | cut -c1-200`).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA4a4** (the Carrier's soak arm and invariant N2: `crates/sim/tests/pairings/soak/`, `crates/sim/src/testing/invariants/`). Keep out of those.

## Commit
Amend the commit as you go, its subject at the end `M8-CA4a: the Carrier's golden colonists_carrier and the docs' lists`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The scenario's commands** (unless a moment can't be asserted as it stands: then say so), **the design** (a gap goes in your report), **the sim's code** (a bug goes in your report with its tick), **other goldens**, **the client** (but `replay.rs`' count), the soak, the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only this commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the moments as asserted, with their ticks; anything new it found; the counts and docs; the checks (each, green or not). Then **Handoff**, at most 2 lines, for the QA scenes (the moments that make good shots, with their final ticks).
