# Task M12-O4b: Pressurized Tanks and Concussive Charges: the build, the tests, the docs, the checks (finishing M12-O4)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from its worktree, and build, in the background:
`git cherry-pick b91d368fa && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a290fad7f3950f9bd/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The earlier phase (M12-O4, commit `b91d368fa`, now yours) built the Chemical Plant's two one-offs in the sim; it ran out of context before any test was written. Its last build failed on one lib-test error, fixed since (`raised: 0,` in `crates/sim/src/patches/tank/tests.rs`) but not rebuilt. Done in it:
- **Effects** (`crates/sim/src/defs/research.rs`, exported from `defs.rs`): `Effect::Capacity { kinds, pool: PoolUse, points }` (`PoolUse::Tank` only: the energy one-offs of later phases add theirs) and `Effect::Radius { abilities, gu }`; read by `tech_effects::capacity(effects, kind, pool)` and `tech_effects::radius(research, owner, ability)`; checked in `ruleset/check.rs`. On the techs in `defs/syndicate/research.rs`: Pressurized Tanks +50 on the Shadebringer's tank, Concussive Charges +0.5 grid units on both ability grenades.
- **Pressurized Tanks:** `Tank::raised` (the room gained; out of saves at 0, hashed only when not 0) in `crates/sim/src/patches/tank.rs`, taken into `Tank::pool`'s maximum; `Tank::raise(room)` adds it empty. Existing tanks are raised when the tech is new in `Sim::give_tech` (`crates/sim/src/sim/producers/research.rs`), on the map and held; new tanks by `tank::raised(kind, points)` in `Sim::new_object` (`crates/sim/src/sim.rs`). The tank invariant reads `tank.pool(def).max`.
- **Concussive Charges:** `grenades::burst` takes the research (from `combat/step.rs`) and reads the radius at the burst; `buffs::give(at, facing, wider)`, `buffs::in_wider_circle`; the disabling list carries `wider` through `sim/phase.rs` into `Sim::disable_round(ability, at, wider)`; `sim/casts.rs` passes it too.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/syndicate/structures/chemical_plant.md > Research` (Pressurized Tanks, Concussive Charges); `factions/syndicate/units/shadebringer.md` (its tank, its toggles); `factions/syndicate/units/guard.md > EMP Grenade (ability)`, `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0625-pressurized-tanks.md`, `0626-concussive-charges.md`.

## Goal, in this order (amend the commit after each step)
1. **The build passes**, the lib tests too (`cargo test -p sc_sim --lib -- tank buffs grenades tech_effects ruleset`).
2. **Pressurized Tanks tests** in a new `crates/sim/tests/sludge/pressurized.rs` (helpers in `crates/sim/tests/sludge/main.rs`: `network(&[(VAULT, VAULT_AT)], 1)`, `drive_in`, `tank`, `spawn`, `step_until`; the tech given with `DebugCommand::CompleteResearch`): at completion an existing full Shadebringer's tank holds 200 of 250, and it refills to 250 in the network with a Vault; a Shadebringer built after completion with one toggle on lays its trail for 25 s (400 frames) before its tank empties, 20 s (320) without the tech.
3. **Concussive Charges tests** beside the grenades' (`crates/sim/tests/sonic_grenade/main.rs`, `crates/sim/tests/emp_grenade/main.rs`; helpers `game`, `until_burst`): after it, a Sonic Grenade slows an infantry unit whose centre is 90 su from the burst, which it doesn't before; an EMP Grenade disables a vehicle at 90 su likewise; a grenade thrown before completion that bursts after uses 96 su; the Grenadier's normal grenade unchanged.
4. **Goldens:** none may move (no computer player researches either); if one does, find why and report it.
5. **Docs:** `docs/architecture/` where the tanks and the grenades are described (`grep -rn -E 'Tank::|grenades::' docs/architecture`): the two one-offs and the two effects. Cite design locations; never quote them.
6. **The commit:** amend it, its subject `M12-O4: Pressurized Tanks and Concussive Charges` (without `(WIP)`), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings` (it may flag `burst`'s argument count: bundle them as the code around does, don't silence it);
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-W** (the Cults' Grease Pit research): `Tech`'s new variants at the end of `crates/sim/src/defs/research.rs` (your `Effect` lines are apart from them), `defs/cults/`, `crates/sim/tests/cults_research/`, the client's `commands/table.rs`, `kinds/cults/`, the panels' snapshot and `docs/playtest/controls.md`.
- **M12-F1** (Refract), being merged by the Director: `crates/sim/src/{refract.rs,defs/spells.rs,combat/phases.rs,combat/step.rs,vision/hidden.rs,sim/modes.rs,sim/cast_self.rs,sim/network.rs,sim/phase.rs,ability_cooldown.rs}`, `crates/sim/tests/refract/`, `docs/architecture/{combat,vision}.md`.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Energy capacity** (High-Density Batteries, Fervor: later phases), other buildings' one-offs, the client, the computer player.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- what the build needed;
- the tests (names), each with what it shows;
- anything found (a fault, with the test that shows it, and its fix);
- the checks (each, green or not).
