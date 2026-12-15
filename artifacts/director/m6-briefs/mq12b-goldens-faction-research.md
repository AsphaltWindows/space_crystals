# Task MQ12b: three goldens: the Syndicate's, the Cults' and the Colonists' research

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each step needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build the tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a089b026fb9b566ac/target target && cargo build -p sc_sim --tests -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
A golden plays a scripted game and pins its state hash at checkpoints, with asserts of its own (`crates/sim/tests/golden/`; `docs/architecture/replays-and-golden-hashes.md` lists them). The Syndicate's, the Cults' and the Colonists' research are complete in the sim, and no golden plays any of it. Models: `gdo_research` (`tests/golden/research.rs`: a GDO base researching through the real commands, its effects asserted) and `gdo_labs` (`tests/golden/labs.rs`: effects before and after, in frames).

## The design (cite locations, never quote)
- **The shared rules**: `core/tech_and_research.md > Research > Shared Rules`, `> Tech Gates`, `> Faction Exceptions` (the Cults' research is staffed by Recruits).
- **The Syndicate**: `factions/syndicate/structures/optics_lab.md`, `chemical_plant.md`, `null_chamber.md`, `forge.md`, `orbital_command.md` (each `> Research`); Refract: `factions/syndicate/units/shadebringer.md > Refract`.
- **The Cults**: `factions/cults/structures/gunworks.md`, `grease_pit.md`, `scrap_hangar.md`, `temple.md` (each `> Research`).
- **The Colonists**: `factions/colonists/structures/fusion_core.md`, `structural_analyzer.md`, `exophysics_engine.md`, `psionic_amplifier.md`, `navigation_spire.md`, `relay_array.md` (each `> Research`); the Stasis Shield's gate in the Shield Battery's doc (`grep -rln 'Stasis Shield' artifacts/designer/design/factions/colonists | head -3`).

## Goal
Each golden in its own new file in `tests/golden/`, its test in `main.rs` beside the others, its player spawned with power and resources as the other goldens spawn theirs, research through the real commands, paid. **Pick technologies whose effect a golden can assert with the design's numbers** (a stat raised, a time shortened, an ability allowed), and say which in your report.
1. **`syndicate_research`**: one line technology of one lab, its effect asserted before and after; and **Refract**: a Shadebringer's press refused before its technology (`Reject::RequiresTech`), cast after it, the Shadebringer refracting.
2. **`cults_research`**: a staffed lab (the Gunworks, or another whose technology's effect is easy to assert): research queued with no Recruit inside makes no progress; Recruits enter and it progresses, faster with more of them, as the design says; the technology's effect asserted after; a Recruit released mid-research slowing it.
3. **`colonists_research`**: one line's three levels at one building, in order (level 2 refused before level 1 completes, if the design says so), each level's effect asserted; and the Stasis Shield's gate: a Shield Battery's press refused before its technology, cast after.
4. Bless each (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`; check how in `main.rs` if the name differs). No other golden may move.
5. **The client's count**: `crates/game/tests/replay.rs`' `golden_games_play_back_in_the_client` plays every golden back in the client and asserts how many there are: raise it by three.
6. **Docs:** the goldens' list in `docs/architecture/replays-and-golden-hashes.md`. Cite design locations; never quote them.

## Checks, once each at the end
- the three goldens by name, twice each (a golden must pass unchanged on a second run);
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M15-PB3**, pursuit braking and the hull-aimers (`crates/sim/src/orders/`, `crates/sim/src/movement*`, `combat/turret.rs`): it re-records the existing goldens its rules move; keep to your new files, `main.rs`'s registrations and the client's count. If your goldens have turreted vehicles attacking moving targets, the Director re-records them after its merge.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `MQ12b: goldens syndicate_research, cults_research and colonists_research`, amended as you go (commit after the first golden passes). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim** (`crates/sim/src/`), **the client's code** (only the count in its replay test), **the computer players**, **any other golden**.
- **The design.** A gap or contradiction goes in your report (a golden that can't assert what the design says, because the sim does otherwise, is a fault: report it, don't bend the golden to it).
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each golden (its technologies, what it asserts, green twice or not); the client's count; the docs; the checks (each, green or not); any fault or gap.
