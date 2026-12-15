# Task M12-O3b: the Orbital Command's one-offs and the Prism's detection: the tests, the golden, the docs, the checks (finishing M12-O3)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from its worktree, and build, in the background:
`git cherry-pick b8a4256ab && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a03d340b70a4e09e6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The earlier phase (M12-O3, commit `b8a4256ab`, now yours) built three Prism changes in the sim; it ran out of context before its last two tests compiled. Done in it:
- **Detection is sight:** `ObjectDef::detects_to_sight` (in `defs.rs`, `defaults.rs`) set on the Prism, its old `detection_radius` of 5 gone; `vision/detection.rs` `radius(o, sight)` uses the eye's sight (research and buffs included), `Detector::of` takes it (`vision.rs`); the V2 invariant gets the same radius through `radius_with(o, effects)`. Its test `detectors::a_prism_reveals_mines_within_its_sight_of_6_gu_and_not_beyond` passes.
- **Wide-Field Optics:** `Effect::Sight { [Prism], 2.0 }` (`defs/syndicate/research.rs`).
- **Reserve Boosters:** `Effect::Thrusts { kinds, charges }` (at `Effect`'s end in `defs/research.rs`; a ruleset check arm; read by `TechEffects::thrusts`); a Prism's charges fixed when it is made: `Thrust.extra` (`crate::thrust`) set in `ThrustCapability::fresh` from `Fresh.players` (`Sim::new_object`), read through `thrust::charges(o)` by `charges_left`, `run` and the Q1 invariant; hashed under tag 50 only when above 0.
- **Written, never compiled:** `crates/sim/tests/prism/research.rs` (registered in `prism/main.rs`, in the `sim_syndicate` program): `reserve_boosters_gives_5_charges_to_the_prisms_whose_production_completes_after_it` (a Prism launched before keeps 3; one in production when the research completed and one trained after get 5; the extra saved and hashed: the second Prism must still be in production when the research completes, about tick 962) and `after_wide_field_optics_a_prism_in_the_air_sees_and_detects_to_8_gu`.
- The Director merged it with the Chemical Plant's effects (`Effect::Capacity`, `Effect::Radius`, before `Thrusts`) and the one-offs' def test.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/syndicate/units/prism.md` (thrust, SightRange, detection, Placeholder stats); `factions/syndicate/structures/orbital_command.md > Research` (Reserve Boosters, Wide-Field Optics); `systems/mechanics/stealth_and_detection.md > Detection`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0633-reserve-boosters.md`, `0634-prism-detection-equals-sight.md`, `0635-wide-field-optics.md`.

## Goal, in this order (amend the commit after each step)
1. **The build passes**, then the lib tests: `cargo test -p sc_sim --lib -- thrust research tech_effects ruleset prism detection`.
2. **The two tests in `prism/research.rs` pass** (`cargo test -p sc_sim --test sim_syndicate prism::`), each showing what its name says; if one shows a fault in the code, fix the code and say so.
3. **A stale comment:** `crates/sim/tests/refract/main.rs` (about line 146) gives the Prism's detection as 5 grid units: it is its sight, 6.
4. **Goldens:** run `cargo test -p sc_sim --test sim_golden`. Only `syndicate_relay` has a Prism. If it moves, prove the cause: with a throwaway edit making the Prism's detection radius 5 grid units again (in `vision/detection.rs`), the golden must pass unchanged; undo the edit, then re-bless it (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`) and report the proof. Any other move: report it, don't re-bless it.
5. **Docs:** `docs/architecture/vision.md` (detection, about line 110), and where the thrust and research effects are described: the three rules. Cite design locations; never quote them.
6. **The commit:** amend it, its subject `M12-O3: Reserve Boosters, Wide-Field Optics, and the Prism's detection equal to its sight` (without `WIP`), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-A** (the Cults' augmentation Level 3 and infantry MaxHP 45): `Tech`'s end in `crates/sim/src/defs/research.rs`, `augmentation/`, `defs/cults/`, `sim/producers/research.rs`, the client's `commands/table.rs`, the panels' snapshot and `docs/playtest/controls.md`.
- **M12-F2**, being merged by the Director (Refract for the Phantom and the Specter): `defs/spells.rs`, `sim/cast_self.rs`, `Reject`'s end, the aircraft's defs, `crates/sim/tests/refract/` (its new `aircraft.rs` uses an enemy Prism as the detector: keep it passing), `docs/architecture/combat.md`.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Other buildings' one-offs** (other phases), the client, the computer player.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- what the build and the two tests needed;
- the tests (names), each with what it shows;
- the golden re-blessed, with its proof (or none moved);
- the checks (each, green or not).
