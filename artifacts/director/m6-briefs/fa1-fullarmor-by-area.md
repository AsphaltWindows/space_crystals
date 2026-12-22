# Task FA1: FullArmor from PointArmor and the object's area

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then run the blast tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a80b69c6136d0a50d/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib combat::area 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
`artifacts/designer/changes/0860-fullarmor-by-area.md` (short: read it whole). The docs: `systems/units.md > FullArmor` (the rule, the light infantry area, the multipliers), `systems/combat.md > AoEDamage` (effective armour, the fraction covered), `core/entities.md > Structure Type > Building armor rule` (superseded by it).

## Decided (technical: the Director's)
1. **`Armor`** (`crates/sim/src/defs.rs`, about 504) keeps only `point`: FullArmor is never listed anywhere. Where a blast's share is resolved (`crates/sim/src/combat/area.rs`, about 207: `inside / total`), the armour taken off is `point × inside ÷ LIGHT_INFANTRY_AREA`, which is FullArmor × the fraction covered; `LIGHT_INFANTRY_AREA` a const (a circle 27 su across, its design location cited). A `full_armor(point, area)` helper where a FullArmor value is still wanted (the client, tests).
2. **The area** is the shape the blast already measures (`crate::shape::Shape`: a unit's Silhouette, a structure's footprint, `total` in `area.rs`), so the armour and the coverage never disagree.
3. **Upgrades and research effects** give PointArmor only; FullArmor follows from it: `ArmorUpgrade::per_level` (`defs.rs`, about 518), `crates/sim/src/defs/research.rs` (about 652), `crates/sim/src/combat/upgrades.rs` (about 66–81), `crates/sim/src/tech_effects.rs` (about 276–284), `crates/sim/src/popup.rs` (about 153–174), the mines' `crates/sim/src/defs/gdo/mechanics_research.rs` (about 157), the research lists in `defs/colonists/research.rs` (about 356) and `defs/cults/research.rs` (about 613), `crates/sim/src/ruleset/check.rs` (about 210), `crates/sim/src/combat/targeting.rs` (about 217 and 257: `full_armor`). The compiler lists every use of `.full` once the field goes.
4. **The defs' listed FullArmor** (181 `full:` lines under `crates/sim/src/defs`) go **by a script** (python over the files, never file by file), and so do their comments' FullArmor values and "building armour rule" mentions; each def test keeps its PointArmor assert.
5. **A mine**: if the blast measures a shape for it, that shape's area is its area; if a mine has none, report it (never invent a size).

## Your goals, in this order (one commit of your own, `FA1: FullArmor from PointArmor and the area`, amended after each)
1. **The code** by the decisions: it builds, `cargo clippy --workspace --all-targets -- -D warnings` is clean.
2. **The design's checks** as tests beside the blast's (`crates/sim/src/combat/area/tests.rs`): a light infantry unit with PointArmor 1 wholly inside a blast loses 1 armour from its share; a Seeker with PointArmor 1 wholly inside has an effective armour of its Silhouette's area over the light infantry's (about 3.91); a 2x2 building with PointArmor 1 half covered, about 14.3; a level of armour upgrade (+1 PointArmor) raises a 2x2's effective armour in proportion. Each expected value from the areas (its terms in the comment), never a run's number.
3. **The client**: wherever it shows FullArmor (`grep -rn -i -E 'full.?armou?r|armor.full' crates/game/src`), the derived value.
4. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A moved test: re-derive it from the rule (its terms in the comment). A golden game: re-record it (`SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`), then make sure its scene checks in `crates/sim/tests/golden/<faction>.rs` hold (never open a `.json`), or re-derive the one that rested on the old armour (say which); the client plays them back (`cargo test --workspace --test game replay::`). Any other failure: report it.
5. **Docs**: `docs/architecture/` and `docs/playtest/` lines giving a FullArmor value or the building armour rule (never `docs/playtest/controls.md`, generated; `docs/playtest/placeholders.md` regenerated by `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` if a mark changed).
6. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; clippy; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the walkers' movement (another base), the Assault Bike, the Raptor and the Lancer (their attacks and ranges, some goldens) and the Warden. A golden both of you re-record is re-recorded again by the Director at the merge. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: any PointArmor or other value in the defs, the AI, the design. A golden game only by its re-recording (goal 4), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the armour type and where FullArmor is computed; the area each kind of object uses (and the mines'); upgrades and research effects; the checks' tests; every test that moved, its cause and what you did; the goldens re-recorded and their scene checks; the client; the docs; the checks; your commit's hash.
