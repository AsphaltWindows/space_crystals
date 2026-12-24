# Task WT1: the Warden's rounded trapezoid

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Warden's Silhouette changes from a 112 × 80 su rectangle with rounded corners to an **isosceles trapezoid with rounded corners**: 112 su long, 68 su wide at its front (its narrow end leads) and 84 su at its rear.

The design leaves the corner radius to the Director. **The Director's decision: 16 su**, as the rounded rectangle's corners are. The shape is the trapezoid with each corner replaced by a circular arc of 16 su tangent to its two edges: the rounded outline lies inside the trapezoid and touches each of its four edges along a straight part. Its length is 112 su, its front and rear edges are those of the trapezoid, and its box (`ObjectDef::silhouette`) is the trapezoid's, 112 × 84. That box gives its size class 2 (`nav::size_class`), so it plans through two-tile gaps and never through a one-tile gap.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tests of the code you'll touch, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6fed1424b2e1f529/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock sh -c 'cargo test --workspace --lib -- defs:: shape:: scenario:: 2>&1; cargo test --workspace --test sim_gdo_colonists --no-fail-fast -- warden 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/wt1_base.txt`

## The design (cite locations, never quote)
- `factions/colonists/units/warden.md > Placeholder stats` (the Silhouette line) and `> Look` (Body).
- `systems/units.md > Unit > Silhouette - Mask`, `> UnitCollision > Silhouette Rotation`, `> UnitCollision > Ground Collision` (vehicles and one-tile gaps), `> Non-treaded vehicle relationships` (the Warden line).

## The map
- `crates/sim/src/defs.rs`: `enum Footprint` (`Trapezoid`, the Assault Bike's, sharp; `Oval`; `RoundedRect`), their builders `Footprint::trapezoid`, `oval`, `rounded_rect` (`const fn`s on the literal table `QUARTER_CIRCLE`, so that a def builds its outline in a `const`, the same on every machine), `ROUNDED_RECT_VERTICES`; `ObjectDef::silhouette`, `outline`, `half_extents`, `silhouette_turns`.
- `crates/sim/src/defs/colonists/units/warden.rs`: `WARDEN` (a `const`) and its `footprint` line, with a comment restating the design's numbers.
- The other matches on the polygon kinds: `crates/sim/src/scenario/validate.rs` (~298), `scenario/generate.rs` (~227, ~277), `crates/game/src/editor/objects.rs` (~25); the outline round trip in `crates/sim/src/defs/tests.rs` (~157), the rounded rectangle's outline test (~735), the Warden's silhouette test (~763).
- Collision and drawing take any polygon through `ObjectDef::outline` (`crates/sim/src/shape.rs`, `Shape::silhouette`, `Shape::polygon`; tests in `shape/tests/polygon.rs`). `ruleset/structure.rs` keeps only a plain rectangle's numbers out of the blanking (`KEPT`).
- `nav::size_class` and `nav::turning_room` (`crates/sim/src/nav.rs`) take the box.
- Tests: `crates/sim/tests/warden.rs` (in `sim_gdo_colonists`), the golden `colonists_warden` (`crates/sim/tests/golden/colonists.rs`).

## Your goals, in this order (one commit of your own, `WT1: the Warden's rounded trapezoid`, amended after each)
1. **The base**: your first command's output.
2. **The shape**: a new `Footprint` kind beside the others, `RoundedTrapezoid { length, front, rear, radius, outline }`, built by a `const fn rounded_trapezoid(length, front, rear, radius)`:
   - its outline counter-clockwise from its front right, as the rounded rectangle's, with a vertex at every 15° of each corner's arc and at both ends of each arc (the tangent points), the arc's centre 16 su in from both edges;
   - built in a `const`, the same on every machine: the table, plus any square root as a fixed number of Newton steps if `f32::sqrt` isn't `const` on this toolchain; no platform trigonometry. The builder may assume a front narrower than the rear and sides slanting less than 15°, asserted in the `const`, so that its vertex count is fixed;
   - `silhouette` gives the trapezoid's box (length by the greater width); it turns with its unit's facing; every exhaustive match and the outline round trip take it.
   - Leave `Trapezoid`, `Oval` and `RoundedRect` as they are.
3. **The Warden**: its footprint `rounded_trapezoid(112.0, 68.0, 84.0, 16.0)`. Its footprint comment cites the design location only, or goes. Then the tests:
   - lib tests of the builder: the outline lies within the sharp trapezoid (every vertex inside it or on an edge), the straight parts of its front and rear edges lie at half its length each way, each arc's vertices are 16 su from that arc's centre, and the outline is convex and counter-clockwise;
   - the entry's Verification as tests in `tests/warden.rs`: a Warden's collision outline is narrower at its nose than at its tail, turned with its facing (sample a few headings); and a Warden ordered across a wall with a one-tile gap doesn't go through it (with a two-tile gap elsewhere it goes round through that, if the 112 × 80 Warden does so on your base: check it there first, and report what you found).
4. **Every test your change moves**: settle each from its cause; list one your change doesn't explain. Then the goldens:
   - record them with `SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the one that rests on the old shape (say which; never open a `.json`);
   - if any golden moved, record the client's replay (`crates/game/tests/replay.rs`, `golden_games_play_back_in_the_client`) again, the way its test says.
5. **The docs**: the Warden's size wherever `docs/` gives it (`grep -rn "112" docs`), and the Silhouette kinds where `docs/architecture/` lists them. Regenerate `docs/playtest/placeholders.md` with `UPDATE_DOCS=1 … cargo test --workspace --test game playtest_docs::` if the Warden's line in it changes.
6. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: MV1 (every unit's way back after a shove: `crates/sim/src/paths`, `movement`), and the doorway rule's fix (`production/exit.rs`), merging. The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master (the Art Director is remodelling the Warden to taper: nothing of yours), and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3, and amend after each goal after it. Its message names the shape, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the shape**: the Warden's other numbers, the other units' footprints, the size class rule, the collision code, the client's drawing beyond an exhaustive match, the design.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote, and restate none of the design's numbers in a definition's comment.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base;
- the shape as built (the variant, the builder, its vertex count, how it stays `const`);
- its tests and the Verification's;
- the one-tile and two-tile gaps on the base and after;
- every test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- the docs;
- the checks;
- your commit's hash.
