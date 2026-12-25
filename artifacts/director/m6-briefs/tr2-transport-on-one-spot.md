# Task TR2: a burrowing or surfacing Transport on one spot; its reserved spot turned

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Subterranean Transport's pass (TR1) is merged. Burrowing and surfacing move it one length forward over 2 s, and TR1 built that as a moving position: its centre creeps evenly from the start spot to the end spot, and it is seen, targeted, hit and drawn there. Collision, placement and the reservation already treat it as standing on its start spot while burrowing and on its end spot while surfacing (`underground::surface_pos`).

The design has decided otherwise (`factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing drive it forward one length`, its "Where it is meanwhile" bullet). While it burrows or surfaces, it is on **one spot for everything**: shots, area damage, sight, collision, the reservation and its drawing. Burrowing, it is on its start spot; surfacing, it is on its end spot, one length ahead, from the first frame. Its full Silhouette is on that spot the whole time. The forward creep is the Art Director's animation only. So:
- during Burrow it stays at its start position, and at completion it is underground at the end position, one length ahead;
- during Surface it is at its end position from the first frame;
- unchanged: collision and the reservation (already on those spots), the 2 s, the clearance rules (Burrow's drillable check ahead, Surface's checks on the end spot), and that it is visible and targetable throughout.

Second item, a defect TR1 left in the client. The outline of the spot a surfacing Transport has reserved is drawn axis-aligned, which is wrong for any facing but east now that its box is 128 × 88. Draw it turned with the Transport's facing, as its Silhouette lies on the end spot.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the Transport's burrowing and surfacing tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4c8639ba7443c90b/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- vehicle_deploy underground burrowing 2>&1; cargo test --workspace --test sim_syndicate -- transport 2>&1' | grep -E '^error|FAILED|panicked|^test result' > target/tr2_base.txt`
(If the Transport's tests aren't in `sim_syndicate`, find their program with `grep -ln 'mod transport' crates/sim/tests/sim_*.rs`.)

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`.
- The creep: `crates/sim/src/vehicle_deploy.rs` (~100 `drive`, ~110 `end_pos`, ~117 `start_pos`, ~373 `step`, which moves the unit through its frames; `VehicleDeploy::advances`); `crates/sim/src/underground.rs` (~63 `surface_pos`, `check_dig`, `check_digs`, `dig_starts`).
- Where it is hit and seen: whatever reads the object's `pos` for targeting, area damage and sight. Once `pos` is the spot, those follow; check that nothing else keeps a separate position for the creep.
- The client: `crates/game/src/combat_effects/burrowing.rs` (`reserved_spots`, `spot_shape`; tests in `burrowing_tests.rs`), drawn from `combat_effects/draw.rs` (~171).
- `docs/architecture/` where it describes the creep (`grep -rn -i 'burrow\|surfac' docs/architecture | cut -c1-160`).
- Floats: the methods `crates/sim/clippy.toml` disallows have deterministic twins in `crate::math`.

## Your goals, in this order (one commit of your own, `TR2: a burrowing or surfacing Transport on one spot; its reserved spot turned`, amended after each)
1. **The base**: your first command's output.
2. **One spot**:
   - the Transport's position stays at its start spot through Burrow's frames and is the end position, underground, at completion;
   - through Surface's frames it is at the end position from the first frame;
   - drop the even creep from `step` and whatever only it needed, keeping `advances` for where the end position comes from.
3. **Verification as tests**:
   - (a) a Transport burrowing nose-first against a building stays on its own spot through the 2 s. A blast on the building's far side, outside its spot, doesn't hit it. It is underground one length ahead once Burrow completes.
   - (b) a Transport surfacing with units standing between its underground position and the end spot is at the end spot from the first frame of Surface, can be hit there from that frame, and never overlaps those units' positions.
   - (c) a client test that its sprite is drawn on that spot (start spot burrowing, end spot surfacing) throughout.
4. **The reserved spot's outline** turned with the facing, with a client test for a facing that isn't east (e.g. south, and 45°): the outline matches the turned Silhouette on the end spot.
5. **Anything that moved**: settle each failing test from its cause, and list it. Record the goldens if any move: `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then again without it, green, scene checks held or re-derived and named. Then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
6. **The docs**: `docs/architecture/` and the module docs brought into line (no history wording).
7. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: **HH1** (the Hand of Heaven's pass and the Blight's poison: its def, `blight.rs`, the approach tests, the client's missile arc) and **EN1** (two walkers at a door: `movement/stuck.rs`, `orders/enter.rs`). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch** (by name or module filter), not the whole suite: each full run holds the one lane for minutes and other agents wait behind it. `cargo fmt` runs at once, without the lane.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal after it. Its message names what changed in the sim and the client, the tests added and moved, and the goldens recorded. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Beyond these two items**: the Transport's numbers, the rear hatch, the clearance rules, the Prospector's or the Artillery Rig's deploys, the burrow and surface animations (the Art Director's), the design.
- **Automatic reversing**, anywhere: reversing is the player's alone.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words: the design-citation tests fail on a copied run of ten words and on design text after a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the base;
- the one spot: what changed and where;
- the outline;
- the tests added; anything else that moved; the goldens if recorded;
- the checks.
