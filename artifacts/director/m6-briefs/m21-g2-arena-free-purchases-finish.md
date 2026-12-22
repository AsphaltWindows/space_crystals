# Task M21-G2: in-fight purchases are free in the Arena (the build limit, the results, the tests)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with one commit on top, the WIP of the agent before you (yours: amend it). Cherry-pick it, seed your build cache from that agent's worktree, and build, in the background (its code has never been compiled):
`git cherry-pick fbc7ab8e9 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a8a606744e78f520b/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A9 | head -60`

## The design (cite locations, never quote)
`core/arena.md > Setup`: a side starts with no resources; in-fight purchases are free (anything bought or built in a fight costs nothing and takes its normal time; a side builds only what the Arena lets it place). `core/arena.md > After a fight` (Results: what each side would have spent on in-fight purchases). Two readings are open with the Designer, both **Placeholder (Q0314)** where the code makes them: a repair in a fight is free and counted in the would-be spending; a cancelled purchase's refund is taken off the would-be spending instead of credited.

## The map
- **The fight's rules**: `SimConfig` (`crates/sim/src/sim.rs`, about 40) has three flags `Scenario::arena` turns on (`crates/sim/src/scenario/arena.rs`, about 271–290: `full_vision`, `power_free`, `defeat_when_nothing_left`; each off by default and hashed only while on): yours is a fourth, the same way.
- **The bank**: `Player::spend_crystals`, `spend_supplies`, `spend_flux` and the `credit_*` (`crates/sim/src/player.rs`, about 145–200).
- **Purchases** (each a `spend_*`): `sim/construction.rs` (about 237), `construction/site.rs` (about 118), `sim/expansions.rs` (153), `sim/transform.rs` (106), `sim/upgrades.rs` (164), `sim/stage_upgrades.rs` (109), `sim/drones.rs` (45: Build Drone, Buy Mine), `sim/producers.rs` (140), and the repairs, `sim/repairs.rs` (149), all under `crates/sim/src/`.
- **Refunds** (each a `credit_*`): `sim/construction.rs` (341), `construction/site.rs` (126), `sim/expansions.rs` (212), `sim/transform.rs` (150), `sim/upgrades.rs` (227), `sim/stage_upgrades.rs` (167), `sim/drones.rs` (84), `sim/producers.rs` (179, 227), `sim/tunnels.rs` (223). **Income** (`economy/gathering.rs` 156, `economy/mining.rs` 161) is not a refund: unchanged.
- **What may be placed**: `placeable(kind)` (`scenario/arena.rs`, about 217). **The orders' checks**: `crates/sim/src/sim/gate/orders.rs` and `reject.rs` (a `Reject` the client shows on a button: `crates/game/src/command_ui/interface/conditions/probes.rs`).
- **The results**: `crates/game/src/editor/arena/after.rs`; tests `crates/game/tests/arena/after.rs`.
- **Tests**: `crates/sim/tests/arena/` (`sim_game`, `arena::`; `main.rs` lists the modules).
- **Docs**: `docs/architecture/sim-scenarios-and-tests-setup.md` (the fight's rules); the guide `docs/playtest/game-flow.md`, the Arena's section.

## Done by the agent before you (in the WIP, never compiled)
- **The flag**: `SimConfig::purchases_free` (`crates/sim/src/sim.rs`), on in `Scenario::arena`, hashed (`crates/sim/src/hash.rs`, tag 6) only while on.
- **The tally**: `Player::would_have_spent: Option<Price>` (`crates/sim/src/player.rs`), `Some` from the start when the flag is on (`Sim::empty`), hashed only while `Some`; `Price::of_crystals`, `Price::of_supplies` (`crates/sim/src/economy/price.rs`).
- **The helpers on `Player`**: `purse()` (the banks the checks read: every bank full when purchases are free); `pay(Price)` (adds to the tally when free, else takes all or nothing); `refund(Price)` (off the tally when free, else credits). The refund and the repairs carry `Placeholder (Q0314)`.
- **Every site**: each spend calls `pay`, each refund `refund`, each check before a purchase reads `purse()` (construction, `construction/site.rs`, expansions, Warp In, upgrades, stage upgrades, drones, producers, repairs, tunnels, `gate/orders.rs`, `producers/queuing.rs`, `producers/research.rs`). Income (`economy/gathering.rs`, `economy/mining.rs`) untouched.

## Your goals, in this order (your commit is the WIP, amended after each, its subject `M21-G: in-fight purchases are free in the Arena`)
1. **It compiles and the game is unchanged**: the build clean; `cargo test --workspace --lib` (the hash's and the player's tests) and `cargo test --workspace --test sim_game arena::` green. Then goal 1's tests (a Bunker built for nothing in its normal time; a refund in a fight taken off the tally, nothing credited; a game with the flag off paying from its banks as before).
2. **The build limit**: `Reject::NotInArena(ObjectKind)` at the end of `crates/sim/src/sim/gate/reject.rs`, with its Display arm and a text arm in `crates/game/src/command_ui/feedback.rs` (`reject_text`); `Sim::check_buildable(kind)` in `crates/sim/src/sim/arena.rs` (with the flag on, a kind `scenario::arena::placeable` refuses is rejected), called first in `check_build` (`crates/sim/src/sim/builds.rs`, about 215, before the builders' filter), `check_construct` (`crates/sim/src/sim/construction.rs`), the Warp In's check (`crates/sim/src/sim/transform.rs`, about 50) and `check_expand`. A Field Engineer builds only the Bunker and the First Aid Tent in any game, so its Barracks is refused there anyway: the new check comes first so the reason is the Arena's. Tests: a Field Engineer's Barracks refused with `NotInArena`; its Bunker and First Aid Tent allowed; a Cults Recruit's Recruitment Hall (`crates/sim/src/defs/cults/units/recruit.rs`, its `builds`) refused in a fight and allowed in a game.
3. **The results** (`crates/game/src/editor/arena/after.rs`) show each side's would-be spending where it isn't zero, in the totals' words (`figures` in `crates/game/src/editor/arena/layout.rs`, about 286: make it `pub(super)`) (a client test in `crates/game/tests/arena/after.rs`).
4. **The design's checks** as sim tests in `crates/sim/tests/arena/` (a new module listed in `main.rs`): a Field Engineer's Bunker takes its normal 20 s and costs nothing; the Field Engineer can't start a Barracks; a Twister buys a mine in 5 s; the would-be spending lists 100 + 25 Space Crystals (the Bunker and the mine). Each time from the defs (`secs`), never a measured tick.
5. **Docs**: the fight's rules in `docs/architecture/sim-scenarios-and-tests-setup.md` (the fourth flag, the tally, the helpers, the build limit); the guide `docs/playtest/game-flow.md`, the Arena's section: a What to try step for the four checks, What isn't there yet without in-fight purchases.
6. **The checks**, once each at the end: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (all green: the golden games and every test outside the Arena unchanged); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment and guide lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work in their own worktrees: the Arena's setup screen (`crates/game/src/editor/arena/` but `after.rs`, its tests, the guide's Setting up), and walkers' tests on another base. Your cargo runs wait for the lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
Your one commit, the cherry-picked WIP, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: the Arena's setup screen (another agent's), a game's economy outside the fight's flag (every test outside the Arena unchanged), any value in the defs, the goldens, the design.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the flag and the spend and refund sites it covers; the tally; the build limit and its reason; the results; the four checks' tests; the guide and docs; the checks; your commit's hash.
