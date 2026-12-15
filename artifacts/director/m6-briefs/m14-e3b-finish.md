# Task M14-E3b: Low-Latency Control for a defeated player's units, the raw-read allowance, the checks (finishing M14-E3)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (rebased on master), seed your build cache from its idle one (built at nearly this code), and build, in the background:
`git cherry-pick 9a298f5a1 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab1271bf627e0903e/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The commit gives three Colonists one-offs their effects and is tested (a full run had one failure, below): Charge Accelerators and Hangar Fabricators as `Effect::Work` on the Carrier (`Job::Charge`, `Job::Repair`), read in `step_service_aboard`; Low-Latency Control as `Effect::Acceleration`, read by `tech_effects::accelerated` in the movement accessors, with a fast path for a unit whose owner has no acceleration effect (`Research::may_accelerate`, a bit per player). Three things are left.

## Goal, in this order (amend the commit after each)
1. **A defeated player's units keep the speed.** Every research effect reads its object's owner or, for a unit that turned neutral, the research it kept (`o.owner.or(o.kept_research)`: `crates/sim/src/tech_effects.rs`, about lines 204, 256 and 271; `core/game_rules.md > On Defeat`). The acceleration reads `owner` only, at two places in `crates/sim/src/augmentation/stats.rs`: the fast path's condition (about line 112, `research.may_accelerate(self.owner)`) and `augmented_movement`'s call (about line 138, `accelerated(*movement, research, o.owner, o.kind)`). Make both read `owner.or(kept_research)`. A test beside `a_defeated_players_units_keep_their_research_when_they_turn_neutral` (`crates/sim/tests/research/neutral.rs`: its three-player game and its defeat, by the last structure destroyed, are the model): a Colonists player's Drone, with Low-Latency Control granted, keeps its raised top speed (9.6) once its player is defeated and it turns neutral; one of a player without the research stays at 8.
2. **The raw-read allowance.** `augmentation::raw_reads::no_code_reads_a_unit_s_stats_past_the_accessors` (program `sim_cults`) fails on the `u.movement` read in `crates/sim/src/ruleset/check.rs` (about line 243): it checks a kind's movement model, not a unit's stat. Add it to `ALLOWED` (`crates/sim/tests/augmentation/raw_reads.rs`, about line 26), in the entries' form, with that reason.
3. **The subject:** `M14-E3: Charge Accelerators, Hangar Fabricators and Low-Latency Control` (without `(WIP)`), the message ending as it does.

## Checks, once each at the end
- your test by name, and `cargo test --workspace --test sim_cults augmentation::raw_reads`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M13-B1b**, building the Cults' Blight Payload: `crates/sim/src/blight.rs`, `crates/sim/src/sim/blight.rs`, `Sim`'s state, the tick's phases; none of your files.
- The Director's merge gates, one build at a time beside you.

## Commit
The cherry-picked commit is yours: amend it. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The effects' numbers or forms**, **the Carrier's service** beyond what the compiler asks, **the other one-offs** (Plasma Drills, Compact Storage: another phase), **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 5 lines: the two reads and the test (its name, what it shows); the allowance; the checks (each, green or not).
