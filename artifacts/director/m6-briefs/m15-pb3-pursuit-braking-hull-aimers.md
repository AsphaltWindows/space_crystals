# Task M15-PB3: pursuit braking: the hull-aimers as the design names them, the goldens, the docs (finishing M15-PB)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Two earlier phases read the movement and attack code and wrote the rule: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 7dca67f7d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9bd7c12a5a188df6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`/home/iv/dev/space_crystals/artifacts/designer/design/systems/controls/command_behaviors.md > AttackingObject > Algorithm`, step 4 (about line 88: the units that aim with their hull, and their definition; line 90: Pursuit braking; read both). `factions/colonists/units/lancer.md` (its "How close it fights" note: pursuit braking applies to it). `factions/cults/units/hand_of_heaven.md` (the one unit the design names as aiming with its hull).

## What the earlier phases did (commit `7dca67f7d`, WIP; 9 of its 10 tests pass)
- **The rule**: `crates/sim/src/orders/engage.rs`, `close_in` (about line 105): a chaser on its straight approach (`steers_at`: its goal the target, Moving, no detour, the path's last leg), the target in Range and in arc, `pursues` (a turret, neither a glider nor a hull-aimer), drives on unless braking a tick keeps the target within Range less the margin (`keeps_braking`: `movement::braking_step`, the target moved by `View::motion`, its `Mover::velocity`); else it brakes (`Mover::brake`), a unit at rest against a standing target falling through to today's halt.
- **The halted case**: a branch just before the hull-aim halt: not chasing, the target in Range and moving, `pursues`, `keeps_braking` failing and `straight_way` holding: it locks its turret, `go_to`s the target, sets chasing, returns `InRange`. `straight_way` (engage.rs): `World::straight_chase` (`orders/world/planning.rs`: `chase_path`'s goal checked with `nav::los`, no search) and no standing unit of its domain across its way. It applies to idle and AttackMove pursuits too (`Pursuit::closer`), as the design's AttackingObject does, within their leash.
- **`Mover::brake`** is cleared for every mover at the top of phase 5d's loop (`movement.rs` about 240): never saved, never hashed. The margin `pursuit_margin_ticks` (`tuning/orders.rs`, `secs(0.0625)`, `Placeholder (the design's)`).
- **Tests**: `crates/sim/src/orders/tests/pursuit.rs` (registered in `orders/tests.rs`): the Seeker follows (its shots against `standing_shots`), the Raptor follows, the halted Seeker sets off, a standing target, a target that stops, the Peacekeeper, the Hand of Heaven, the wall (no alternation), save and load: pass. **`a_hover_follows...` (the Lancer) fails**: see goal 1.

## The fault the last phase found
`crate::combat::turret::aims_by_hull` (`combat/turret.rs` line 85) takes **every unit with a turret whose base turns in place**; its doc comment assumed the Hand of Heaven was the only one. Today it also takes the **Warden and the Lancer** (HoverVehicle), the **Demolisher, the Artillery Rig and the Laser Battery** (TrackedVehicle). The design names the Hand of Heaven alone (a turret that barely turns on a base that turns in place), and the Lancer's note and the change's own list put the Lancer, the Demolisher and the Warden under pursuit braking. So those five are ordinary turret units for the design: none aims with its hull, all pursue.

## Goal, in this order (amend the commit after each)
1. **The hull-aimers as the design names them**: make aiming with the hull an **explicit mark on the Hand of Heaven's def** (on its turret attributes or its unit def; the default off), read by `aims_by_hull`, not derived from the base or from an arc threshold. Every user follows (`grep -rn 'aims_by_hull\|takes_aim' crates/sim/src | head`: `engage.rs`, `Unit::takes_aim`, `mover.rs` about 348, `movement/tracked.rs` about 148, any other). The five units then follow the ordinary turret rule of steps 3 and 4 (out of arc, they go on toward the target, turning as they go) and pursue. A test that asserted one of them aiming with its hull asserted the fault: rewrite it to the design's behaviour, still showing its point, and list it in your report.
2. **Tests**: the Lancer follows a fleeing target (the hover's braking by thrust and drag); a Demolisher (tracked) follows; the Hand of Heaven still stops in Range and turns its hull; a Lancer attacking a target in Range but out of its arc turns toward it as the ordinary rule says; a unit on Hold Position never sets off after a fleeing target.
3. **Docs**: the `close_in` doc comment and the module doc (`engage.rs` lines 1 to 70, each case of the approach), `aims_by_hull`'s doc, and `docs/architecture/` where AttackingObject's approach is described (`grep -rln 'close_in\|AttackingObject\|aims_by_hull' docs/architecture | head -3`): pursuit braking, the margin, the target's last step, the halted case and its straight way, the hull-aimers by their mark. Cite design locations; never quote them.
4. **The goldens**: run them; list each that moves with its first differing tick. **Prove each moves for these rules**: near its first differing tick, a turreted vehicle attacking a moving target (pursuit braking), or one of the five attacking a target out of its arc (the hull-aimers narrowed). Re-record those (find how: `grep -rn 'SC_BLESS\|BLESS' crates/sim/tests | head -3`). A golden that moves otherwise is a fault: find it, don't re-record it.
5. **The subject** without `WIP `: `M15-PB: pursuit braking: a turreted vehicle follows a fleeing target without stopping`.

## Checks, once each at the end
- your tests by name, and `pursuit.rs` whole;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` (the new placeholder joins the list; commit the list);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **MQ14a** may start beside you: the soak's Colonists side (`crates/sim/tests/pairings/soak/`), tests only.
- The Director's merge gates, one build at a time beside you.

## Commit
The cherry-picked commit is yours: amend it. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` kept in the subject, and report what is left, as a map for the next agent.

## Don't
- **Infantry, gliders** (unchanged), **the defs** beyond the Hand of Heaven's mark, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the hull-aim mark and its users; the tests changed for it (each, and why); the new tests (each, green or not); the docs; the goldens (which moved, the proof, re-recorded); the checks (each, green or not); any gap.
