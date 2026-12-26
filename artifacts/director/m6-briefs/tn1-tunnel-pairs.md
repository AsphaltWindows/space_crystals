# Task TN1: two abreast through a Tier 2+ Tunnel when their widths fit

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
At a Tier 2 or Tier 3 Tunnel, two units go side by side through Side A whenever their widths add up to **88 su or less**. The spec is `factions/syndicate/tunnels.md > Look by tier` (the "Two abreast at Tier 2+ when they fit" bullet and its sub-bullets), `factions/syndicate/tunnels.md > Tunnel Network` (Walking in) and `factions/syndicate/tunnel_menus.md` (ejecting). Read each whole.
- **Who pairs**: the widths are infantry 41, Assault Bike 36 at its widest, Shadebringer 60, Laser Battery 80, Subterranean Transport 88. So two infantry, two Assault Bikes, or a Bike with an infantry unit go in pairs; the Shadebringer, the Laser Battery and the Transport always go alone. Compute the test from each type's Silhouette width (the Bike's widest), not from a list of kinds.
- **Exiting**: when the next two units in the exit stream fit together, they walk out side by side, one on each half of the exit path, each at its own spot. Each half's spot is used by the next pairable unit as soon as it is clear. A unit going alone (it can't pair with the next one, or it's the last, odd one) needs the whole path's spot clear. A stream of pairable units leaves about twice as fast.
- **Entering**: the entry path takes two such units abreast, so they walk in two at a time.
- **Unchanged**:
  - Tier 1 (single file);
  - the order units come out in (the longest inside of the chosen type first);
  - the stalled-stream rule;
  - the 96 su Tier 2+ path width, already built (`tuning/tunnel.rs` `wide_path_width_su`). Add a test that the Subterranean Transport passes a Tier 2 path with 4 su to spare on each side, and the Laser Battery with 8.

The method is yours: the two spots of the exit path's halves, how the stream picks a pair, how the entry path admits two.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tunnel tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a65380b6e94ec848e/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run -p sc_sim --no-fail-fast --show-progress none -E 'test(/tunnel|network|eject|entry|syndicate/)' > target/tn1_base.txt 2>&1`

## The map
- **Paths**: `crates/sim/src/network.rs` (its module docs describe the two paths) and `network/paths.rs` (`Paths`, `EntryPath`, `door_spot`, `path_width` ~118).
- **Exiting**: `crates/sim/src/sim/network/ejects.rs` (`eject_next` ~148), `sim/network/produced.rs` (units produced into the network).
- **Entering**: `crates/sim/src/sim/network/entries.rs`.
- **The Tunnel**: `crates/sim/src/tunnel.rs`, `sim/tunnels.rs`; tuning in `tuning/tunnel.rs`.
- **Tests**:
  - the sim's own `sim/network/tests.rs`;
  - `crates/sim/tests/` (`autotests = false`; programs in `crates/sim/Cargo.toml`), where `sim_syndicate` holds the Syndicate's scenes, `tunnel_network/` among them;
  - goldens in `sim_golden`. A Syndicate golden may move: re-record with `SC_BLESS=1`, check green without it, and check its scene checks still hold.
- **The client** draws units by their positions, so it needs no change unless a test of its fails.

## Your goals, in this order (one commit of your own, `TN1: two abreast through a Tier 2+ Tunnel when their widths fit`, amended after each)
1. **The base**: your first command's output.
2. **Exiting in pairs**, with tests:
   - (a) at a Tier 2 Tunnel, a stream of six infantry comes out in three pairs, each pair side by side on the two halves, about twice as fast as at Tier 1 (measure both, and give the numbers in a comment of yours);
   - (b) two Assault Bikes pair, and so do a Bike and an infantry unit;
   - (c) a Laser Battery (or a Shadebringer, or a Transport) goes alone, needing the whole spot clear, and the unit after it waits;
   - (d) an odd last unit goes alone;
   - (e) each half's spot is taken by the next pairable unit as soon as it is clear, not when both are;
   - (f) at a Tier 1 Tunnel the stream stays single file;
   - (g) the order out is unchanged (the longest inside of the chosen type first).
3. **Entering in pairs**, with tests:
   - (a) at a Tier 2 Tunnel, two infantry ordered in side by side walk in together;
   - (b) a Laser Battery enters alone;
   - (c) Tier 1 stays single file.
4. **The path widths**: the Transport's 4 su and the Laser Battery's 8 su to spare at Tier 2.
5. **What moved**: re-stage the tests and goldens your change moves, keeping each claim.
6. **Docs**: `network.rs`'s module docs and `docs/architecture` where the Tunnel's paths are described (find it with grep).
7. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: **R4** (client drawing order and picking: `coords.rs`, `sprites/`, `selection/pick.rs`, the render tool); **AIM1** (aiming turret then hull, range along the line of fire, the approach look-ahead: `shape.rs`, `combat/`, `orders/approach.rs`, `orders/aim.rs`, many combat and movement tests, goldens); **CC1** (the Colonists' costs: `defs/colonists/`, `defs/research.rs`, `economy*`, `sim/producers.rs`, `sim/stage_upgrades.rs`, `command_ui/`, Colonists goldens). The Director merges, and re-records a golden that both you and another merge move. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives:
- the pairing test;
- the exit spots;
- the entry;
- the tests added;
- what was re-staged;
- the goldens re-recorded.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: air units' doors, Tier 1, any unit's numbers, the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 10 lines:
- the base;
- the pairing test and the exit spots;
- the entry;
- the measured stream rates (Tier 1 and Tier 2);
- the tests added;
- what moved;
- the goldens, and the checks.
