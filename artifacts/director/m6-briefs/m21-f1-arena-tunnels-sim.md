# Task M21-F1: the Arena's Tunnels, their tier, their expansions and the units in the Network (the sim)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's worktree (built at master), then run the Arena's sim tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac5bd96fb0554f220/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_game arena:: 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
`core/arena.md > Setup`, What can be placed: the Syndicate's Tunnels can be placed, with the Null Chamber and the Vault, so that the Tunnel Network's part in a fight can be tried (transit, Insight on exit, re-arming); a placed Tunnel's tier is chosen in the setup and the Network's tier rules apply (the Null Chamber needs tier 2; vehicles pass only through tier 2 and up, air through tier 3: `factions/syndicate/tunnels.md > Transit Tier Requirements`); units can be placed inside the Tunnel Network as occupants; structures are placed complete and working, and a Syndicate structure that needs a parent Tunnel works without one; army size limits (Tunnel Space among them) don't apply. `core/arena.md > Running cost totals`: the army's total lists Supplies as its own figure. `factions/syndicate/tunnels.md > Cost Scaling`: a Tunnel's construction and upgrades cost Supplies, scaled by the Tunnels owned.

**Open with the design (Q0313, not blocking)**, built on these readings, each marked `Placeholder (Q0313)` where the code embodies it: (1) a Null Chamber or Vault may stand anywhere on its side's ground, but needs a placed Tunnel of its side at its Tier Requirement (any of them, not the one whose area it stands in); (2) the running total prices placed Tunnels as building them in a game would: the construction scale (the first 0 Supplies, the second 1, and so on) and each tier's upgrade scale, summed.

## The map (checked by the Director)
- **What may be placed**: `placeable(kind)` (`crates/sim/src/scenario/arena.rs`, about 169–190, with its doc): the Tunnel, the Null Chamber and the Vault join it, as the design names them (`tunnel::is_expansion`, `crates/sim/src/tunnel.rs` about 112–125, names more expansions: those stay out). The test of the lists: `crates/sim/tests/arena/placeable.rs` (`IN`, `OUT`).
- **The setup's object**: `ArenaObject` (`arena.rs`, about 88–113: `occupants`, `energy`, `augmentation`, each `#[serde(default, skip_serializing_if…)]`): add a Tunnel's tier there the same way (none for any other kind; none meaning tier 1). The client builds `ArenaObject`s: keep it compiling (the new field at its default), nothing more there.
- **A Tunnel's tier**: `TunnelState` (`crates/sim/src/tunnel.rs`, about 44–105; `Object::tunnel`), `set_tier` (about 138: the one place a tier changes, the HP following the MaxHP), `tier_def`.
- **The fight's start**: `Sim::place` (`crates/sim/src/sim/arena.rs`, about 27–44) sets each placed object up and its occupants (`occupy`, about 60–75: into the building, `Place::Building`). A Tunnel's occupants go into its side's Network (`crate::network::Place::Network`; how a unit enters it in a game: `crates/sim/src/sim/network/`), the tier set before them.
- **Validation**: `crates/sim/src/scenario/validate/start/arena.rs` (`add_sides`, about 26–105: placeable, occupants admitted, room), the problems in `crates/sim/src/scenario/problems.rs` (`ArenaProblem`, with its texts). New problems as needed: a tier on a kind that has none or outside 1–3; an expansion without a placed Tunnel of its side at its Tier Requirement (`ExpansionDef`, `crates/sim/src/defs/structures.rs` about 261); a unit in the Network that no placed Tunnel of its side lets through by the transit tiers. No room limit for the Network.
- **The totals**: `ArenaSide::totals` (`arena.rs`, about 62–80) and `economy::price` (`crates/sim/src/economy/price.rs`, about 56: a Tunnel priced as the first one). Expansions are priced by `ExpansionDef::cost`.
- **The design's check** (as a test in `crates/sim/tests/arena/`, `sim_game`): a tier-2 Tunnel with a Null Chamber, Agents and an Assault Bike inside the Network; in the fight both come out (an order to leave the Network, as a player gives it) and the Agents gain Insight.

## Your goals, in this order (one commit of your own, `M21-F: the Arena's Tunnels, their tier, expansions and the units in the Network`, amended after each)
1. **Placing**: the three kinds placeable, the lists test following; a Tunnel's tier in the setup, saved and loaded with it (the setup's file round-trips; a file without it loads at tier 1), set at the start with its MaxHP.
2. **The Network's occupants**: a Tunnel's occupants start in its side's Network, by the transit tiers; validation's new problems, each with a test.
3. **Expansions and prices**: the expansions' Tier Requirement against the side's Tunnels; the totals by the Cost Scaling; tests of each (two Tunnels at tiers 1 and 2: their Supplies).
4. **The design's check** as a test, as in the map.
5. **Docs**: the architecture doc that describes the Arena's setup or its file, if one does (`grep -rln -i arena docs/architecture`); `docs/playtest/placeholders.md` regenerated if your marks change it (its test says how).
6. **The checks**, once each at the end: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (all green); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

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
At most 12 lines: what may be placed; the tier (field, file, start); the Network's occupants and the new problems; expansions and prices; the design's check; the checks; what the client needs to show (for its task); your commit's hash.
