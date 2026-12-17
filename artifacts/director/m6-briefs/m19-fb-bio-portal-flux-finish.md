# Task M19-Fb: finish M19-F (the Bio Portal's prices; a unit's price in Flux): compile, test, the values, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M19-F's work in progress (one commit, written but never compiled), seed your build cache from its worktree, and build, in the background:
`git cherry-pick b6fdeefae && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0c42bb1bb8ee7f09/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -80`

## The design (cite locations, never quote)
- `factions/colonists/structures/bio_portal.md` (Produces); `factions/colonists/units/psion.md > Placeholder stats` (Cost); `factions/colonists/units/slinger_missile.md` (Cost); `factions/colonists/overview.md > Flux`. Refining (`factions/colonists/economy.md > Refining`) is designed but not built: a player's Flux is a counter that only `DebugCommand::SetResources` changes, so in a game a Psion can be queued only with Flux set that way.

## The values (balance values to playtest; never change one to make a test pass)
| What (the Bio Portal's recipes, `defs/colonists/structures/bio_portal.rs` about 34 and its test about 100) | Build | Design |
|---|---|---|
| Legionnaire (out in Sabre form) | 100 Space Crystals, 10 s | 100, **15 s** (240 frames) |
| Slinger (out in Missile form) | 125, 12 s | **100**, **15 s** |
| Psion | 150, 25 s | **50 Space Crystals and 150 Flux**, **15 s** |

## What is done (M19-F's commit, coded from this map: don't trace first; trace only what then fails)
- `Recipe::flux` (`#[serde(default)]`, `defs/structures/production.rs` about 146); `flux: 0` in every other recipe literal.
- `Player::spend_flux`, `credit_flux` (`player.rs` about 177) and their unit test `flux_spends_are_checked_and_credits_saturate`.
- `QueueEntry::flux` (`production/queue.rs` about 84); `Refusal::Flux` (`production.rs`) and `Reject::InsufficientFlux` with its Display (`gate/reject.rs`), both appended last so encodings stay stable.
- `production/queuing.rs`: `Candidate.flux`; `serve` checks Flux after Supplies. `sim/producers.rs`: the payment about 136, the refunds on a cancel about 172 and on destruction about 222. The banks' invariant doc names `spend_flux`.
- The client: `BuildPrice::plus_flux`, `BuildPrice::of_recipe` (`crates/sim/src/construction/site.rs`); `NO_FLUX_TEXT` with its `refusal_text` and `reject_text` arms (`command_ui/.../feedback.rs`); `price_text` adds "+ N Flux" (`hint.rs`); in `command_ui/interface/conditions.rs` about 316, every `PanelCommand::Train`, as `TrainFrom` was, is priced with `of_recipe`, so each Train button's hint names its price, as Build's and Research's do (the Director keeps this). The button greys through the gate probe (`conditions/probes.rs`): `InsufficientFlux` greys it with "Not enough Flux".
- The computer players: none trains a Psion (the Colonists' `train_army`, `crates/ai/src/factions/colonists.rs` about 309, trains Sabre Legionnaires and Drones), so none can wait for Flux: no change.
- **Not compiled, not tested.** A `match` on `Reject` or `Refusal` without a wildcard may need its arm.

## Goals, in this order (amend your commit after each)
1. **Compile** `--workspace --all-targets`, warnings included. Only producers' lists (units) pay a recipe's Flux; construction, Warp In and stage upgrades don't read it: say so in `Recipe::flux`'s doc, and add a defs test that no recipe outside a producer's list sets Flux (so one can't be free by mistake).
2. **The price in Flux's tests**: the sim's (queuing pays both; with 149 Flux the queue is refused, `Reject::InsufficientFlux`; a cancel refunds both; a destroyed producer's queue refunds both); the client's (with 149 Flux the Psion's button is greyed with "Not enough Flux"; its hint names "50 Space Crystals + 150 Flux"), beside the client's tests of a greyed Train button (`grep -rln 'Not enough' crates/game/tests | head`).
3. **The values**, as the table: `defs/colonists/structures/bio_portal.rs` lines 33 to 41 and its test about 100; `RECIPE` in `defs/colonists/units/slinger_missile.rs` and `units/psion.rs`; each doc comment giving a number says the new one; `grep -rn` the old numbers in `docs/` (a guide or architecture doc giving a price or time says the new one; where a playtest guide covers the Psion, it says Flux comes from the debug resources until refining is built).
4. **The design's checks as tests**: `crates/sim/tests/psion.rs` about 87 to 110 pins 150 Space Crystals and 400 frames: rewrite it to the design's checks (with 50 Space Crystals and 150 Flux, set by `DebugCommand::SetResources`, queuing a Psion takes both and it comes out 240 frames later, the tick from `ProductionQueued` to `UnitProduced` checked against a Legionnaire's; with 149 Flux the queue is refused; a cancel refunds 50 and 150); a Legionnaire out of the Bio Portal 240 frames after it is queued; a Slinger costs 100 and comes out 240 frames after.
5. **The rest**: the full run (below); each test the values move (a Legionnaire's or Slinger's arrival tick, a fight's winner): its expectation moved, checked by hand (240 frames against 160 or 192), its doc saying why; a failure the values don't explain is a fault: report it. **The goldens** (the Colonists' computer player trains Legionnaires, so its games move): for each that moves, the first tick a value touches it (a Legionnaire, Slinger or Psion queued) against the tick where it first differs; re-record (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), each listed in your commit message with what moves it; a script's assert that moves: a tick-exact one to its tick, its doc saying why; the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`).

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit: amend the one you cherry-picked, its subject `M19-F: the Bio Portal's prices; a unit's price in Flux` (no `WIP`). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number**, **any rule** but the price in Flux, **refining** (designed, not built: not yours), **the computer players' code** (none trains a Psion).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the compile (what it needed); the price in Flux's tests (sim, client); the values (what `docs/` held); the design's checks (each, green or not); the tests the values moved (each, why); the goldens re-recorded (each, the first touched tick against the first changed one); the checks (each, green or not); any gap.
