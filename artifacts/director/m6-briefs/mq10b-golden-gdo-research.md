# Task MQ10b: the golden `gdo_research`

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a15d5263f68375477/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
A golden plays a scripted game and pins its state hash at checkpoints, with asserts of its own (`crates/sim/tests/golden/`; `docs/architecture/replays-and-golden-hashes.md` lists them). M10 built the GDO's research, and no golden researches through it yet. Models:
- `gdo_supplies` (`tests/golden/supplies.rs`): a GDO base with a Career Campus;
- `riot_shield` (`tests/golden/main.rs`): shield presses.

## The design (cite locations, never quote)
`factions/gdo/structures/arsenal.md > Research`; `factions/gdo/structures/career_campus.md > Research > Shield Training`; `factions/gdo/units/peacekeeper.md > Riot Shield`; `factions/gdo/units/raptor.md`.

## Goal
A new golden, `gdo_research`: its scenario in a new `tests/golden/research.rs`, its test in `main.rs` beside the others, its `.json` blessed. The scenario:
1. A GDO player with power and resources has an Arsenal and a Career Campus, spawned as the other goldens spawn theirs.
2. It queues Missile Weapons 1 at the Arsenal and Shield Training at the Campus, through the real commands, paid.
3. A Raptor hits a target 14 before Missile Weapons 1 completes and 16 after (`SimEvent::Hit`'s damage, on a target with no armour).
4. A Peacekeeper's Raise is refused before Shield Training completes (`Reject::RequiresTech`), and its shield goes up after.

Assert each point in the test, then bless (`SC_BLESS=1 cargo test --workspace --test sim_golden golden_gdo_research`). Add the golden to the docs' list. No other golden may move.

## Checks, once each at the end
`cargo test --workspace --test sim_golden`; `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-K** (Advanced Mechanics' research): `defs/research.rs`, `defs/gdo/` (its structures' and units' defs), the client's panels and their snapshot, `docs/playtest/`, `crates/sim/tests/mechanics_research/` and its line in `tests/sim_gdo_colonists.rs`, `docs/architecture/production.md`; it may re-bless a golden that has an Advanced Mechanics. Keep out of their files.

## Commit
One commit, `MQ10b: the golden gdo_research: the Arsenal's and the Career Campus's research, a Raptor's raised hit, a gated shield`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code.** A golden only. A wrong number or behaviour in the code: stop and report it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 5 lines:
- the scenario, and the ticks of its checkpoints;
- the asserts;
- the checks (each, green or not).
