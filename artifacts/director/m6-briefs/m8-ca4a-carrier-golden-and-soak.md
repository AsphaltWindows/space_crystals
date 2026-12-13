# Task M8-CA4a: the Carrier's golden `colonists_carrier`, its arm in the soak, and the docs' lists

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. **The Carrier's phases fill 140k in 68 to 100 calls: work in the order below and amend after each step that works.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: a build can take 15 minutes. Wait for it and don't edit meanwhile.** Start no timers or sleeps of your own.

## Your first command
Your worktree starts at origin/master (the Carrier whole in the sim: the Hangar carrier, Launch Talons, the Star Portal's rally, the service aboard and the aura). Seed your build cache from an idle one (built at master's code but the service aboard) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aed557b36eb0e2744/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`factions/colonists/units/carrier.md` (all of it), design change 0586's Verification (Production, Rally, Service, Launch, Aura, Destruction lines), 0587, 0589, 0590 (the launch stops when its enemy unit dies or leaves sight).

## As built (the model: the Psion's closing phase, commit `eb9233a1`: `git show --stat eb9233a1`, then read only its golden function)
- **Goldens**: `crates/sim/tests/golden/colonists.rs` (the Psion's scenario `colonists_psion` and its helpers), `crates/sim/tests/golden/main.rs` (the scenarios' list and count), `crates/game/tests/replay.rs` (its count), each golden's `.json` written as `crates/sim/tests/golden/`'s README or module docs say; the docs' lists in `docs/architecture/replays-and-golden-hashes.md` and `docs/architecture/sim-scenarios-and-tests-factions.md`.
- **The soak**: `crates/sim/tests/pairings/soak/fight.rs` and `soak.rs` (the Colonists' arms; the Psion's arm on a 10 s cycle and its tally counters, as the model); run with `SOAK_ONLY=colonists cargo test --workspace --release --test sim_game pairings::soak -- --ignored --nocapture` (the filter is lowercase).
- **The Carrier's sim**: `crates/sim/tests/carrier.rs` and `crates/sim/src/sim/holding/service/tests.rs` (their setups show how to build each case: training at the Star Portal with a Navigation Spire, `rallied()`, boarding, a damaged Talon, Launch Talons, stasis, destruction); `SimEvent::Boarded`, `TalonLaunched`, `ThrownOut`; `held.charge.is_charged()` on what `Sim::passengers` returns; the Overcharge on a launched Talon (`crate::overcharge::holds`/`raise`).

## Goal, in this order (amend after each)
1. **The golden `colonists_carrier`**: one scripted game through the Carrier's life, by commands as a player gives them: a Navigation Spire and a Star Portal; the Carrier trained (W); the portal rallied on it and Talons delivered aboard; a damaged Talon right-clicked onto it (repaired, the full-HP one Charged first); Launch Talons on an enemy unit (the stream, the Charged ones overcharged); a second launch stopped when its enemy leaves sight (the rest stay aboard); the aura near a damaged Talon; the Carrier destroyed (the Talons thrown out, a Charged one overcharged). Assert along the way the moments that matter (as the Psion's golden does), then write its `.json` by the golden's documented way; the counts in `golden/main.rs` and `replay.rs` (61); the docs' lists. No other golden may move.
2. **The soak's Carrier arm**: the Colonists' arm gets Carriers with Talons on a cycle (as the Psion's): Talons Enter, the portal's rally into a Carrier, Launch Talons at an enemy and at a point, Shift-queued behind a Move, and a Carrier destroyed now and then if the soak's fights don't already; tally counters (boardings, delivered aboard, launches, Talons launched, launches stopped, charged on leaving, thrown out, refusals), each printed. Run the Colonists' soak: green, and **every new counter above zero** (one at zero: the arm doesn't reach it; fix the arm, or say why it can't be reached).
3. **The checks.**

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (all green: the new one written, none other moved); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; the Colonists' soak (above).

## Running beside you
**M8-CA3b** (the Carrier's client: `crates/game/src/command_ui/`, `combat_effects`, `crates/game/tests/`, `docs/playtest/controls.md`). Keep out of the client but `replay.rs`' count.

## Commit
One commit, `M8-CA4a: the Carrier's golden colonists_carrier, its arm in the soak, and the docs' lists`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the sim's code** (a bug the golden or the soak finds goes in your report with its tick and a failing test, unless it is a one-line fix you can show: then say so), **other goldens**, **the client**, the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines: the golden (its moments and their ticks); the soak's arm (each counter's value); anything the golden or the soak found; design gaps; the checks (each, green or not). Then **Handoff**, at most 2 lines, for M8-CA4b (the QA scenes: which moments of the golden make good shots).
