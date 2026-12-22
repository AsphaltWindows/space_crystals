# Task M21-E: the Arena's First Aid Tent, drones and mines

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's worktree (built at master), then run the Arena's sim tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a697a265847237be3/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_game arena:: 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
`core/arena.md > Setup`, What can be placed: units, and the defensive structures, among them those that act on units in a fight whether or not they use energy (so the First Aid Tent, whose healing area heals infantry); a Drone Operator's drones come only with their operator, never placed alone; a Twister's mines may be placed on their own; hidden objects (mines among them) stay hidden from the other side without detection, full vision or not (`core/arena.md > Vision and energy`). The checks you turn into tests are the design's (listed in goal 3).

## The map (checked by the Director)
- **The rule**: `placeable(kind)` (`crates/sim/src/scenario/arena.rs`, about 169–183, with its doc): a unit always; a structure with a weapon (`StructureDef::attack`), occupants that fire (`ObjectDef::occupants_fire`), or energy and abilities (`def.energy`, `StructureDef::abilities`); nothing else (a mine is `Category::Mine`, refused today).
- **The First Aid Tent's healing**: `StructureDef::heals: Option<HealDef>` (`crates/sim/src/defs/structures.rs`, about 122–145): an area, or a docked variant. **The Airfield heals docked aircraft and must stay out** (an Airfield is no defensive structure): the rule takes a healing area, not a docked one.
- **The operator's drone**: the unit its launcher keeps on a leash (`UnitDef`'s tether, `crates/sim/src/defs/units.rs` about 186–190, `crate::tether`); the Drone Operator's stock is its drones. **Other units named Drone** (the Colonists' Drone, a ground hover unit) stay placeable: refuse by the leash, not by a name.
- **The client** lists the Arena's palette from `placeable` and the side's faction (`crates/game/src/editor/arena/placing.rs`, about 25) and refuses by it (about 90): check that a mine shows in its faction's palette once placeable; if the palette leaves out `Category::Mine`, add it there.
- **The test of the lists**: `crates/sim/tests/arena/placeable.rs` (in `sim_game`): `IN` and `OUT` per faction (the First Aid Tent in `OUT` with a `Placeholder (Q0302)` mark, about 37); `every_unit_may_be_placed_and_a_resource_may_not` (about 108). `docs/playtest/placeholders.md` about 87: Q0302's entry.

## Your goals, in this order (one commit of your own, `M21-E: the Arena's First Aid Tent, drones and mines`, amended after each)
1. **The rule**: a structure with a healing area is placeable; a unit on a launcher's leash is not; a mine is. Its doc says each, with the design's location. The test of the lists follows: the First Aid Tent in `IN` (its mark gone, and Q0302's entry in `placeholders.md`), the unit test made "every unit but a leashed drone", a mine placeable, the Airfield still out.
2. **The client's palette**: a mine in its faction's palette and placeable through it; the client's Arena tests (`cargo test --workspace --test game arena::`) green, with a test of a mine in the palette if you changed the palette.
3. **The design's checks as tests** (in `crates/sim/tests/arena/`, `sim_game`): (a) a First Aid Tent placed with Peacekeepers beside it: in the fight, a wounded Peacekeeper within 3 grid units of it regains HP; (b) placing an operator's drone alone is refused, with its refusal reason; (c) a mine placed alone is hidden from the other side without detection, and seen with it.
4. **The checks**, once each at the end: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (all green); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Another agent works on the infantry's movement in its own worktree; it doesn't touch the Arena. Your cargo runs wait for the lock while its builds run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: the Tunnel, the Null Chamber and the Vault (another task), in-fight purchases (another task), any value in the defs, the goldens, the design.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the rule as written; the client's palette; the three checks' tests; the checks; your commit's hash.
