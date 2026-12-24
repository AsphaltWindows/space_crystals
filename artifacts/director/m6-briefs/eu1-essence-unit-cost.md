# Task EU1: a unit may cost Essence

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The first unit that costs Essence. The Shield Battery costs **100 Space Crystals + 100 Essence** at the Heavy Portal (`factions/colonists/units/shield_battery.md`, its cost line; `factions/colonists/overview.md > Essence`). No unit has cost Essence until now: research does, and the build charges it there. A unit's price (`economy::Price`, `defs::structures::production::Recipe`) has crystals, Supplies, Flux, Alloys and Recruits, but no Essence.

The production rules apply to Essence as to every resource (`systems/mechanics/production.md > Common rules`):
- queueing deducts the whole cost at once, and needs enough of each resource;
- Cancel refunds the full cost;
- a destroyed producer refunds every order as if cancelled.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tests nearest this, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af035b55c970d6810/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- producers price economy shield_battery 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/eu1_base.txt`

## The map
- `crates/sim/src/economy/price.rs` (`Price`), `crates/sim/src/player.rs` (the bank's `essence`, `pay`, `refund`), `crates/sim/src/sim/producers.rs` (~136 the price paid at queueing; ~180 and ~233 the refunds), the command gate's check of the bank (`crates/sim/src/sim/gate/`), and how research already charges Essence (`crates/sim/src/sim/upgrades.rs`, `defs/research.rs`): follow its pattern where it fits.
- `crates/sim/src/defs/structures/production.rs` (`Recipe`, ~129: `cost`, `supplies`, `flux`, `alloys`); every unit's `RECIPE` literal; the Shield Battery's in `crates/sim/src/defs/colonists/units/shield_battery.rs` (~98).
- What else reads a unit's price: `grep -rn 'Price {' crates/`, the arena's counted spending (`core/arena.md`, would-be spending), the AI (`crates/ai`), the client (the command card's cost and the "not enough" feedback: `crates/game/src/command_ui/`, `crates/game/src/hud/`; find how a Flux or Alloys cost is shown and refused).
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`. Find the program holding a test module with `grep -n 'mod <name>' crates/sim/tests/sim_*.rs`.

## Your goals, in this order (one commit of your own, `EU1: a unit may cost Essence`, amended after each)
1. **The base**: your first command's output.
2. **The sim**: `Price` and `Recipe` gain Essence (0 for every other entry), paid at queueing with the rest, all or none, refunded with the rest on cancel and on the producer's destruction; the gate refuses a queue order without enough Essence, as it does for crystals. Keep the replay and save formats loading what they hold today (an absent Essence reads 0). The Shield Battery: 100 crystals and 100 Essence.
3. **The rest that reads a price**: the arena's spending, the AI (it never sends a queue order it can't pay for; it needn't plan for Essence), and the client: the command card shows the Essence cost beside the crystals, as it shows Flux or Alloys, and the refusal names Essence. Search for every reader; say which you changed.
4. **Tests** from the design's Verification and the rules:
   - queueing a Shield Battery deducts 100 crystals and 100 Essence;
   - without 100 Essence it is refused, crystals untouched;
   - cancelling it refunds both; destroying the Heavy Portal with it queued refunds both;
   - the client's command card shows its Essence cost (a client test, as the Flux or Alloys ones are).
5. **Every test your change moves**: settle each from its cause, and list any your change doesn't explain. Then the goldens: a golden that queues a Shield Battery may move. Record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, run them again without it, green; say which moved and why (never open a `.json`). Then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
6. **The docs**: `docs/architecture/` where it describes a price or the bank; regenerate `docs/playtest/placeholders.md` with `UPDATE_DOCS=1 … cargo test --workspace --test game playtest_docs::` if it lists costs.
7. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: RI1 (round infantry: every infantry kind round; it touches the defs, combat, movement and every golden) and SN1 (the Shield Battery's numbers, in its def file, and Suppress on a mirroring illusion). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 4, and amend after each goal after it. Its message names what pays and refunds Essence, the readers changed, and the goldens recorded with the cause of each that moved. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond a unit's Essence cost**: the Shield Battery's other numbers (another task is changing them in its file: touch only its cost there), research's Essence, the Essence Refinery, other units' costs, the design.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote, and restate none of the design's numbers in a definition's comment.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the base;
- Essence in the price as built: paid, refunded, refused;
- every reader of a price you changed (arena, AI, client);
- the tests;
- every test that moved, its cause and what you did;
- the goldens recorded and why each moved;
- the checks;
- your commit's hash.
