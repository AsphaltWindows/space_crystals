# Task M8-CA4a4: finish the Carrier's soak arm: diagnose invariant N2's break, the counters, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M8-CA4a3's brief for the arm's goals: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-ca4a3-carrier-soak-arm.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs.

**Context: the last three agents filled 140k fast by reading whole files.** `crates/sim/tests/pairings/soak/fight.rs` is about 700 lines: never read it whole. Read functions by `grep -n` then `sed -n 'A,Bp'`, 40 lines at most. Cut long lines (`| cut -c1-200`). Grep a run's output, never read it whole, and filter every cargo run (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works.

## Your first command
Your worktree starts at origin/master. Bring in M8-CA4a3's work in progress (one commit, `fbc1652a`), seed your build cache from M8-CA4a3's worktree (idle: release-built at that commit), and build the soak, in the background:
`git cherry-pick fbc1652a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa9a26f5f6015334c/target target && cargo test --workspace --release --test sim_game --no-run -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M8-CA4a3 stopped (its report)
- **The arm**:
  - where: `Fight::carriers` and `Fight::carriers_after` in `fight.rs`;
  - the Colonists' EXTRAS: Talon 8, Carrier 2, ShieldBattery 2 (the second serves the arm), StarPortal 1;
  - the 40 s cycle:
    - Enters at 0, 20 and 28 s (more Talons than fit), the Carriers moving 0.6 of the way to the meeting point and a Battery following the first one;
    - the Star Portal's rally on a Carrier at 1 s, training when the bank holds the price plus 500 (the books balanced by `Fight::paid`, added to the opening's spend in `soak.rs`);
    - odd cycles: the Battery's Stasis on the loaded Carrier at 4 to 6 s, any Carrier in stasis given a Launch;
    - launches: at the weakest seen enemy at 16 s (the empty Carrier refused), at a point at 26 s, a Move with a Launch Shift-queued at 34 s;
    - cycle 2: a `DebugCommand::Remove` of the loaded Carrier (through `remove_objects`, the throw-out path).
- **The counters**: ten, in `Tally`, printed in its summary; no values yet (`grep -o 'Carriers: [^;]*;[^;]*;'` on the "games in" line).
- **The finding**: invariant N2 breaks at tick 5281 in all four seeds of `--factions colonists,colonists --scenario dev_skirmish` (28 of 32 games green otherwise).
  - What breaks: Demolisher #97 (player 2, at 2048,1408) gains 0.375 Shields in the tick, against 0.25 and no field.
  - The nearest Battery: player 2's #108, at 2144,1568 at the end of tick 5280, about 187 su away. That is just outside a 5 grid unit aura measured centre to centre; the extra 0.125 a tick is one Battery aura's bonus.
  - The soak was green before this arm.

## Goal, in this order (amend after each)
1. **Diagnose N2.** What the Director already checked:
   - **The rule is shared.** N2 (`crates/sim/src/testing/invariants/fields.rs`, `check`) and the sim's regeneration (`crates/sim/src/shields.rs`, `step`) both use `Auras::of` and `bonus_at` (`crate::regeneration_aura`). So the distance and the radius's units are the same; don't re-read them.
   - **The sim** builds its auras at the Shields phase (`crates/sim/src/sim/phase.rs`, `observe(Phase::Shields)`, about line 287), from where every object stands then.
   - **N2** takes the union of the auras at the two checks (the tick's end and the one before), round where the object stood at either.
   - So the extra 0.125 comes from a state that differs, at the Shields phase, from both checks. Look for something that does one of these:
     - moves an aura-giver or #97 after the Shields phase in the same tick;
     - adds, removes, holds or releases a giver (a Battery, or a Carrier: aura 6 grid units, Air only) between the two.
   - **Check two leads first:**
     - tick 5281 may fall about 10 s into an even cycle, the arm's `DebugCommand::Remove` of a loaded Carrier (the throw-out path);
     - the arm's own Battery (the second, which follows a Carrier), not only #108.

   - **Phases after the Shields phase that move or change objects:** the economy, `step_service_aboard`, `step_holding` and `step_launch_talons` (`sim/phase.rs`, lines 308 to 375).
   - **A hint from the golden (M8-CA4a2):** at one tick on the Carrier's 6 grid unit boundary, a Talon gained the aura's bonus while it stood outside the disc at the check.

   Run that game alone (`SOAK_ONLY='colonists,colonists --scenario dev_skirmish'`, as the soak's filter reads it). For tick 5281, print at every phase (the `observe` hook; grep how a test passes one, or use a temporary print you remove after):
   - #97's Shields and position: the phase where they jump is where the extra 0.125 comes from;
   - every aura-giver's id, kind, owner, position and held state, at the Shields phase and at each check.

   The one that is wrong:
   - **the invariant** (it checks against another rule or other positions than the sim's design-cited rule): fix N2 to the aura's rule and phase, with a test of the case that broke;
   - **the sim** (the aura reached a unit the design's rule leaves out: `systems/mechanics/shield_regeneration_aura.md`): a failing test in the sim, and the fix if it is small and plain; else report it with the test and leave the soak red for the Director.

   **Don't weaken the arm** to dodge the case.
2. **The whole Colonists' soak** (`SOAK_ONLY=colonists cargo test --workspace --release --test sim_game pairings::soak -- --ignored --nocapture`): green, and every Carrier counter above zero. A counter at zero (launches stopped and Charged on leaving are the likeliest): fix the arm so it reaches it, or say why it can't be.
3. **The checks**, then ` WIP` dropped.

## Checks, once each at the end
The Colonists' soak; `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings` (the arm has an `#[expect(clippy::too_many_arguments)]`); `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA4a2** (the Carrier's golden: `crates/sim/tests/golden/`, `crates/game/tests/replay.rs`), and soon **M8-CA4b** (QA scenes: `qa/walkthrough/m8/`). Keep out of those.

## Commit
Amend M8-CA4a3's commit as you go, its subject at the end `M8-CA4a3: the Carrier's arm in the Colonists' soak` (and, if you fix N2 or the sim, say so in the body), ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the goldens**, the client, the AI; the sim only for a plain fix with its failing test.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only M8-CA4a3's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines: N2's cause (the invariant or the sim, the rule each used, the positions you printed) and the fix with its test; each counter's value; the checks (each, green or not); design gaps.
