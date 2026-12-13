# Task M8-CA4a2: finish the Carrier's golden `colonists_carrier`: its timing, its moments as asserts, its `.json`, the counts and the docs' lists

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M8-CA4a's brief for the design locations and its goal 1 only (the golden; the soak is another agent's): `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-ca4a-carrier-golden-and-soak.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs.

**Context: M8-CA4a filled 140k in 50 calls** by reading whole files: the soak's `fight.rs`, the golden harness, `golden/main.rs`' docs, `git show eb9233a1` (its docs' lines are very long), the carrier tests' helpers and `carrier.md`. Don't read those whole:
- read `colonists::carrier()` (the end of `crates/sim/tests/golden/colonists.rs`) and its test in `golden/main.rs`, and grep for anything else;
- never open a golden's `.json`;
- cut long lines (`| cut -c1-200`);
- grep a run's output, never read it whole (M8-CA4a's last run is in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/c1.log`).

Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works.

## Your first command
Your worktree starts at origin/master. Bring in M8-CA4a's work in progress (one commit, `0abf8528`), seed your build cache from an idle one (built at master's code), and build, in the background:
`git cherry-pick 0abf8528 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad412dab19f6e1af2/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M8-CA4a stopped (its report)
- `colonists::carrier()` and its test in `golden/main.rs`: compiles, plays to the end (`CARRIER_END` 3600); its `during` is debug `eprintln!`s, no asserts yet.
- **The scenario**: map `open(48,28)`.
  - P1: a Star Portal (id 1, tile (5,8)), a Navigation Spire (2, (2,15)), Egress Nodes 3 (1,1), 4 (1,4) and 5 (36,3, a spotter); Talons A = 6 at (12,15) and B = 7 at (12,17).
  - P2 (GDO): a Rocketman 8 (18,16), a Raptor 9 (24,8), a Peacekeeper 10 (37,14), Dragonflies 11 (46,27) and 12 (44,27), a Missile Turret 13 (tile (46,1)).
  - Trained: the Carrier 14, Talons 15 and 16.
- **Its timeline as run**:
  - t1 SetResources 1000; t3 Train Carrier (out at t962); t4 and t5 Train Talon twice.
  - t5: A and B Attack the Rocketman (dead at t37).
  - t1000: SetRally on 14; Talons 15 and 16 delivered aboard at t1362 and t1762.
  - t1300 and t1306: A and B Enter (aboard at t1372 and t1500).
  - t1550: the Carrier moves to (16,8); t1850: Launch on the Raptor (15, 6, 7, 16 out at t1850, 1858, 1866, 1874); t1880: the Carrier moves to (20,8); the Raptor dead at t2096.
  - t2150: all four Enter (aboard t2201 to t2240).
  - t2400: the Peacekeeper moves to (37,6), then a queued Move back to (37,16) at t2401; P1 sees it only from t2520 to t2536 (the launch given at t2500 came before it was seen and launched nothing).
  - t2800: the Dragonflies attack the Carrier; no `ThrownOut` by t3600.

## Goal, in this order (amend after each)
1. **Retime**, with a run after each change:
   - the damaged Talon (A after the Rocketman: check its HP) and the whole one board inside Talon 15's charge window (t1362 to t1490), so the whole one is Charged first and the damaged one repaired;
   - the second launch at about t2522, while the Peacekeeper is seen, so two leave and two stay aboard when it leaves sight (0590);
   - the Carrier destroyed (more attackers, earlier, or a longer game) with a `ThrownOut` for each Talon aboard and a Charged one overcharged as it leaves.
2. **The aura**: once the Raptor is dead, Talons moved near the Carrier (not Enter), their Shields gaining at the aura's rate inside its 6 grid units (more than the natural rate a tick; a `thread_local` across `during` and `expect` would do).
3. **The moments as asserts** in `during`, by tick and event (Charged: `sim.passengers(14)[i].charge.is_charged()`; overcharged: `sc_sim::overcharge::raise(o) > 0`): delivered aboard; the whole Talon Charged first; the damaged one repaired; each launched Talon's order and the Charged ones' Overcharge; the stopped launch with two aboard; the aura; the thrown-out Talons. The debug `eprintln!`s removed.
4. **Its `.json`**: `SC_BLESS=1 cargo test --workspace --test sim_golden golden_colonists_carrier`; then the whole `sim_golden` green with no other golden moved.
5. **The counts and docs**: `golden/main.rs`' module docs (sixty → sixty-one; the Colonists' fifteen → sixteen), `crates/game/tests/replay.rs` (60 → 61), and the two docs' lists as M8-7 did for the Psion (`git show eb9233a1 -- docs/architecture/replays-and-golden-hashes.md docs/architecture/sim-scenarios-and-tests-factions.md | cut -c1-200`).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA3b** (the Carrier's client), then **M8-CA4a3** (the Carrier's arm in the soak: `crates/sim/tests/pairings/soak/`). Keep out of those.

## Commit
Amend M8-CA4a's commit as you go, its subject at the end `M8-CA4a: the Carrier's golden colonists_carrier and the docs' lists`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the sim's code** (a bug the golden finds goes in your report with its tick and a failing test), **other goldens**, **the client** (but `replay.rs`' count), the soak, the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only M8-CA4a's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines: the golden's moments with their ticks (as asserted); anything it found; the counts and docs; design gaps; the checks (each, green or not). Then **Handoff**, at most 2 lines, for M8-CA4b (the QA scenes: which moments make good shots, with their ticks).
