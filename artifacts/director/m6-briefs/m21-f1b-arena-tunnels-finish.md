# Task M21-F1b: the Arena's Tunnels in the sim, finished: their tests, the design's check, the docs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. The agent before you wrote the code (its commit, WIP, not yet on master): cherry-pick it, seed your build cache from its worktree, and run the Arena's sim tests, in the background:
`git cherry-pick 85551ca5d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3e912614097023d9/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_game arena:: 2>&1 | grep -E '^error|FAILED|test result' | head -20`
That commit is yours from then on: amend it (drop `WIP ` from its subject when the checks are green).

## The design (cite locations, never quote)
`core/arena.md > Setup`, What can be placed: the Syndicate's Tunnels can be placed, with the Null Chamber and the Vault, so that the Tunnel Network's part in a fight can be tried (transit, Insight on exit, re-arming); a placed Tunnel's tier is chosen in the setup and the Network's tier rules apply (the Null Chamber needs tier 2; vehicles pass only through tier 2 and up, air through tier 3: `factions/syndicate/tunnels.md > Transit Tier Requirements`); units can be placed inside the Tunnel Network as occupants; structures are placed complete and working, and a Syndicate structure that needs a parent Tunnel works without one; army size limits (Tunnel Space among them) don't apply. `core/arena.md > Running cost totals`: the army's total lists Supplies as its own figure. `factions/syndicate/tunnels.md > Cost Scaling`: a Tunnel's construction and upgrades cost Supplies, scaled by the Tunnels owned.

**Open with the design (Q0313, not blocking)**, built on these readings, each marked `Placeholder (Q0313)` where the code embodies it: (1) a Null Chamber or Vault may stand anywhere on its side's ground, but needs a placed Tunnel of its side at its Tier Requirement (any of them, not the one whose area it stands in); (2) the running total prices placed Tunnels as building them in a game would: the construction scale (the first 0 Supplies, the second 1, and so on) and each tier's upgrade scale, summed.

## What is written (the agent before you; check each with the tests you write)
- **Placing**: `placeable` (`crates/sim/src/scenario/arena.rs`) takes the Tunnel, the Null Chamber and the Vault (`StructureDef::tunnel`, `chamber`, `vault`); the lists in `crates/sim/tests/arena/placeable.rs` follow. Green.
- **The tier**: `ArenaObject::tier: Option<u8>` (none: tier 1), saved with `serde(default, skip_serializing_if…)`; `ArenaObject::tunnel_tier()`. `Sim::place(&[(ObjectId, &ArenaObject)])` (`crates/sim/src/sim/arena.rs`, called from `sim.rs`'s `try_new` and `sim/preview.rs`) runs in two passes: each object's set-up and `tunnel::set_tier`, then the occupants. No tests.
- **The Network's occupants**: `Sim::occupy` puts a Tunnel's occupants in `Place::Network` with `entered: false`, if one of the owner's Tunnels lets them through (`network::admits`). That `entered: false` carries a `Placeholder` mark: keep it only if it names what the design leaves open (read what `entered` gates); otherwise make it follow the design and drop the mark. Validation (`crates/sim/src/scenario/validate/start/arena.rs`) uses `ArenaSide::network_admits`; new `ArenaProblem`s with their texts (`crates/sim/src/scenario/problems.rs`): `NoTiers`, `NoSuchTier { tiers }`, `NoTransit`, `NoTunnel { tier }`. No tests.
- **Expansions and prices**: `tunnel_needed(kind)` (the Null Chamber and the Vault only; the Laser Turret works alone); `economy::price::tunnel_price(kind, tier, earlier)` sums the construction scale and each tier's upgrade, used by `ArenaSide::totals`; the upgrade formula moved from `sim/upgrades.rs` (`price_at`) to `UpgradeDef::price` (`crates/sim/src/defs/structures.rs`). No tests.
- Built: the sim's library and `sim_game` (`arena::` 62 passed). Not built: the client (it builds `ArenaObject`s with `..ArenaObject::new`, so it should compile).

## Your goals, in this order (the cherry-picked commit, amended after each)
1. **Tests of what is written**, in a new `crates/sim/tests/arena/tunnels.rs` (`mod tunnels;` in `crates/sim/tests/arena/main.rs`): the tier's round trip through the setup's file and a file without it loading at tier 1 (add a tier to `full_start` in `crates/sim/tests/arena/types.rs` if it builds the full setup); the MaxHP at the start (tier 2: 800, tier 3: 1000; `factions/syndicate/tunnels.md > Tunnel > Tiers`); the Network's occupants at the start; one test for each new problem; the prices (two Tunnels at tiers 1 and 2: 3 Supplies, construction 0 + 1 and the first upgrade to tier 2, 2). A test that finds a fault: fix the code, minimally.
2. **The design's check** as a test: a Syndicate side with a tier-2 Tunnel, a Null Chamber, Agents and an Assault Bike in the Network; wait (a bounded loop) until the Agents are charged (`held_unit(id).service.charged()`), give `Command::Tunnel { tunnel, command: TunnelCommand::Eject { kind } }` for each kind, and expect both out (`LeftNetwork`) and the Agents with Insight (`BuffKind::NullChamber`). Pattern: `eject_out` in `crates/sim/tests/sludge/main.rs`.
3. **Docs**: the architecture doc describing the Arena's setup or file, if one does (`grep -rln -i arena docs/architecture`); `docs/playtest/placeholders.md` regenerated (`UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::`).
4. **The checks**, once each at the end: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (all green, the client's included); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP`) and report.

## Running beside you
Other agents work in their own worktrees on the walkers' tests (movement and gathering); they don't touch the Arena. Your cargo runs wait for the lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: the client's screens (another task: the palette, the tier's control, the Network's occupants there), in-fight purchases (another task), any value in the defs, the goldens, the design.
- **Comments**: no question numbers (but the `Placeholder (Q0313)` marks the design section asks for), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the tests written and what each found (a fault fixed: where); the `entered` mark's outcome; the design's check; the docs; the checks; your commit's hash.
