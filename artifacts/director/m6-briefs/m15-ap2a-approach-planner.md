# Task M15-AP2a: limited-arc turrets plan their approach to a firing position: the planner, its tests, its cost (the first of three phases of M15-AP2)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the Range work's commit (Range from the attacker's centre; on master soon, the planner needs its measure), seed your build cache from that work's last worktree (built at nearly its code) and build, in the background:
`git cherry-pick 631c98f0b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af7a78eac5cc2ed1a/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
Then make your own commit on top of it, `WIP M15-AP2: the approach planner`; never amend the Range commit.

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm` (4: Approach to a firing position: a unit whose turret's arc is less than a full turn plans the fastest way to a position and heading from which its target is in Range, beyond MinRange and within its arc, the end heading part of the plan; it needn't face the target squarely; turning in place is part of the same calculation; moving targets likewise, with Pursuit braking), `> Can't aim from where it stands` (the fallback); `systems/units.md > TurretAttributes` (the arc; within the arc means any part of the target's shape); `systems/combat.md > Range Measurement` (from the attacker's centre to the target's shape). The units: `factions/colonists/units/lancer.md`, `talon.md`, `demolisher.md`; `factions/syndicate/units/laser_battery.md` (mobile); `factions/cults/units/hand_of_heaven.md`. How it is planned, and its cost, are the Director's (below).

## The Director's algorithm
A **plan** is the cheaper of two kinds of candidate, its cost the time to be able to fire:
- **Turning in place where it stands** (a base that can turn in place, its target in Range and beyond MinRange from there): the turn, at its TurnRate, from its facing to the nearest heading whose arc holds part of the target (`combat::turret::in_arc` on the target's shape; 0 when it already does).
- **Driving to a tile of the Range band** (a tile whose centre has the target within Range and beyond MinRange, `Shape::range_to`; reachable in the unit's component, within its leash, `orders::aim::Leash`): the drive (the path's length over its MaxSpeed) plus the end turn from its arrival heading (its last step's direction) to the nearest heading with part of the target in its arc, at its TurnRate; for a base that can't turn in place, only tiles whose arrival heading already holds the target in its arc count.
- **One search**: a Dijkstra from the unit's tile over the plan grid it moves on (`World::plan_grid`; 8-connected, no corner cutting, as `nav::Search::field`), which stops once the cheapest tile still to expand costs more to drive to than the best candidate's total (no later tile can beat it). Ties: the turn in place first, then the lower tile index (deterministic). No candidate: `None` (the caller's fallback, `> Can't aim from where it stands`).
- **The cost the user asked about**, to measure: the tiles a plan expands. A unit D tiles from its band expands about the tiles within D of it in the open (a few hundred at 10, about 1300 at 20), each a few neighbour checks, the band's tiles a range and an arc check each; it runs when an attack needs it and again as a moving target leaves the plan's firing position.

## The map
- `crates/sim/src/combat/turret.rs`: `in_arc` (about 115: any part of a shape within ±TurnAngle/2 of the base's facing), `Span`, `turns_hull_to_aim` (about 92: the rule the planner will replace in the next phase), `full_turn`, `attrs_of`.
- `crates/sim/src/orders/aim.rs`: today's spot search for a unit that can't aim from where it stands (`stuck`, `spot`, `Leash` about 97, `rings`, `far`, `turns_on_the_spot`); `crates/sim/src/orders/engage.rs` `close_in` (about 99: its doc gives the approach as built).
- `crates/sim/src/nav/search.rs`: `Search::field` and `field_to` (the Dijkstra and its loop, about 280 to 340), `astar_within`; `nav::NavGrid` (`tile_of`, `component`); `crates/sim/src/orders/world/planning.rs` `plan_grid` (about 35).
- `crates/sim/src/shape.rs` `Shape::range_to`; a base's TurnRate, MaxSpeed and `can_turn_in_place` (`defs/units/bases.rs`, the unit's movement attributes through its augmentation, `augmentation/stats.rs`).

## Goal, in this order (amend your commit after each; stop at the end of goal 3)
1. **The planner**: a module `orders/approach.rs` (or `combat/`, your call), a pure function of the unit, its attack, its turret, the target's shape, the grid and the leash, returning the plan (turn in place to a heading; or drive to a point, with its end heading) or `None`; its doc gives the algorithm above, citing the design; not yet called by any behaviour.
2. **Its tests** (lib, beside it): a Lancer beside its target, in Range, out of its arc: it turns in place, the turn its cost (Verification 2); a Laser Battery passing a Factory: the band tile it picks and its end heading put part of the Factory in its 30° arc, with less turning than facing the Factory's centre (Verification 1); a wall between the unit and the near side of the band: it drives round to the band's reachable side; a base that can't turn in place: only arrival headings already holding the target count; no band tile reachable: `None`; MinRange: a tile inside it never picked; the search's stop: a plan whose best candidate is near expands far fewer tiles than one far away.
3. **The cost, measured**: an `#[ignore]`d test that prints the tiles expanded per plan (the measure that matters: deterministic) and the wall time per plan in this debug build (an upper bound; no release build) for a Lancer, a Laser Battery and a Hand of Heaven at 5, 10, 20 and 40 tiles from a target, in the open and behind a wall (`cargo test --workspace --lib approach -- --ignored --nocapture`, once); the figures in your report and the tile counts in the module's doc.

## Checks, once each at the end
- `cargo test --workspace --lib approach`: green;
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M18-R1n** (the Range work's goldens: `crates/sim/tests/golden/`, the recorded replays). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the new module and its tests.

## Commit
Your own commit on top of the Range commit, `WIP M15-AP2: the approach planner`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Wiring it in** (the next phase's: `close_in`, `aim.rs`, `turns_hull_to_aim`), **the goldens**, **pursuit braking**, **full-arc turrets and infantry**, **the client**, **the computer players**, **the Range commit** (never amend it).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the module (where, its signature, the algorithm as built and any choice you made); the tests (each, green or not); the cost (tiles and microseconds per plan, by unit and distance, in the open and behind a wall); the checks; any gap.
