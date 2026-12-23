# Task V1: an object seen by its edge

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then run the vision tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af0226f547e8e1f95/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_combat vision 2>&1 | grep -E '^error|FAILED|test result' | head -20`
(`tests/vision.rs` and `vision_memory.rs` are modules of the `sim_combat` program; `grep -n "mod fog_delay\|mod structures_vision" crates/sim/tests/*.rs` finds the others.)

## The design (cite locations, never quote)
`core/vision.md > Visible > Objects seen by their edge` (short: read it whole). The change entries `artifacts/designer/changes/0820-objects-seen-by-edge.md`, `0828-edge-seen-units-drawn.md` and `0829-edge-seen-fog-delay.md` (each short; their Verification sections are goals 3 and 4). The measure is Range's (`systems/combat.md > Range Measurement`), with sight's ElevationModifier (`core/vision.md > ElevationModifier`). Tiles don't change (`core/vision.md > Visible`); hidden objects still need detection.

## The map
- **The one question**: `crates/sim/src/vision/player.rs`, `PlayerVision::object_box_state` (its doc: the behaviours, combat, the command gate, the records and the client's sight all ask it), `box_state`, `is_revealed`, `sees`, `sees_object_box`. `vision.rs`: `Vision::sees`, `Vision::eye` and `Eye` (an eye's sight, elevation, smoke and satellite rules). `vision/sight.rs` (an object's SightRange), `vision/linger.rs` (the tiles' fog delay, `Vision::fog_delay_ticks`), `vision/reveal.rs` (an object Visible while revealed: one possible home for the edge-seen state), `vision/check.rs` (the vision invariants), `vision/save.rs`.
- **The measure**: `crates/sim/src/shape.rs`, `Shape::range_to` (centre to the target's shape), `distance_to`; `combat/targeting.rs` (a Range with the ElevationModifier: sight takes the modifier by the same rule).
- **The sim's tests**: `crates/sim/tests/vision.rs`, `fog_delay.rs`, `structures_vision.rs`, `vision_memory.rs`; the ignored perf test `vision_perf.rs`.
- **The client**: `crates/game/src/fog/sight.rs` (`Sight`: what the local player is shown, a tile's and an object's state), `fog/layer.rs` (the fog overlay), `fog/targets.rs`; the selection and the InfoPanel ask `Sight`.
- **Docs**: `docs/architecture/vision.md`.

## Decided (technical: the Director's)
1. **One question still**: the edge rule goes inside `PlayerVision`'s question, so every caller (gate, acquisition, behaviours, records, client) follows it with no change of its own. The client's drawing of structures is the one place that must not take it (goal 4).
2. **Its state**: an object seen by its edge stays seen until `fog_delay_ticks` after the last tick an eye reached its edge; that state lives in the player's vision, hashed and saved like the tiles' linger, and the vision invariants cover it if `check.rs` checks such state.
3. **Its cost**: each tick, only the objects an eye might reach by its edge are measured (within the eye's sight plus the largest half extent of an object, through the grid the vision already keeps or the sim's spatial index), never every eye against every object. `vision_perf` before and after, its numbers in your report.

## Your goals, in this order (one commit of your own, `V1: an object seen by its edge`, amended after each)
1. **The rule in the sim**: an enemy or neutral object that isn't hidden from the player counts as seen while one of the player's eyes reaches its edge: `Shape::range_to` from the eye's centre to the object's shape (a unit's Silhouette or outline, a structure's footprint) within the eye's SightRange with the ElevationModifier, through the same eyes as the tiles (their smoke and satellite rules). It stays seen for the fog delay after its edge leaves every eye. Own and allied objects, tiles and detection as they are. Lib tests: an edge just inside and just outside an eye's sight; up and down a cliff; hidden and undetected; the delay's last tick and the one after.
2. **The cost** (decision 3), measured.
3. **The design's checks in the sim**, each distance from the defs and the edge, its terms in the comment: (a) on level ground a lone Demolisher 8 grid units from a Bunker's edge, no spotter: an order to attack the Bunker is accepted and carried out, and on attack-move it attacks it; (b) a lone Rocketman sees and auto-attacks an enemy structure whose edge is 7 grid units away; (c) a Rocketman fires at an enemy Peacekeeper at its full 7 grid units, whose tile isn't Visible, and the missile hits it; (d) an enemy unit moved back and forth across the edge of a Rocketman's sight stays seen and targeted with no gap, and drops out the fog delay after it has fully left.
4. **The client**: a seen enemy unit is drawn live and whole, even over tiles that aren't Visible (not dimmed by the fog overlay); a structure is drawn by its tiles as it is (its parts on tiles that aren't Visible keep the fogged look); a seen object is selectable with its live InfoPanel. Client tests: in (a)'s position the Bunker selectable, its InfoPanel showing live HP and occupants, its far part on tiles that aren't Visible; in (c)'s the Peacekeeper drawn whole; in (d)'s drawn with no gap.
5. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A test whose object is seen by its edge sooner than by its tiles: re-derive its expected values, each from its terms in the comment. Re-record a golden that moves, its scene checks holding (say which moved and why). Any other failure: report it.
6. **Docs**: `docs/architecture/vision.md` (the rule, its state, its cost) and the playtest guide's notes if one names what fog hides.
7. **The checks**, once each at the end: the workspace green (goal 5's command); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the vehicles' silhouettes (on master: it changes vehicles' shapes and collision; the edge rule reads whatever shape a unit has) and on the 32 fps line (another base), and gates run. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Commit as soon as your first test passes, and amend after each goal. If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: tile visibility, detection, the fog delay's length, the AI, the defs, the design.
- **Comments**: no question numbers, change-entry numbers, phase or task names or history words ("now", "was", "before", "no longer", "used to"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the rule (files, functions, where its state lives); the cost (`vision_perf` before and after); the sim checks (each test's name); the client (what changed in drawing, the tests); the tests that moved and why; the goldens; the docs; the checks; your commit's hash.

## Decided later by message (these stand over anything above)
- **Occupants**: an enemy structure's default InfoPanel stands (`core/entities.md > InfoPanel`): test selection and live HP, not occupants, and don't change the enemy InfoPanel. The question is with the Designer; it appears in no comment or doc.
- **vision_perf**: if its own asserts fail on master too, don't fix them: name them in your report and take the before and after timings with those asserts skipped in a temporary edit you don't commit. If they fail only with your change, they are yours to fix.
