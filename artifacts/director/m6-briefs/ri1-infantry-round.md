# Task RI1: infantry are round

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The design makes every infantry Silhouette a near-circle: light infantry 27 su across, heavy infantry 41 su (`systems/units.md > Infantry by faction`, its first bullets). The code still gives infantry squares (`defs::LIGHT_INFANTRY_SILHOUETTE`, 24 × 24; heavy 36 × 36). `Shape` already has a true circle (`Shape::circle`, `Form::Circle`, with every method and pairing tested). The Director chose a true circle for the near-circle.

This work was done once, on the code of 2026-12-16, and stopped before it merged: commit `1206d18f7` (base `7ba6e20e8`, 96 files). Master has changed a great deal since (1143 commits: 32 ticks a second, new movement rules for stuck units, yielding and doorways). **Don't rebase or port that commit.** Build round infantry on today's master. Use the old commit as prior art (`git show 1206d18f7 -- <path>`) when a failure of the same kind turns up, and take its decisions only where master has no rule of its own and a test shows the need.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the shape's and the defs' tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6fed1424b2e1f529/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- shape:: defs:: combat::area 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/ri1_base.txt`

## The design (cite locations, never quote)
- `systems/units.md > Infantry by faction` (the near-circles, their diameters, a new infantry unit takes its type's circle), `> FullArmor` (the reference: the light infantry circle's area), `> UnitCollision > Ground Collision` (yielding, the contact step, which side, blocked), `> Crushing`.
- `systems/combat.md > Range Measurement` (melee reach: the radius + 8 su from the centre).
- Each infantry unit's own `Placeholder stats` (its UnitBase); the drones and any unit whose doc gives its own circle.

## The map
- `crates/sim/src/defs.rs`: `enum Footprint`, `LIGHT_INFANTRY_SIDE`, `LIGHT_INFANTRY_SILHOUETTE`, `ObjectDef::silhouette`, `outline`, `half_extents`, `silhouette_turns`; the infantry defs under `crates/sim/src/defs/*/units/`.
- `crates/sim/src/shape.rs`: `Shape::circle`, `Shape::silhouette`, `Form`.
- `crates/sim/src/combat/area.rs` (`LIGHT_INFANTRY_AREA`, area damage's share), `combat/turret.rs` (`Span::of`: it would panic on a round target; a circle gives tangent bearings), FullArmor where it is computed.
- Carriers' passenger circle (the old commit found it the one other caller to change: `git show 1206d18f7 --stat`).
- Movement: `crates/sim/src/movement/` (`yielding.rs`, `collide.rs`, `collide/contact.rs`, `stuck.rs`, `stride.rs`), `sim/spot_work.rs`, `orders/gather/`. `docs/movement.md` is the movement's own spec (binding).
- Prior art: the old commit; `artifacts/director/m6-briefs/m18-r2-test-side-list.md`; the old briefs `artifacts/director/m6-briefs/m18-r2b*.md`, read only the one whose subject matches a failure in front of you (`grep -l <word>`).
- The old run's decisions, each to be checked against master's rules before use: the contact step's side at a round blocker measured across the heading; a circle at a tile's corner or at another round unit drops only the blocked part of its move and slides round; a sidestep spot clear of every unit is taken before one that asks neighbours on; a gatherer's walk ends where its reach begins; a builder stands half its reach off the footprint where that is less than the placeholder stand-off.

## Your goals, in this order (one commit of your own, `RI1: infantry are round`, amended after each)
1. **The base**: your first command's output.
2. **The shape**: a round `Footprint` kind (its diameter), `ObjectDef::radius`, `silhouette` the bounding square, a round Silhouette never turning, `Shape::silhouette` a circle; every infantry kind at its UnitBase's diameter, and any other unit the design makes round. Every exhaustive match takes it, the client's included (compile only: the client's drawing and selection of round units is a later task).
3. **The callers**: `Span::of` with a circle's tangent bearings; area damage's share and crushing with the true circle; carriers' passenger circle; any caller that builds a box from the Silhouette and needs the circle (say which you left on the bounding box, and why it is safe). FullArmor's reference becomes the light infantry circle's own area, π × 13.5², and a near-ellipse's area is exact (π × half length × half width), so every FullArmor follows the design's rule from them; each lib test with these numbers.
4. **The full run**: `cargo test --workspace --no-fail-fast`, every failure sorted by cause:
   - a test's own box size or layout: re-derived from its terms, said in its doc;
   - a behaviour that changes (crowds, doorways, gathering, yielding, building): traced, then fixed by the design or `docs/movement.md`; a number the design doesn't give is marked `Placeholder (not in the design: why)`;
   - list any failure you can't explain. Don't loosen a bound without the measure behind it.
5. **The goldens**: record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, run them again without it, green; each golden's scene checks hold, or re-derive the one that rests on square infantry (say which; never open a `.json`); record the client's replay (`crates/game/tests/replay.rs`, `golden_games_play_back_in_the_client`) again, the way its test says.
6. **The docs**: `docs/movement.md` and `docs/architecture/` where they give infantry squares or the FullArmor reference; regenerate `docs/playtest/placeholders.md` with `UPDATE_DOCS=1 … cargo test --workspace --test game playtest_docs::`.
7. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: MV1 (every unit's way back after a shove: movement and paths), WT1 (the Warden's rounded trapezoid: the footprints and the Warden), DC1 (design citations in comments), and soon the Reverse order's planner and the Tunnel's path widths. Two of them overlap yours: WT1 adds a `Footprint` kind (the same enum and matches as yours) and MV1 changes `movement/follow.rs`, `turns.rs`, `paths/` and `tests/recruit_gathering/crowds.rs`. When one merges, the Director will ask you to rebase onto master: commit first, then `git rebase master` and settle the conflicts by keeping both sides' rules. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold a build lane for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3, and amend after each goal after it. Its message names the shape, every cause of a moved test and what you did, the goldens recorded and each scene check that moved. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond round infantry**: speeds, sight, the other units' footprints, the design. MV2's stuck rule and the doorway's span rule on master stay as they are unless a failure traced to round infantry shows a gap; then say so.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote, and restate none of the design's numbers in a definition's comment.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines:
- the base;
- the shape and the callers as built (what stayed on the bounding box);
- FullArmor's reference and the numbers that moved;
- the full run's failures by cause, and what you did for each;
- anything listed;
- the goldens and their scene checks;
- the docs;
- the checks;
- your commit's hash.
