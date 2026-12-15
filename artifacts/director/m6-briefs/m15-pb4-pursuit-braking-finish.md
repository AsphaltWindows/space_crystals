# Task M15-PB4: pursuit braking: the hull turn kept for every turret unit that turns in place, the goldens, the checks (finishing M15-PB)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Three earlier phases read the movement and attack code and wrote the rule: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 48f001241 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-afebb691c3305e755/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`/home/iv/dev/space_crystals/artifacts/designer/design/systems/controls/command_behaviors.md > AttackingObject > Algorithm`, step 4 (about line 88: the units that aim with their hull; line 90: Pursuit braking). `factions/colonists/units/lancer.md` (TurretAttributes: its hull turns to aim; "How close it fights": it pursues).

## What the earlier phases did (commit `48f001241`, WIP)
- **Pursuit braking** in `crates/sim/src/orders/engage.rs`, `close_in`: a chaser on its straight approach (`steers_at`), the target in Range and in arc, `pursues`, drives on unless braking a tick keeps the target within Range less the margin (`keeps_braking`), else brakes (`Mover::brake`, cleared at the top of phase 5d); the halted case sets off when the check fails on a straight way (`straight_way`, `World::straight_chase`). The margin `pursuit_margin_ticks` (`tuning/orders.rs`).
- **The mark**: `UnitDef::aims_by_hull: bool` (`defs/units.rs`, serde default; `false` in `defs/defaults.rs` `UnitDef::NONE`), `true` on the Hand of Heaven alone (`hand_of_heaven.rs`); `combat::turret::aims_by_hull` returns `unit.aims_by_hull && unit.has_turret()`, read by `engage::pursues`, `Unit::takes_aim`/`aim_hull`, `aim::stuck`/`spot` and the Attack Ground. **On master** it was `has_turret() && base_def().can_turn_in_place`.
- **Tests**: `crates/sim/src/orders/tests/pursuit.rs`, 14 green, among them `a_lancer_goes_on_toward_a_target_in_range_out_of_its_arc` (asserts the narrowed rule).
- **Docs**: the `engage.rs` module doc and `close_in`'s, `aims_by_hull`'s and the `turret.rs` module doc, `docs/architecture/behaviours.md` (AttackingObject) and `combat.md` (hull aim): written for the narrowed rule.
- **Goldens**: nine move. Seven were proven (temporary probes in `close_in`: the first pursuit decision within the 32 ticks before the divergence): `colonists_lancer` (448; tick 433, Lancer and Seeker), `colonists_warden` (512; 497), `cults_vehicles` (832; 830, Seeker), `gdo_research` (32; 18, Raptor), `gdo_vehicles` (1280; 1271, Twister), `syndicate_air` (1120; 1102, Phantom), `syndicate_vehicles` (1344; 1329, Assault Bike). None re-recorded. **`syndicate_lasers`** fails its expectation (its line 160: 0 surges): narrowed, the Laser Battery (tracked, 30° while mobile) attacking a GDO Factory drives alongside it, the Factory out of its arc, and gives up without a shot (`aim::spot` returns `None` through `brakes_into_arc(def)?` for a base that turns in place; the arrival branch, `close_in` about 185, gives the target up). **`colonists_carrier`** fails its expectation at `golden/colonists.rs:1474`; a Raptor's first pursuit decision is at tick 106; unexamined. The harness runs a game's expectations before the hash compare (`harness.rs:127`).

## The Director's decision (the design is unclear: question Q0273 is open; proceed on its option 3)
**Two predicates, not one:**
- **Turning the hull to a target in Range but out of its arc**: every turret unit whose base turns in place, **as on master** (the Lancer, the Laser Battery, the Demolisher, the Warden, the Artillery Rig and the Hand of Heaven): `Unit::takes_aim`/`aim_hull`, `aim::stuck`/`spot` and the Attack Ground go back to master's predicate (name it for what it does).
- **Never pursuing**: the Hand of Heaven's mark alone, read by `engage::pursues`. The other five pursue while the target is in their arc.
Both predicates' doc comments carry `Placeholder (Q0273)` (allowed while the question is open) and cite the design's locations.

## Goal, in this order (amend the commit after each)
1. **The two predicates**, as above; `syndicate_lasers`' Laser Battery turns its hull to the Factory and fires again.
2. **Tests**: rewrite `a_lancer_goes_on_toward_a_target_in_range_out_of_its_arc` to the decision (in Range, out of its arc, a standing Lancer turns its hull to the target, as on master), still showing its point; add a Laser Battery attacking a building it reaches alongside: it turns and fires. Every other `pursuit.rs` test green.
3. **The goldens**: run them. **`syndicate_lasers`** should pass its expectations again: if its hash still moves, prove it moves for pursuit braking or don't re-record it. **`colonists_carrier`**: find what its expectation at line 1474 asserts and why the Raptor's pursuit changes it: if the expectation pinned what the old stop-start gave (a time, a place, a kill the pursuit legitimately changes), update it to what the rule gives and say so in your report; if it asserts something pursuit braking shouldn't change, it's a fault: report it, don't bend it. Re-prove the seven (the first differing tick, a pursuit decision near it; temporary probes removed after), then re-record every proven golden (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`). A golden that moves otherwise is a fault.
4. **Docs**: rewrite what the earlier phase wrote for the narrowed rule to the decision: `engage.rs`' module doc and `close_in`'s, the predicates' docs, `turret.rs`' module doc, `docs/architecture/behaviours.md` and `combat.md`. Cite design locations; never quote them.
5. **The subject** without `WIP `: `M15-PB: pursuit braking: a turreted vehicle follows a fleeing target without stopping`.

## Checks, once each at the end
- `pursuit.rs` whole, and the goldens twice each (a golden must pass unchanged on a second run);
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` (the new placeholders join the list; commit the list);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **MQ12b**, three new goldens (`syndicate_research`, `cults_research`, `colonists_research`): new files in `crates/sim/tests/golden/`, their registrations in its `main.rs`, the client's golden count in `crates/game/tests/replay.rs`, `docs/architecture/replays-and-golden-hashes.md`. Keep out of those; its goldens aren't on master: don't record them (the Director does, at the second merge, if pursuit braking moves them).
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
At most 8 lines: the two predicates and their users; the tests changed and added (each, green or not); `syndicate_lasers` and `colonists_carrier` (what you found, what you did); the goldens re-recorded (each, its proof); the docs; the checks (each, green or not); any gap.
