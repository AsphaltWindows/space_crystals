# Task M19-Fc: finish M19-F (the Bio Portal's prices; a unit's price in Flux): the moved tests, the client's test, the goldens, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M19-Fb's work in progress (one commit, compiled; its new tests written, most not yet run), seed your build cache from its worktree, and run the Colonists' sim tests, in the background:
`git cherry-pick af1d64438 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aec63d890162eabf3/target target && cargo test --workspace --test sim_gdo_colonists -- psion:: slinger:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`

## The design (cite locations, never quote)
- `factions/colonists/structures/bio_portal.md` (Produces); `factions/colonists/units/psion.md > Placeholder stats` (Cost); `factions/colonists/units/slinger_missile.md` (Cost); `factions/colonists/overview.md > Flux`. Refining (`factions/colonists/economy.md > Refining`) is designed but not built: a player's Flux is a counter that only `DebugCommand::SetResources` changes, so in a game a Psion can be queued only with Flux set that way.

## The values (balance values to playtest; never change one to make a test pass)
| What (the Bio Portal's recipes, `defs/colonists/structures/bio_portal.rs` about 34 and its test about 100) | Build | Design |
|---|---|---|
| Legionnaire (out in Sabre form) | 100 Space Crystals, 10 s | 100, **15 s** (240 frames) |
| Slinger (out in Missile form) | 125, 12 s | **100**, **15 s** |
| Psion | 150, 25 s | **50 Space Crystals and 150 Flux**, **15 s** |

## What is done (M19-F's and M19-Fb's commit, coded from this map: don't trace first; trace only what then fails)
- **The price in Flux**, compiled, no warnings: `Recipe::flux` (`defs/structures/production.rs` about 146; its doc says construction, Warp In, a stage upgrade and a deploy don't read it, and `defs::tests::only_a_producers_recipes_price_flux`, `defs/tests.rs` about 652, checks it: green); `Player::spend_flux`, `credit_flux`; `Reject::InsufficientFlux`, `Refusal::Flux`; the queue's payment and refunds (`sim/producers.rs` about 136, 172, 222); the client's `BuildPrice::of_recipe`, `NO_FLUX_TEXT`, "+ N Flux" in `price_text`, every Train button's hint priced (the Director keeps this).
- **The values** as the table: `bio_portal.rs` (the recipes and their test), `slinger_missile.rs`, `psion.rs` (`RECIPE`, its unit test pinning `flux` too). Docs: `docs/playtest/m3.md:46`, `m8.md` ("How to get it"), `m14.md:157` (the Psion's price; Flux only from a `--commands` file's `SetResources`, e.g. `qa/walkthrough/m10/arsenal_requirements.commands.json`; otherwise E is greyed "Not enough Flux"). Written, not run.
- **The design's checks, written, not run**: `crates/sim/tests/psion.rs` (helpers `portal(amplifier, crystals, flux)`, `bank`, `production_ticks`; `the_bio_portal_trains_it_for_50_crystals_and_150_flux_in_240_frames_needing_a_psionic_amplifier`, `with_149_flux_the_psion_is_refused`, `a_cancel_refunds_its_50_crystals_and_150_flux`, `a_destroyed_portal_refunds_its_queued_psions_crystals_and_flux`); `slinger.rs`'s `the_bio_portal_trains_a_slinger…` (costs 100; not out at tick 240, out at 241, queued at tick 2). `production/portals.rs`'s `a_sabre_takes_240_frames_at_the_bio_portal_and_walks_straight_out`: moved by 80 ticks, green.

## Goals, in this order (amend your commit after each)
1. **Run the written tests** (your first command) and fix what fails.
2. **Three tests in `sim_construction` the Sabre's 160 → 240 frames moves** (`production/portals.rs`): `a_bio_portal_rallied_behind_it…` (about 231) and `the_bio_portal_releases_its_units_only_through_its_a_sides…` (about 300) wait for an exit at the old tick; `a_drone_rallied_on_an_enemy_moves_to_it_and_a_sabre_attacks_it` (about 445) finds no Sabre heading. Move their ticks by 80, each doc saying why.
3. **The client's test**, in `crates/game/tests/commands/portals.rs`: with a Psionic Amplifier and a `SetResources` of 50 Space Crystals and 149 Flux, E (`slot(0, 2)`) is `Disabled`, pressing it gives `NO_FLUX_TEXT` (as `super::armory::feedback` checks), and its hint reads "E: Train Psion (50 Space Crystals + 150 Flux)" (copy `hint_over` from `junkyard.rs` about 69). `a_portal_trains_in_q…`'s doc saying the Psion is not in the game is stale: correct it.
4. **The golden `colonists_psion`** (`crates/sim/tests/golden/colonists.rs`) trains a Psion: its script's `SetResources` gives the Flux it needs (150), or the Train is refused.
5. **The rest**: the full run (below); each test the values move (a Legionnaire's or Slinger's arrival tick, a fight's winner): its expectation moved, checked by hand (240 frames against 160 or 192), its doc saying why; a failure the values don't explain is a fault: report it. **The goldens** (the Colonists' computer player trains Legionnaires, so its games move): for each that moves, the first tick a value touches it (a Legionnaire, Slinger or Psion queued) against the tick where it first differs; re-record (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), each listed in your commit message with what moves it; a script's assert that moves: a tick-exact one to its tick, its doc saying why; the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`). `docs/architecture/sim-scenarios-and-tests-factions.md` about 70 still gives the Psion's old price and time: rewrite it to the new tests.

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit: amend the one you cherry-picked, its subject `M19-F: the Bio Portal's prices; a unit's price in Flux` (drop the `WIP `). Its message ends with:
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
At most 12 lines: the written tests (each, green or not; what needed fixing); the three moved tests; the client's test; the golden's script; the other tests the values moved (each, why); the goldens re-recorded (each, the first touched tick against the first changed one); the checks (each, green or not); any gap.
