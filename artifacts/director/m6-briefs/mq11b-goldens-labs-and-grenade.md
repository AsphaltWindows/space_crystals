# Task MQ11b: two goldens for M11: the Propulsion Labs' research, and the Sonic Grenade's throw, slow and Vault rearm

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build the tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7cf9e47b437030ed/target target && cargo build -p sc_sim --tests -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
A golden plays a scripted game and pins its state hash at checkpoints, with asserts of its own (`crates/sim/tests/golden/`; `docs/architecture/replays-and-golden-hashes.md` lists them). M11 built the Propulsion Labs' research and the Grenadier's Sonic Grenade, and no golden plays either. Models:
- `gdo_research` (`tests/golden/research.rs`): a GDO base researching through the real commands, its effects asserted;
- `gdo_dragonflies` (`tests/golden/dragonflies.rs`): aircraft rearming at an Airfield;
- the Specter's or the Shadebringer's rearm at a Vault, in a golden if one has it (grep `Vault` in `crates/sim/tests/golden/`), else in `crates/sim/tests/sonic_grenade/vault.rs`.

## The design (cite locations, never quote)
`factions/gdo/structures/propulsion_labs.md > Research`; `factions/gdo/units/supply_chopper.md > Cargo`; `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`; `factions/syndicate/structures/vault.md`.

## Goal
1. **`gdo_labs`**, its scenario in a new `tests/golden/labs.rs`, its test in `main.rs` beside the others: a GDO player with power and resources has a Propulsion Labs and an Airfield with a Hornet, spawned as the other goldens spawn theirs. It queues Automated Rearming and Expanded Cargo Bay through the real commands, paid. Assert: the Hornet, emptied, rearms in 160 frames before Automated Rearming and 80 after; a Supply Chopper takes 4 Peacekeepers before Expanded Cargo Bay and 8 after, a ninth staying outside.
2. **`syndicate_grenade`**, its scenario in a new `tests/golden/grenade.rs`, its test in `main.rs`: two Grenadiers throw their Sonic Grenades (one at once, one Shift-queued behind a move) at a clump of enemy infantry with a vehicle among it. Assert: the infantry in the circle are slowed for 80 frames and the vehicle isn't; R is refused after the throw (`Reject::NoSonicGrenade`); one Grenadier enters the Tunnel Network with a Vault and comes out carrying its grenade again, and throws it.
3. Bless each (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`). No other golden may move.
4. **The client's count**: `crates/game/tests/replay.rs`' `golden_games_play_back_in_the_client` plays every golden back in the client and asserts how many there are: raise it by two.
5. **Docs:** the goldens' list in `docs/architecture/replays-and-golden-hashes.md`. Cite design locations; never quote them.

## Checks, once each at the end
- the two goldens by name, twice each (a golden must pass unchanged on a second run);
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **MQ11a** (the soak): `crates/sim/tests/pairings/`, `docs/architecture/sim-scenarios-and-tests-systems.md`.
- Being merged: **M11-C** (the client, `crates/game/src/`) and **M11-Q** (tests in `crates/sim/tests/carrier.rs`, `talon.rs`, `campus_research/`, `crates/sim/src/sim/holding/service/tests.rs`).
Keep out of their files.

## Commit
One commit, `MQ11b: goldens gdo_labs and syndicate_grenade`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The sim** (`crates/sim/src/`): a fault a golden finds goes in your report, with the scenario that shows it.
- **The client** beyond the replay count; **the design**; any other golden.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- each golden: its scenario in a line, its ticks, what it asserts;
- anything found;
- the checks (each, green or not).
