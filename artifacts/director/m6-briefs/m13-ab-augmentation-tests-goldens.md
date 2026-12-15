# Task M13-Ab: the augmentation's Level 3 and the infantry's MaxHP 45: the tests, the goldens, the docs, the checks (finishing M13-A)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from its worktree, and build, in the background:
`git cherry-pick 0dfd72d6b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac7ae487541cab85c/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The earlier phase (M13-A, commit `0dfd72d6b`, now yours) gave the Cults' two augmentation lines a Level 3 and the four Cults infantry MaxHP 45; it ran out of context before its last edits compiled. Done in it, built and passing:
- **The techs:** `Tech::EnhancedConstitutionL3`, `Tech::ImprovedMetabolismL3` (the last two variants, 63 and 64, in `crates/sim/src/defs/research.rs`; the table's size, `ResearchLine::techs` and the pinning test updated), defs in `defs/cults/research.rs` (200 SC, 1920 frames, each requiring its Level 2 and a Shrine), on the Temple's list after the Level 2s.
- **The amounts:** `Level::L3` (`augmentation/levels.rs`), the table in `defs/cults/augmentation.rs` with (+8, −4) and (−4, +8). No bound on Metabolism in the code (`SpeedFactor::percent` floors at 1%, which −60% doesn't reach).
- **MaxHP 45** in `defs/cults/units/{recruit,militant,gunner,disciple}.rs` and `defs/cults/tests.rs`'s `assert_infantry`; the illusions are Disciple objects and take it.
- **The client:** `tech_label`'s arms; `crates/game/src/command_ui/interface/tests/temple.rs` (after Level 2, Q greyed "Requires a Shrine" without one).
- The lib test `augmentation::tests::a_recruit_s_stats_at_explicit_levels` checks Level 3 and passed.

**Never compiled:** 45 existing test files moved from MaxHP 40 to 45 **by arithmetic, never run** (in `sim_cults`, `sim_air`, `sim_combat`, `sim_construction`'s `research/`, `invariants_state`, the client's `tests/commands` and info panel), three sim lib tests (`crates/sim/src/sim/kinds/tests.rs`, `sim/producers/pool/tests.rs`), and a new file `crates/sim/tests/research/level_three.rs` (in `sim_construction`; two tests: a Shrine required, then Level 3 queued, paid 200 and completed; the Level 3 amounts, the HP rules, the speeds and the minimum-damage hits). Compile risks it named: `Object::max_speed` reached through `sc_sim::combat`, whether `ResearchLine` is exported.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/augmentation.md` (`> Increments`, `> Augmentation Effects`, `> Research applies to everyone`); `factions/cults/structures/temple.md > Research (first set)`; `factions/cults/units/{recruit,militant,gunner,disciple}.md` (MaxHP; the illusions in `disciple.md`). The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0651-augmentation-level-3.md`.

## Goal, in this order (amend the commit after each step)
1. **The build passes** (`cargo build --workspace --all-targets`), then `cargo test --workspace --lib`.
2. **The test programs**, one at a time: `cargo test -p sc_sim --test` with `sim_cults`, `sim_construction`, `sim_air`, `sim_combat`, `sim_game`, `sim_gdo_colonists`, then `cargo test -p space_crystals --test game`. For each failure, find why. Change an expected number only where it follows from MaxHP 45 (work it out from the defs, not from the run's output). Where a test's point rests on the old number (a unit dying in so many hits, a fight's winner, a unit surviving), keep its point by changing its setup, not its claim. Rename a test whose name holds an old number.
3. **A def test:** each of the four infantry types, and an illusion made by a Disciple, at MaxHP 45.
4. **The goldens** (`cargo test -p sc_sim --test sim_golden`). M13-A saw 15 fail on their hashes (`cults_air`, `cults_garrison`, `cults_mirage`, `cults_vehicles`, `cults_pilgrim`, `cults_prayer_mobile`, `cults_bastion`, `gdo_air`, `gdo_mines`, `gdo_research`, `gdo_vehicles`, `hand_of_heaven`, `cults_vs_syndicate`, `syndicate_specter`, `cults_opening`) and 5 panic on their own scenario asserts (`cults_altar` at `crates/sim/tests/golden/altar.rs:140`, `cults_shrine` `shrine.rs:203`, `cults_shroud` `shroud.rs:178`, `cults_temple` `temple.rs:145`, `gdo_artillery` `artillery.rs:196`). Prove the cause before you re-bless anything:
   - **a.** With a throwaway edit putting the four infantry's MaxHP back to 40 (their defs only, nothing else), run all of `sim_golden`: every golden must pass. One that still fails moved for another reason (the Level 3 techs on the Temple's list, the computer player): report it and don't re-bless it.
   - **b.** Undo the throwaway (edit the numbers back to 45). Read each of the five panicking asserts: what it checks, and whether its number follows from MaxHP 40. Fix it so that it checks the same thing at MaxHP 45 (from the def where it can), never by loosening it.
   - **c.** Re-bless each golden that the throwaway cleared (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), then run `sim_golden` again without blessing: all pass. Then the client's replay of the goldens (`cargo test -p space_crystals --test game replay::`; it failed on `cults_air`): it passes.
5. **The panels' snapshot** (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the **playtest docs** (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) regenerated: check with `git diff --stat` and a grep of the diff that only the Temple's Level 3 lines and the infantry's MaxHP moved.
6. **Docs:** `docs/architecture/` where the augmentation levels are described (`grep -rn -E 'Level::L2|augmentation' docs/architecture`): Level 3, and the infantry's MaxHP where a number is given. Cite design locations; never quote them.
7. **The computer player:** whether it now researches Level 3 (`grep -rn -E 'EnhancedConstitution|ImprovedMetabolism' crates/ai/src`): report it, don't change it.
8. **The commit:** amend it, its subject `M13-A: the augmentation lines' Level 3, and the Cults infantry's MaxHP 45` (without `(WIP)`), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-O3b** (the Orbital Command's one-offs: the Prism's detection, sight and thrust charges): `crates/sim/src/{vision.rs,vision/detection.rs,thrust.rs,tech_effects.rs}`, `Effect`'s end in `defs/research.rs`, `crates/sim/tests/{prism,refract}/`, `docs/architecture/vision.md`, and the `syndicate_relay` golden (not one of yours).

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Temple's one-offs** (Fervor, Empowerment), other buildings' research, **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Goldens:** re-bless only those the throwaway cleared, after step b.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- what the build and the tests needed beyond the earlier phase's edits (each test whose setup you changed, and why);
- the goldens: the throwaway's result, each re-blessed, and any that failed with MaxHP 40;
- the five scenario asserts: what each checks and its fix;
- the computer player and Level 3;
- the checks (each, green or not).
