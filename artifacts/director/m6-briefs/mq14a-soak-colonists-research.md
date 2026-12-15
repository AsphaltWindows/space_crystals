# Task MQ14a: the soak: the Colonists side researches

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree; logs go in your worktree's `target/`.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a171f7e0f108d8293/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The soak (`crates/sim/tests/pairings/soak/`) plays random four-faction fights through the real commands and checks the game's invariants, the books and the replays on many seeds. Its GDO, Syndicate and Cults sides research; its Colonists side doesn't. The Colonists' research is complete in the sim: six research buildings (the Fusion Core, the Structural Analyzer, the Exophysics Engine, the Psionic Amplifier, the Navigation Spire, the Relay Array), their lines of three levels and their one-offs, paid in Space Crystals and the refined resources (Essence, Flux, Alloys). The soak plays none of it, and its Colonists never hold refined resources.

## The design (cite locations, never quote)
`factions/colonists/structures/fusion_core.md`, `structural_analyzer.md`, `exophysics_engine.md`, `psionic_amplifier.md`, `navigation_spire.md`, `relay_array.md` (each `> Research`); `factions/colonists/overview.md > Alloys`, `> Essence`, `> Flux`; `factions/colonists/economy.md > Refining`; `core/tech_and_research.md > Research > Shared Rules`, `> Tech Gates`.

## The map (line numbers on master, approximate)
- `crates/sim/tests/pairings/soak/labs.rs`: the research ([`Labs`]) of the GDO, the Syndicate and the Cults: which labs research, at random, paid, some cancelled; the grant of a side's means on its first step (`granting`, about 143, and where the grants are sent: grep `DebugCommand`); the books' `paid`; the faction check that leaves the Colonists out (grep `Faction::Cults` near the top of `Labs::commands`); `Labs::after` counts each side's technologies apart (the Syndicate's by `SYNDICATE_LABS`; the Cults' likewise): **the pattern to follow**.
- `crates/sim/tests/pairings/soak/fight.rs`: `EXTRAS` (each side's extra units and structures; the Colonists' at the end: Carriers, Talons, a Star Portal, a second Shield Battery).
- `crates/sim/tests/pairings/soak.rs`: the `Tally`, its sum, its summary line and the sweep's assertions that each counter is above 0 on its total (the Cults' `cults_researched` is the latest example).
- The sim: the refined resources on `crates/sim/src/player.rs` (grep `Essence`), their books in `crates/sim/src/testing/invariants/banks.rs`, the debug commands in `crates/sim/src/command.rs` (grep `DebugCommand` for a grant of resources).

## Goal, in this order (commit after each step)
1. **The Colonists' labs research**: add the six buildings to its extras and to the labs the research picks from, with whatever their research needs (its means, the refined resources among them, granted on its first step as the other sides' are), so their technologies are queued at random, paid, some cancelled, levels 2 and 3 of a line after the level before. The books, refined resources included, must balance as they do for the others.
2. **A gated press**, if one of the Colonists' abilities is gated by one of these technologies (`grep -rn 'RequiresTech\|requires_tech' crates/sim/src/defs/colonists | head`): its units press it at random before and after the technology, a refused press counted, not issued, as the Syndicate's Refract presses are. If none is, say so in your report.
3. **Counters**, in the `Tally`, its summary and the sweep's assertions, as the others are: the Colonists' technologies completed; refined resources paid for research; any gated presses refused. The sweep asserts each is above 0 on its total when one of its games had a Colonists side.
4. **Docs:** `docs/architecture/sim-scenarios-and-tests-systems.md`, where the soak is described: the Colonists' research, its refined resources, the new counters. Cite design locations; never quote them.

If the soak finds a fault in the sim (an invariant, the books, a replay or a save diverging), don't fix the sim: stop, commit what you have, and report the seed, the failing check and what you saw.

## Checks, once each at the end
- the soak by name, in release (`cargo test --workspace --release --test sim_game pairings::soak -- --ignored`), after your last change;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M15-PB3**, pursuit braking and the hull-aimers (`crates/sim/src/orders/`, `crates/sim/src/movement*`, `combat/turret.rs`, the goldens it re-records). It changes how some vehicles fight, not what the soak checks; the Director merges you both.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `MQ14a: the soak: the Colonists side researches`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim** (`crates/sim/src/`), **the client**, **the computer players**: tests only.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the labs and their means; the gated press (or none); the counters and their totals on the sweep; the docs; the checks (each, green or not); any fault the soak found in the sim; any gap.
