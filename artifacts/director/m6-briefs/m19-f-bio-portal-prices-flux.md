# Task M19-F: the Bio Portal's prices (the Legionnaire 15 s; the Slinger 100 and 15 s; the Psion 50 Space Crystals and 150 Flux, 15 s): a unit's price in Flux

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a8c02b9e38e0b7d54/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- `factions/colonists/structures/bio_portal.md` (Produces); `factions/colonists/units/psion.md > Placeholder stats` (Cost); `factions/colonists/units/slinger_missile.md` (Cost); `factions/colonists/overview.md > Flux`. Refining (`factions/colonists/economy.md > Refining`) is designed but not built: a player's Flux is a counter that only `DebugCommand::SetResources` changes, so in a game a Psion can be queued only with Flux set that way.

## The values (balance values to playtest; never change one to make a test pass)
| What (the Bio Portal's recipes, `defs/colonists/structures/bio_portal.rs` about 34 and its test about 100) | Build | Design |
|---|---|---|
| Legionnaire (out in Sabre form) | 100 Space Crystals, 10 s | 100, **15 s** (240 frames) |
| Slinger (out in Missile form) | 125, 12 s | **100**, **15 s** |
| Psion | 150, 25 s | **50 Space Crystals and 150 Flux**, **15 s** |

## What is built (read only what each edit needs)
- `Recipe` (`defs/structures/production.rs` about 129): `cost` (Space Crystals), `frames`, `requires`, `supplies` (paid and refunded with the crystals).
- The queue's payment and refunds: `sim/producers.rs` about 138, 175 and 221 (`spend_supplies`, `credit_supplies`); `Player` (`player.rs`: `crystals`, `supplies`, `alloys`, `essence`, `flux`; `spend_supplies` and `credit_supplies` about 164 to 175); the banks' invariant, `testing/invariants/banks.rs`.
- The client's prices: `command_ui/interface/conditions.rs` about 314 (`BuildPrice::crystals_and_supplies`), how a button is greyed when its price can't be paid and the refusal it gives.

## Your calls, made (the Director's; technical)
- **A unit's price in Flux**: a `flux: u32` field on `Recipe` beside `supplies` (`#[serde(default)]`, 0 for none), paid and refunded with the crystals by the same paths as Supplies (`Player::spend_flux`, `credit_flux`, as Supplies'); a recipe is queued only when every part of its price can be paid; a cancel refunds every part; the banks' invariant covers Flux as it does Supplies. The client's `BuildPrice` carries Flux; the Psion's button is unavailable when the player lacks either, with the usual refusal feedback naming what is missing (as for crystals or Supplies).
- **The computer players**: a Colonists player that would queue a Psion without the Flux must not wait for it for good: check how the AI picks what to train (`crates/ai/`); if it would wait, the smallest change that skips a recipe whose Flux it lacks; report it. Nothing else of theirs.

## Goals, in this order (amend your commit after each)
1. **The price in Flux**, as above: the sim (the field, the payment, the refund, the refusal), the client (the price, the greyed button and its feedback), their unit tests.
2. **The values**, as the table; each def's doc comment giving a number says the new one; the defs' own tests that pin them moved, citing the doc; `grep -rn` the old numbers in `docs/` (a playtest guide or an architecture doc giving a price or time says the new one; where a guide covers the Psion, it says Flux comes from the debug resources until refining is built) and `crates/ai/`.
3. **The design's checks as tests**: with 50 Space Crystals and 150 Flux, queuing a Psion takes both, and it comes out 240 frames later; with 149 Flux, the Psion's button is unavailable (a client test) and the sim refuses the queue; cancelling the queued Psion refunds 50 and 150; a Legionnaire comes out of the Bio Portal 240 frames after it is queued; a Slinger costs 100 and comes out 240 frames after.
4. **The rest**: the full run (below); each test the values move (a unit's arrival tick, a fight's winner): its expectation moved, checked by hand (the new time against the old), its doc saying why; a failure the values don't explain is a fault: report it. **The goldens**: for each that moves, the first tick a value touches it (a Legionnaire, Slinger or Psion queued), against the tick where it first differs; re-record (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), each listed in your commit message with what moves it; a script's assert that moves: a tick-exact one to its tick, its doc saying why; the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`). **The computer players**, as above.

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M19-F: the Bio Portal's prices; a unit's price in Flux`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number**, **any rule** but the price in Flux, **refining** (designed, not built: not yours), **the computer players' code** beyond keeping a Colonists player from waiting for Flux it can't get (below).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the price in Flux (the sim, the client; its tests); the values (what `docs/` and `crates/ai/` held); the design's checks (each, green or not); the tests the values moved (each, why); the goldens re-recorded (each, the first touched tick against the first changed one); the computer players (would a Colonists player wait for Flux; what you changed); the checks (each, green or not); any gap.
