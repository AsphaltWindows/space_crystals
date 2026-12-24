# Task TN1: a Tunnel's paths are as wide as its tier

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
A Tunnel's Side A has two paths, the entry towards Side D and the exit towards Side B. In the code each is a spot 30 su from the side's middle (`tuning::tunnel` `path_offset_su`, a placeholder), which keeps units up to 60 su wide apart.

The design gives the paths widths by tier (`factions/syndicate/tunnels.md > Tunnel > Look by tier`, Path widths and Still single file):
- **Tier 1**: each path 1 grid square wide (64 su), the two on Side A's two middle squares.
- **Tier 2** (and Tier 3): each path wider, towards its corner, at most 2 squares; the exact width is still to be decided, and until then **96 su** (the design's suggestion, a placeholder).
- Units still go single file through a wider path.

Vehicles pass from Tier 2 (`> Tunnel Network > Transit Tier Requirements`), so a vehicle just too wide for a one-tile gap must enter and leave on its own path without crossing into the other.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tests of the code you'll touch, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6fed1424b2e1f529/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- network:: tunnel 2>&1; cargo test --workspace --test sim_syndicate --no-fail-fast -- tunnel_network 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/tn1_base.txt`

## The map
- `crates/sim/src/tuning/tunnel.rs`: `path_offset_su` and the other path tunables.
- `crates/sim/src/network/paths.rs`: `Paths::of`, `Paths::of_object`, `entry_stand`, `exit_stand`, `reached_entry`, the lib tests (`the_exit_is_nearer_b_and_the_entry_nearer_d`, ~207).
- `crates/sim/src/network.rs`: `admits` (the tier: `tunnel::tier_def`, the tier the Tunnel has until an upgrade completes), the module docs (~20).
- The callers of `Paths::of`: `crates/game/src/object_render/tunnel.rs` (~115, ~254: where the client draws the paths), `crates/game/src/door_arrows.rs` (~92).
- Tests: `crates/sim/tests/tunnel_network/` (`eject.rs` reads `path_offset_su`, `enter.rs`, `crowds.rs`); no Syndicate vehicle is about 68 su wide in the defs yet (the Laser Battery is 64 × 44 until its numbers pass), so a test gives one that width through the ruleset, as other tests change a def.

## Your goals, in this order (one commit of your own, `TN1: a Tunnel's paths are as wide as its tier`, amended after each)
1. **The base**: your first command's output.
2. **The widths**: the path tunable becomes each path's width by tier, 64 su at Tier 1 (the design's) and 96 su at Tiers 2 and 3 (marked `Placeholder (the design's: the Tier 2 width is to be decided)`); each path's spot is the middle of its width, so it lies half the width from the side's middle. `Paths` gets the tier from the Tunnel (as `network::admits` reads it); a caller with no Tunnel object (a placement preview) passes the tier it shows. The client draws each path at its width, from the middle towards its corner.
3. **The tests**: the paths' lib test re-derived at both tiers; the Verification as tests: a vehicle about 68 su wide enters a Tier 2 Tunnel by the entry path and is ejected by the exit path, never overlapping the other path's half of Side A; infantry still go in one at a time (show it, or name the test that already does).
4. **Every test your change moves**: settle each from its cause; list one your change doesn't explain. Then the goldens:
   - record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the one that rests on the old spots (say which; never open a `.json`);
   - if any golden moved, record the client's replay (`crates/game/tests/replay.rs`, `golden_games_play_back_in_the_client`) again, the way its test says.
5. **The docs**: `docs/architecture/` where it gives the paths' spots; regenerate `docs/playtest/placeholders.md` with `UPDATE_DOCS=1 … cargo test --workspace --test game playtest_docs::`.
6. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: MV1 (every unit's way back after a shove), RI1 (infantry round), RV1 (the Reverse order's planner), WT1 (the Warden's rounded trapezoid), DC1 (design citations in comments). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold a build lane for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3, and amend after each goal after it. Its message names the widths, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the paths' widths**: the Transit tiers, the air doors, the hatches, the units' sizes, the design.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote, and restate none of the design's numbers in a definition's comment.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the base;
- the widths as built, and how `Paths` gets the tier;
- the client's drawing;
- the tests and the Verification's;
- every test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- the checks;
- your commit's hash.
