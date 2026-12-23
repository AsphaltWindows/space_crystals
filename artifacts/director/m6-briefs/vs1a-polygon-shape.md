# Task VS1a: a convex polygon shape, for the trapezoid and the near-ellipse

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then run the shape and blast lib tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6521c3043d187b76/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib shape 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
Three change entries, each short (`artifacts/designer/changes/`): `0861-assault-bike-trapezoid-silhouette.md` (an isosceles trapezoid, narrow end forward, its centre the bounding box's middle), `0863-lancer-oval-silhouette.md` (a near-ellipse, long axis along the facing), `0862-seeker-raptor-silhouettes.md` (rectangles: nothing new for you). The rule: `systems/units.md > Unit > Silhouette`; blasts: `systems/combat.md > AoEDamage`.

## Decided (technical: the Director's)
1. **One new form**, `Form::Polygon` in `crates/sim/src/shape.rs`: a convex polygon oriented with its unit's facing as `Form::Oriented` is, its vertices in the unit's own frame (x along the facing), counter-clockwise, held as `&'static [Vec2]` (the def's own list, so `Shape` stays small and `Copy`).
2. **Every query of a shape** answers for it, exactly, in `f32`: `bounds`, `overlaps` (separating axes: the edges' normals of both shapes; against a circle, the nearest point), `gap`, `covers`, `nearest_to`, `clear_on`, `tile_contact`, `swept_by`, `crossing`, `corners` (read its callers: `grep -rn '\.corners()' crates/sim/src | head`; give each what it needs). Keep the existing forms' code as it is.
3. **The blast's overlap area** (`crates/sim/src/combat/area.rs`, `share` and the helpers it uses) measures each shape **exactly**, in place of its bounding box (`shape.bounds()`, as it does now): a polygon by the circle's overlap with each triangle (the circle's centre, one edge), summed over its edges; a turned rectangle as the polygon of its corners; a circle by the lens of two circles; an axis-aligned rectangle as now. The shape's own area is the total the fraction divides by. The armour a blast takes off is PointArmor × the covered area ÷ the light infantry area (`combat/area.rs`, `LIGHT_INFANTRY_AREA` or the function that gives it): the light infantry area is what the blast measures for the light infantry Silhouette, so keep it measured the same way (a light infantry unit wholly inside a blast loses exactly its PointArmor; its test stays green).
4. **Two Silhouette kinds** beside `Footprint::Silhouette { w, h }` (`crates/sim/src/defs.rs`, about 388–410): a trapezoid (length, front width, rear width; the narrow end forward; its centre the middle of its bounding box) and a near-ellipse (length, width: a polygon of 24 vertices on the ellipse, two of them on each axis, so its length and width are exact). Each builds its vertex list once (a `const` or a `LazyLock` in the def), and `Shape::of` makes the polygon form from it. `ObjectDef::silhouette` and the half-sizes (about 568–580) give the bounding box for the callers that want a box.
5. **No unit takes them yet**: the next agent sets the Assault Bike's, the Lancer's, the Seeker's and the Raptor's Silhouettes.

## Your goals, in this order (one commit of your own, `VS1a: a convex polygon shape for the trapezoid and the near-ellipse`, amended after each)
1. **The form and its queries** (decisions 1 and 2): it builds, clippy clean.
2. **The blast's overlap area** (decision 3).
3. **The two Silhouette kinds** (decision 4).
4. **Lib tests** beside the shape's and the blast's: a polygon given a rectangle's four corners answers every query as the rectangle form does, at four facings (overlaps and gaps with a rectangle, a circle and another polygon; `covers`; `nearest_to`; the sweeps; a tile contact; the blast's overlap area); a trapezoid 24 wide at the front, 36 at the rear and 72 long has an area of 2160 su² and doesn't cover a point just past a front corner of its bounding box; a near-ellipse 84 by 64 is 84 long and 64 wide at every facing, and its area is within 2% of the ellipse's. Each expected value from the geometry (its terms in the comment).
5. **What moves and the checks**, once each at the end: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: the exact measure moves blasts on turned vehicles and round units: re-derive each moved test from the geometry (its terms in the comment); re-record a moved golden (`SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`), its scene checks in `crates/sim/tests/golden/<faction>.rs` holding (never open a `.json`), the client playing it back (`cargo test --workspace --test game replay::`); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters. The shape module's doc, in the rule.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the walkers' movement (another base) and the light vehicles' numbers (the four vehicles' defs and recipes: not your lines), and gates run. The blast's armour (`combat/area.rs`, `full_armor`) takes off PointArmor × the covered area ÷ the light infantry area: keep `share` returning the covered area, so your exact measure carries into the armour too. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.

## Don't
- **Anything beyond the goals**: any unit's Silhouette in the defs (the next agent sets them), the movement rules, the AI, the design. A golden game only by its re-recording (goal 5), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the form and how it is stored; each query built (and any caller that needed more); the blast's overlap area for each form; what moved and the goldens re-recorded; the two Silhouette kinds and their vertex lists; the lib tests; the checks; your commit's hash.
