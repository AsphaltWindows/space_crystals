# Task EC1: two Agents at a flush patch; the Drone measurements again

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Tests and docs only; no change to the sim. Three economy items:

- **Two Agents at a flush patch** (`factions/syndicate/units/agent.md > Close patches and traffic`, its bullet on two Agents at a flush patch). At a patch flush against the crystal hatch, two Agents sent from the same side take the same corner. The first never leaves it, so the second waits behind it, loaded, for good, while the other corner stays empty. The design accepts this; the player's fix is to move one Agent to the far corner and order it to mine. Two scenes pin both halves.
- **`docs/architecture/economy.md`'s Drone measurements** (its Agent and Drone paragraph, ~lines 117–134). The Drone's delivery every 73 ticks and 1.75 per second, the reference field's incomes for 4 to 24 Drones, the longest gap (393 ticks within 480), the re-check's cost and the soak's µs per tick were measured before Drones were round and before 32 ticks a second, and sit beside history comparisons ("before the design's numbers", "with the earlier rules", "the stand-in", "as it first was"). Measure them again and write the figures as they are, without any history.
- **`crates/sim/tests/gathering_soak.rs`' module docs**: the re-check's cost there ("With the re-check switched off the curve is up to 0.6 per second higher…", the worst gap "up to 110 ticks shorter", "another 0.5 with 20 and 24 Drones") is also from an older measurement. Measure it again with the re-check switched off, or drop those figures if it can't be measured with what the soak has.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the gathering trips tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a593b7ce33358442d/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo test --workspace --test sim_economy agent_gathering::trips 2>&1 | grep -E '^error|FAILED|panicked|^test result' > target/ec1_base.txt`
(If `agent_gathering` isn't in `sim_economy`, find its program with `grep -n 'agent_gathering' crates/sim/tests/sim_*.rs` and use that.)

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`.
- The flush-patch scene with three Agents: `crates/sim/tests/agent_gathering/trips.rs` (~line 59, `agents_at_a_patch_flush_against_the_hatch_take_turns_from_its_corners`) and its helpers (`field`, `agents`, `gather`, `deliveries`, `income`, `is_unloading`, `gap_to_hatch`, `assert_ceiling`). Its doc comment cites `factions/syndicate/units/agent.md > Gathering rules` for the jam; point it at `factions/syndicate/units/agent.md > Close patches and traffic` instead.
- Moving an Agent and ordering it to mine: the order helpers the trips tests use (`grep -n 'fn gather\|fn move_to\|fn order' crates/sim/tests/agent_gathering/*.rs crates/sim/src/testing/*.rs | head`).
- Drones: `crates/sim/tests/gathering/` (the single Drone's trip) and `crates/sim/tests/gathering_soak.rs` (the reference field, the curve, the gaps; its `sh` block gives the release run of `saturation_curve`). The re-check: `tuning::gathering::Gathering::recheck_ticks`; switch it off for a measuring run through the ruleset the tests build (look for how the soak sets the tuning, e.g. `grep -n 'recheck' crates/sim/tests/gathering_soak.rs crates/sim/src/tuning/*.rs`), not by editing the sim.
- The µs-per-tick figure needs a release build: run the soak's command with `--release` through `lane.sh`, once. If a release build would take too long on the lane (over about 20 minutes), drop that figure instead and say so.

## Your goals, in this order (one commit of your own, `EC1: two Agents at a flush patch; the Drone measurements again`, amended after each)
1. **The base**: your first command's output.
2. **Two new scenes** beside the three-Agent one in `trips.rs`, each a `#[test]` with a doc comment that says what it pins and cites `factions/syndicate/units/agent.md > Close patches and traffic`:
   - (a) **same side**: two Agents sent from the same side to a patch flush against the hatch. Over a long window, income is one Agent's worth, every delivery by the first. The second stands loaded behind the first, its corner taken, and never delivers. Pin its spot and its load.
   - (b) **the player's fix**: the same start; once (a)'s lock-up holds, move the second Agent to the far corner and order it to mine the patch. From then on both deliver, one load each in turn, each from its own corner. The income over a later window is the hatch's full 12.5 Space Crystals per second (`factions/syndicate/units/agent.md > Gathering`, the table's row 0). Pin the tick the second's first delivery lands, as measured.
   - The three-Agent test's citation moved to the same section.
3. **The Drone figures**: each figure in `economy.md`'s paragraph measured again from its test or soak, and the paragraph rewritten with today's figures only: no history comparisons, no "before", "earlier", "stand-in" or "as it first was". Keep each figure's source named (the test or soak that measures it).
4. **The soak's module docs**: the re-check's cost measured again with it switched off, or those figures dropped; no history wording there either.
5. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: **PR2** (the Prospector's Outpost orientation: `vehicle_deploy`, `economy/army.rs`, the client's placement ghost) and **TR1** (the Subterranean Transport's pass, being merged); **EN1** (two walkers at a door, `movement/stuck.rs`, `orders/enter.rs`) may start soon. The Director merges. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch** (by name or module filter), not the whole suite: each full run holds the one lane for minutes and other agents wait behind it. `cargo fmt` runs at once, without the lane.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal after it. Its message names the two scenes and what they pin, and the figures re-measured or dropped, old → new. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **The sim**: no change under `crates/sim/src` (the tests' own helpers under `crates/sim/src/testing` are fine if a scene needs one). If a scene shows the sim disagreeing with the design, don't fix it: report it with the numbers.
- **Goldens**: none should move; if one does, stop and report.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words: the design-citation tests fail on a copied run of ten words and on design text after a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the base;
- the two scenes: what each pins (spots, ticks, incomes);
- the Drone figures, old → new, and any dropped;
- the soak docs;
- the checks.
